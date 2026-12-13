use bson::{doc, oid::ObjectId, DateTime};
use futures_util::StreamExt;
use serde::Deserialize;

use crate::{
    app::AppState,
    contract::{AiUsageResponse, SessionInfo},
    error::AppError,
};

use super::{
    mailer::send_password_reset_email,
    password::{assert_password_policy, hash_password, verify_password},
    service::{create_session_tokens, dt_plus_ms, find_user_by_id, AuthResult, Meta},
    store::{now_dt, sessions_coll, users_coll, UserDoc},
    tokens::{hash_token, sign_access_token, sign_refresh_token},
    validation::ProfileUpdate,
};

pub async fn get_user(state: &AppState, user_id: ObjectId) -> Result<UserDoc, AppError> {
    find_user_by_id(state, user_id)
        .await?
        .ok_or_else(|| AppError::unauthorized_msg("Tài khoản không tồn tại"))
}

pub async fn mark_intro_seen(state: &AppState, user_id: ObjectId) -> Result<UserDoc, AppError> {
    users_coll(&super::service::db(state)?)
        .update_one(
            doc! { "_id": user_id },
            doc! { "$set": { "onboardingRequired": false, "updatedAt": now_dt() } },
        )
        .await?;
    get_user(state, user_id).await
}

pub async fn update_user(
    state: &AppState,
    user_id: ObjectId,
    name: Option<String>,
    profile: Option<ProfileUpdate>,
) -> Result<UserDoc, AppError> {
    let has_name = name.is_some();
    let has_profile = profile.is_some();
    let mut user = get_user(state, user_id).await?;
    if let Some(n) = name {
        user.name = n.trim().to_string();
    }
    if let Some(p) = profile {
        if let Some(v) = p.sex {
            user.profile.sex = Some(v);
        }
        if let Some(v) = p.birth_date {
            user.profile.birth_date = if v.is_empty() {
                None
            } else {
                chrono::NaiveDate::parse_from_str(&v, "%Y-%m-%d")
                    .ok()
                    .and_then(|d| d.and_hms_opt(0, 0, 0))
                    .map(|dt| DateTime::from_millis(dt.and_utc().timestamp_millis()))
            };
        }
        if let Some(v) = p.height_cm {
            user.profile.height_cm = Some(v);
        }
        if let Some(v) = p.weight_kg {
            user.profile.weight_kg = Some(v);
        }
        if let Some(v) = p.activity_level {
            user.profile.activity_level = v;
        }
        if let Some(v) = p.goal {
            user.profile.goal = Some(v);
        }
        if let Some(v) = p.experience {
            user.profile.experience = Some(v);
        }
        if let Some(v) = p.units {
            user.profile.units = Some(v);
        }
        if let Some(v) = p.health_conditions {
            user.profile.health_conditions = v;
        }
        if let Some(v) = p.condition_notes {
            user.profile.condition_notes = v.trim().to_string();
        }
    }
    let mut set_doc = doc! { "updatedAt": now_dt() };
    if has_name {
        set_doc.insert("name", user.name.clone());
    }
    if has_profile {
        let profile_doc = bson::to_document(&user.profile).map_err(|e| {
            tracing::error!(error = %e, "Serialize profile that bai");
            AppError::internal()
        })?;
        set_doc.insert("profile", profile_doc);
    }
    users_coll(&super::service::db(state)?)
        .update_one(doc! { "_id": user_id }, doc! { "$set": set_doc })
        .await?;
    get_user(state, user_id).await
}

pub struct ChangePasswordOutcome {
    pub auth: AuthResult,
    pub sessions_revoked: bool,
}

pub async fn change_password(
    state: &AppState,
    user_id: ObjectId,
    session_id: Option<ObjectId>,
    current_password: Option<String>,
    new_password: &str,
) -> Result<ChangePasswordOutcome, AppError> {
    let user = get_user(state, user_id).await?;
    let has_password = user.has_password || user.password_hash.is_some();
    if has_password {
        let current = current_password
            .filter(|c| !c.is_empty())
            .ok_or_else(|| AppError::bad_request("Vui lòng nhập mật khẩu hiện tại"))?;
        let ok = match &user.password_hash {
            Some(hash) => verify_password(current.clone(), hash.clone()).await,
            None => false,
        };
        if !ok {
            return Err(AppError::bad_request("Mật khẩu hiện tại không đúng"));
        }
        if current == new_password {
            return Err(AppError::bad_request(
                "Mật khẩu mới phải khác mật khẩu hiện tại",
            ));
        }
    }
    assert_password_policy(new_password, &user.email, &user.name)?;
    let hash = hash_password(new_password.to_string()).await?;
    super::service::set_password_fields(state, user.id, &hash).await?;

    let database = super::service::db(state)?;
    match session_id {
        Some(sid) => {
            sessions_coll(&database)
                .delete_many(doc! { "userId": user_id, "_id": { "$ne": sid } })
                .await?;
        }
        None => {
            sessions_coll(&database)
                .delete_many(doc! { "userId": user_id })
                .await?;
        }
    }

    // Cap lai token cho phien hien tai voi authVersion moi (token cu mat hieu luc ngay).
    if let Some(sid) = session_id {
        if let Some(session) = sessions_coll(&database)
            .find_one(doc! { "_id": sid, "userId": user_id })
            .await?
        {
            let new_ver = session.auth_version + 1;
            let refresh_token =
                sign_refresh_token(&state.config, &user.id.to_hex(), Some(&sid.to_hex()))?;
            let ttl_ms = if session.remember {
                (state.config.refresh_token_ttl_days as i64).saturating_mul(24 * 60 * 60 * 1000)
            } else {
                (state.config.session_refresh_ttl_hours as i64).saturating_mul(60 * 60 * 1000)
            };
            let now = now_dt();
            sessions_coll(&database)
                .update_one(
                    doc! { "_id": sid, "userId": user_id },
                    doc! {
                        "$inc": { "authVersion": 1 },
                        "$set": {
                            "tokenHash": hash_token(&refresh_token),
                            "expiresAt": dt_plus_ms(now, ttl_ms),
                            "lastUsedAt": now,
                            "updatedAt": now,
                        },
                        "$unset": { "prevTokenHash": "", "prevTokenExpiresAt": "" }
                    },
                )
                .await?;
            let access_token = sign_access_token(
                &state.config,
                &user.id.to_hex(),
                Some(&sid.to_hex()),
                new_ver,
            )?;
            return Ok(ChangePasswordOutcome {
                auth: AuthResult {
                    user: user.clone(),
                    access_token,
                    refresh_token,
                    remember: session.remember,
                },
                sessions_revoked: true,
            });
        }
    }
    let auth = create_session_tokens(state, &user, &Meta::default(), true).await?;
    Ok(ChangePasswordOutcome {
        auth,
        sessions_revoked: true,
    })
}

pub struct ResetOutcome {
    pub dev_reset_url: Option<String>,
}

pub async fn request_password_reset(
    state: &AppState,
    email: &str,
) -> Result<ResetOutcome, AppError> {
    let user = match super::service::find_user_by_email(state, email).await? {
        Some(u) => u,
        None => {
            return Ok(ResetOutcome {
                dev_reset_url: None,
            })
        }
    };
    let token = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let expires = dt_plus_ms(
        now_dt(),
        (state.config.password_reset_ttl_minutes as i64).saturating_mul(60 * 1000),
    );
    users_coll(&super::service::db(state)?)
        .update_one(
            doc! { "_id": user.id },
            doc! { "$set": {
                "passwordResetTokenHash": hash_token(&token),
                "passwordResetExpiresAt": expires,
                "updatedAt": now_dt(),
            }},
        )
        .await?;
    let reset_url = format!(
        "{}/reset-password?token={}",
        state.config.public_app_url(),
        token
    );
    // Gui mail o nen de thoi gian phan hoi khong lo email co ton tai qua do tre mang.
    {
        let http = state.http_client.clone();
        let cfg = state.config.clone();
        let to = user.email.clone();
        let name = user.name.clone();
        let url_for_mail = reset_url.clone();
        tokio::spawn(async move {
            send_password_reset_email(&http, &cfg, &to, &name, &url_for_mail).await;
        });
    }
    let expose = !state.config.is_production() && state.config.resend_api_key.is_empty();
    Ok(ResetOutcome {
        dev_reset_url: if expose { Some(reset_url) } else { None },
    })
}

pub async fn reset_password(
    state: &AppState,
    token: &str,
    new_password: &str,
) -> Result<(), AppError> {
    let hash = hash_token(token);
    let user = users_coll(&super::service::db(state)?)
        .find_one(doc! {
            "passwordResetTokenHash": hash,
            "passwordResetExpiresAt": { "$gt": now_dt() }
        })
        .await?
        .ok_or_else(|| {
            AppError::bad_request("Link đặt lại mật khẩu không hợp lệ hoặc đã hết hạn")
        })?;
    assert_password_policy(new_password, &user.email, &user.name)?;
    let new_hash = hash_password(new_password.to_string()).await?;
    super::service::set_password_fields(state, user.id, &new_hash).await?;
    sessions_coll(&super::service::db(state)?)
        .delete_many(doc! { "userId": user.id })
        .await?;
    Ok(())
}

fn device_label(user_agent: &str) -> String {
    let browser = if user_agent.contains("Edg/") {
        "Edge"
    } else if user_agent.contains("OPR/") {
        "Opera"
    } else if user_agent.contains("Firefox/") {
        "Firefox"
    } else if user_agent.contains("Chrome/") {
        "Chrome"
    } else if user_agent.contains("Safari/") {
        "Safari"
    } else {
        "Trình duyệt"
    };
    let os = if user_agent.contains("Android") {
        "Android"
    } else if user_agent.contains("iPhone")
        || user_agent.contains("iPad")
        || user_agent.contains("iPod")
    {
        "iOS"
    } else if user_agent.contains("Windows") {
        "Windows"
    } else if user_agent.contains("Mac OS X") {
        "macOS"
    } else if user_agent.contains("Linux") {
        "Linux"
    } else {
        ""
    };
    [browser, os]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" · ")
}

pub async fn list_sessions(
    state: &AppState,
    user_id: ObjectId,
    current_session_id: Option<ObjectId>,
) -> Result<Vec<SessionInfo>, AppError> {
    let mut cursor = sessions_coll(&super::service::db(state)?)
        .find(doc! { "userId": user_id })
        .sort(doc! { "lastUsedAt": -1, "createdAt": -1 })
        .await?;
    let mut out = Vec::new();
    while let Some(session) = cursor.next().await {
        let session = session?;
        out.push(SessionInfo {
            id: session.id.to_hex(),
            current: Some(session.id) == current_session_id,
            device: device_label(&session.user_agent),
            user_agent: session.user_agent.clone(),
            ip: session.ip.clone(),
            remember: session.remember,
            created_at: session.created_at.as_ref().map(crate::auth::store::fmt_dt),
            last_used_at: session
                .last_used_at
                .as_ref()
                .map(crate::auth::store::fmt_dt),
            expires_at: Some(crate::auth::store::fmt_dt(&session.expires_at)),
        });
    }
    Ok(out)
}

pub async fn revoke_session(
    state: &AppState,
    user_id: ObjectId,
    session_id: ObjectId,
) -> Result<bool, AppError> {
    let result = sessions_coll(&super::service::db(state)?)
        .delete_one(doc! { "_id": session_id, "userId": user_id })
        .await?;
    Ok(result.deleted_count > 0)
}

pub async fn revoke_other_sessions(
    state: &AppState,
    user_id: ObjectId,
    current_session_id: Option<ObjectId>,
) -> Result<u64, AppError> {
    let filter = match current_session_id {
        Some(sid) => doc! { "userId": user_id, "_id": { "$ne": sid } },
        None => doc! { "userId": user_id },
    };
    let result = sessions_coll(&super::service::db(state)?)
        .delete_many(filter)
        .await?;
    Ok(result.deleted_count)
}

pub fn today_key_vn() -> String {
    let shifted = chrono::Utc::now().timestamp_millis() + 7 * 60 * 60 * 1000;
    match chrono::DateTime::from_timestamp_millis(shifted) {
        Some(dt) => dt.format("%Y-%m-%d").to_string(),
        None => chrono::Utc::now().format("%Y-%m-%d").to_string(),
    }
}

#[derive(Debug, Default, Deserialize)]
struct AiUsageDoc {
    #[serde(default)]
    summarize: i64,
    #[serde(default)]
    translate: i64,
    #[serde(default)]
    ask: i64,
    #[serde(default)]
    search: i64,
    #[serde(default)]
    synthesize: i64,
    #[serde(default)]
    apply: i64,
    #[serde(default)]
    quiz: i64,
    #[serde(default)]
    vision: i64,
    #[serde(default)]
    mealplan: i64,
    #[serde(default)]
    muscle: i64,
    #[serde(default)]
    curriculum: i64,
    #[serde(rename = "tokensIn", default)]
    tokens_in: i64,
    #[serde(rename = "tokensOut", default)]
    tokens_out: i64,
    #[serde(rename = "costUsd", default, deserialize_with = "de_cost_usd")]
    cost_usd: f64,
}

fn de_cost_usd<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let v = bson::Bson::deserialize(deserializer)?;
    Ok(match v {
        bson::Bson::Double(d) => d,
        bson::Bson::Decimal128(d) => d.to_string().parse::<f64>().unwrap_or(0.0),
        bson::Bson::Int64(i) => i as f64,
        bson::Bson::Int32(i) => i as f64,
        _ => 0.0,
    })
}

pub async fn get_ai_usage(
    state: &AppState,
    user_id: ObjectId,
) -> Result<AiUsageResponse, AppError> {
    let date_key = today_key_vn();
    let coll = super::service::db(state)?.collection::<AiUsageDoc>("aiusages");
    let usage = coll
        .find_one(doc! { "userId": user_id, "dateKey": date_key.clone() })
        .await?
        .unwrap_or_default();
    Ok(AiUsageResponse {
        date_key,
        summarize: usage.summarize,
        translate: usage.translate,
        ask: usage.ask,
        search: usage.search,
        synthesize: usage.synthesize,
        apply: usage.apply,
        quiz: usage.quiz,
        vision: usage.vision,
        mealplan: usage.mealplan,
        muscle: usage.muscle,
        curriculum: usage.curriculum,
        limit: state.config.ai_daily_limit_per_user as i64,
        tokens_in: usage.tokens_in,
        tokens_out: usage.tokens_out,
        cost_usd: usage.cost_usd,
    })
}

pub use super::account_delete::delete_account;

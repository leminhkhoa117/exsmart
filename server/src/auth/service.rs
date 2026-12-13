use bson::{doc, oid::ObjectId, DateTime};
use mongodb::Database;

use crate::{app::AppState, error::AppError};

use super::{
    google::GoogleProfile,
    password::{assert_password_policy, burn_password_check, hash_password, verify_password},
    store::{now_dt, sessions_coll, users_coll, SessionDoc, UserDoc},
    tokens::{hash_token, sign_access_token, sign_refresh_token, verify_refresh_token},
};

pub const GENERIC_LOGIN_ERROR: &str = "Email hoặc mật khẩu không đúng";
const REFRESH_ROTATE_GRACE_MS: i64 = 2 * 60 * 1000;

#[derive(Debug, Clone, Default)]
pub struct Meta {
    pub user_agent: String,
    pub ip: String,
}

impl Meta {
    pub fn new(user_agent: &str, ip: &str) -> Self {
        Meta {
            user_agent: user_agent.chars().take(300).collect(),
            ip: ip.chars().take(80).collect(),
        }
    }
}

pub struct AuthResult {
    pub user: UserDoc,
    pub access_token: String,
    pub refresh_token: String,
    pub remember: bool,
}

pub fn db(state: &AppState) -> Result<Database, AppError> {
    state.db.clone().ok_or_else(|| {
        tracing::error!("Thieu MongoDB trong AppState");
        AppError::internal()
    })
}

pub fn dt_plus_ms(dt: DateTime, ms: i64) -> DateTime {
    DateTime::from_millis(dt.timestamp_millis() + ms)
}

fn session_ttl_ms(state: &AppState, remember: bool) -> i64 {
    if remember {
        (state.config.refresh_token_ttl_days as i64).saturating_mul(24 * 60 * 60 * 1000)
    } else {
        (state.config.session_refresh_ttl_hours as i64).saturating_mul(60 * 60 * 1000)
    }
}

/** Tao phien moi cho mot thiet bi va tra cap token gan voi session do. */
pub async fn create_session_tokens(
    state: &AppState,
    user: &UserDoc,
    meta: &Meta,
    remember: bool,
) -> Result<AuthResult, AppError> {
    let database = db(state)?;
    let sid = ObjectId::new();
    let user_hex = user.id.to_hex();
    let refresh_token = sign_refresh_token(&state.config, &user_hex, Some(&sid.to_hex()))?;
    let now = now_dt();
    let session = SessionDoc {
        id: sid,
        user_id: user.id,
        token_hash: hash_token(&refresh_token),
        prev_token_hash: None,
        prev_token_expires_at: None,
        expires_at: dt_plus_ms(now, session_ttl_ms(state, remember)),
        remember,
        auth_version: 0,
        user_agent: meta.user_agent.clone(),
        ip: meta.ip.clone(),
        last_used_at: Some(now),
        created_at: Some(now),
        updated_at: Some(now),
    };
    sessions_coll(&database).insert_one(&session).await?;
    let access_token = sign_access_token(&state.config, &user_hex, Some(&sid.to_hex()), 0)?;
    Ok(AuthResult {
        user: user.clone(),
        access_token,
        refresh_token,
        remember,
    })
}

/** Xoay token trong cung phien bang conditional update tren tokenHash hien tai (CAS):
 * tra ve Ok(None) neu mot request song song da xoay truoc (caller doc lai va thu lai trong an han). */
pub async fn rotate_session_tokens(
    state: &AppState,
    session: &SessionDoc,
    user: &UserDoc,
    meta: &Meta,
) -> Result<Option<AuthResult>, AppError> {
    let database = db(state)?;
    let remember = session.remember;
    let user_hex = user.id.to_hex();
    let refresh_token = sign_refresh_token(&state.config, &user_hex, Some(&session.id.to_hex()))?;
    let now = now_dt();
    let mut set = doc! {
        "prevTokenHash": session.token_hash.clone(),
        "prevTokenExpiresAt": dt_plus_ms(now, REFRESH_ROTATE_GRACE_MS),
        "tokenHash": hash_token(&refresh_token),
        "expiresAt": dt_plus_ms(now, session_ttl_ms(state, remember)),
        "lastUsedAt": now,
        "updatedAt": now,
    };
    if !meta.ip.is_empty() {
        set.insert("ip", meta.ip.clone());
    }
    let res = sessions_coll(&database)
        .update_one(
            doc! { "_id": session.id, "userId": user.id, "tokenHash": session.token_hash.clone() },
            doc! { "$set": set },
        )
        .await?;
    if res.matched_count == 0 {
        return Ok(None);
    }
    let access_token = sign_access_token(
        &state.config,
        &user_hex,
        Some(&session.id.to_hex()),
        session.auth_version,
    )?;
    Ok(Some(AuthResult {
        user: user.clone(),
        access_token,
        refresh_token,
        remember,
    }))
}

pub async fn find_user_by_email(
    state: &AppState,
    email: &str,
) -> Result<Option<UserDoc>, AppError> {
    Ok(users_coll(&db(state)?)
        .find_one(doc! { "email": email })
        .await?)
}

pub async fn find_user_by_id(state: &AppState, id: ObjectId) -> Result<Option<UserDoc>, AppError> {
    Ok(users_coll(&db(state)?).find_one(doc! { "_id": id }).await?)
}

pub async fn set_password_fields(
    state: &AppState,
    user_id: ObjectId,
    password_hash: &str,
) -> Result<(), AppError> {
    users_coll(&db(state)?)
        .update_one(
            doc! { "_id": user_id },
            doc! {
                "$set": {
                    "passwordHash": password_hash,
                    "hasPassword": true,
                    "passwordChangedAt": now_dt(),
                    "failedLoginAttempts": 0,
                    "updatedAt": now_dt(),
                },
                "$unset": {
                    "lockedUntil": "",
                    "passwordResetTokenHash": "",
                    "passwordResetExpiresAt": "",
                    "refreshTokenHash": "",
                    "refreshTokenExpiresAt": "",
                    "prevRefreshTokenHash": "",
                    "prevRefreshTokenExpiresAt": "",
                }
            },
        )
        .await?;
    Ok(())
}

async fn register_failed_login(state: &AppState, user: &UserDoc) -> Result<(), AppError> {
    const MAX_FAILED: i64 = 5;
    // $inc nguyen tu de nhieu request song song cung sai khong pha loang bo dem.
    users_coll(&db(state)?)
        .update_one(
            doc! { "_id": user.id },
            doc! { "$inc": { "failedLoginAttempts": 1 } },
        )
        .await?;
    if let Some(fresh) = find_user_by_id(state, user.id).await? {
        if fresh.failed_login_attempts >= MAX_FAILED {
            users_coll(&db(state)?)
                .update_one(
                    doc! { "_id": user.id },
                    doc! { "$set": {
                        "failedLoginAttempts": 0,
                        "lockedUntil": dt_plus_ms(now_dt(), 15 * 60 * 1000),
                    }},
                )
                .await?;
        }
    }
    Ok(())
}

async fn clear_failed_logins(state: &AppState, user: &UserDoc) -> Result<(), AppError> {
    if user.failed_login_attempts == 0 && user.locked_until.is_none() {
        return Ok(());
    }
    users_coll(&db(state)?)
        .update_one(
            doc! { "_id": user.id },
            doc! {
                "$set": { "failedLoginAttempts": 0 },
                "$unset": { "lockedUntil": "" }
            },
        )
        .await?;
    Ok(())
}

pub async fn register_user(
    state: &AppState,
    email: &str,
    password: &str,
    name: &str,
    remember: bool,
    meta: &Meta,
) -> Result<AuthResult, AppError> {
    assert_password_policy(password, email, name)?;
    if find_user_by_email(state, email).await?.is_some() {
        return Err(AppError::conflict("Email đã được đăng ký"));
    }
    let now = now_dt();
    let user = UserDoc {
        id: ObjectId::new(),
        email: email.to_string(),
        password_hash: Some(hash_password(password.to_string()).await?),
        has_password: true,
        google_id: None,
        google_linked: false,
        email_verified: false,
        avatar_url: None,
        name: name.trim().to_string(),
        profile: Default::default(),
        onboarding_required: true,
        password_changed_at: Some(now),
        failed_login_attempts: 0,
        locked_until: None,
        password_reset_token_hash: None,
        password_reset_expires_at: None,
        refresh_token_hash: None,
        refresh_token_expires_at: None,
        prev_refresh_token_hash: None,
        prev_refresh_token_expires_at: None,
        created_at: Some(now),
        updated_at: Some(now),
    };
    users_coll(&db(state)?).insert_one(&user).await?;
    create_session_tokens(state, &user, meta, remember).await
}

pub async fn login_user(
    state: &AppState,
    email: &str,
    password: &str,
    remember: bool,
    meta: &Meta,
) -> Result<AuthResult, AppError> {
    let generic = || AppError::unauthorized_msg(GENERIC_LOGIN_ERROR);
    let user = match find_user_by_email(state, email).await? {
        Some(u) => u,
        None => {
            burn_password_check(password).await;
            return Err(generic());
        }
    };
    if let Some(locked) = user.locked_until {
        if locked > now_dt() {
            burn_password_check(password).await;
            return Err(generic());
        }
    }
    let has_password = user.has_password || user.password_hash.is_some();
    let ok = match (&user.password_hash, has_password) {
        (Some(hash), true) => verify_password(password.to_string(), hash.clone()).await,
        _ => false,
    };
    if !ok {
        // Chi dot bcrypt gia khi chua ton lan verify that nao (tai khoan khong co hash):
        // sai mat khau that da ton thoi gian bang 1 lan verify roi.
        if user.password_hash.is_none() {
            burn_password_check(password).await;
        }
        let _ = register_failed_login(state, &user).await;
        return Err(generic());
    }
    if !user.has_password {
        users_coll(&db(state)?)
            .update_one(
                doc! { "_id": user.id },
                doc! { "$set": { "hasPassword": true } },
            )
            .await?;
    }
    clear_failed_logins(state, &user).await?;
    let result = create_session_tokens(state, &user, meta, remember).await?;
    let _ = sessions_coll(&db(state)?)
        .delete_many(doc! { "userId": user.id, "expiresAt": { "$lt": now_dt() } })
        .await;
    Ok(result)
}

/// Dang nhap Google: lien ket theo email chi khi Google da xac minh email (google.rs dam bao).
pub async fn login_with_google(
    state: &AppState,
    profile: &GoogleProfile,
    meta: &Meta,
    remember: bool,
) -> Result<AuthResult, AppError> {
    let database = db(state)?;
    let mut user = users_coll(&database)
        .find_one(doc! { "googleId": profile.sub.clone() })
        .await?;
    if user.is_none() {
        user = find_user_by_email(state, &profile.email).await?;
    }
    let user = match user {
        Some(mut u) => {
            if let Some(existing_gid) = &u.google_id {
                if existing_gid != &profile.sub {
                    return Err(AppError::conflict(
                        "Email này đã liên kết với một tài khoản Google khác",
                    ));
                }
            }
            let mut changed = false;
            if u.google_id.is_none() {
                u.google_id = Some(profile.sub.clone());
                u.google_linked = true;
                changed = true;
            }
            if !profile.picture.is_empty()
                && u.avatar_url.as_deref() != Some(profile.picture.as_str())
            {
                u.avatar_url = Some(profile.picture.clone());
                changed = true;
            }
            if !u.email_verified {
                u.email_verified = true;
                changed = true;
            }
            if changed {
                u.updated_at = Some(now_dt());
                users_coll(&database)
                    .update_one(
                        doc! { "_id": u.id },
                        doc! { "$set": {
                            "googleId": u.google_id.clone(),
                            "googleLinked": u.google_linked,
                            "avatarUrl": u.avatar_url.clone(),
                            "emailVerified": u.email_verified,
                            "updatedAt": now_dt(),
                        }},
                    )
                    .await?;
            }
            u
        }
        None => {
            let now = now_dt();
            let new_user = UserDoc {
                id: ObjectId::new(),
                email: profile.email.clone(),
                password_hash: None,
                has_password: false,
                google_id: Some(profile.sub.clone()),
                google_linked: true,
                email_verified: true,
                avatar_url: if profile.picture.is_empty() {
                    None
                } else {
                    Some(profile.picture.clone())
                },
                name: profile.name.clone(),
                profile: Default::default(),
                onboarding_required: true,
                password_changed_at: None,
                failed_login_attempts: 0,
                locked_until: None,
                password_reset_token_hash: None,
                password_reset_expires_at: None,
                refresh_token_hash: None,
                refresh_token_expires_at: None,
                prev_refresh_token_hash: None,
                prev_refresh_token_expires_at: None,
                created_at: Some(now),
                updated_at: Some(now),
            };
            match users_coll(&database).insert_one(&new_user).await {
                Ok(_) => new_user,
                Err(e) => {
                    // Hai tab callback cung luc: doc lai thay vi 500.
                    if format!("{e}").contains("E11000") {
                        match users_coll(&database)
                            .find_one(doc! { "googleId": profile.sub.clone() })
                            .await?
                        {
                            Some(u) => u,
                            None => return Err(AppError::from(e)),
                        }
                    } else {
                        return Err(AppError::from(e));
                    }
                }
            }
        }
    };
    let result = create_session_tokens(state, &user, meta, remember).await?;
    let _ = sessions_coll(&database)
        .delete_many(doc! { "userId": user.id, "expiresAt": { "$lt": now_dt() } })
        .await;
    Ok(result)
}

pub async fn rotate_session(
    state: &AppState,
    refresh_token: Option<&str>,
    meta: &Meta,
) -> Result<AuthResult, AppError> {
    let token = refresh_token
        .filter(|t| !t.is_empty())
        .ok_or_else(|| AppError::unauthorized_msg("Không có refresh token"))?;
    let payload = verify_refresh_token(&state.config, token)?;
    let database = db(state)?;
    let now = now_dt();
    let token_hash = hash_token(token);

    if let Some(sid_str) = &payload.sid {
        let sid = ObjectId::parse_str(sid_str)
            .map_err(|_| AppError::unauthorized_msg("Phiên đăng nhập không tồn tại"))?;
        let sub = ObjectId::parse_str(&payload.sub)
            .map_err(|_| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
        // CAS retry: hai refresh song song cung doc mot tokenHash; luot thua doc lai
        // va xoay tiep trong cua so an han thay vi tu da phien.
        for _attempt in 0..2 {
            let session = sessions_coll(&database)
                .find_one(doc! { "_id": sid, "userId": sub })
                .await?
                .ok_or_else(|| AppError::unauthorized_msg("Phiên đăng nhập không tồn tại"))?;
            if session.expires_at <= now {
                let _ = sessions_coll(&database)
                    .delete_one(doc! { "_id": sid, "userId": sub })
                    .await;
                return Err(AppError::unauthorized_msg(
                    "Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại",
                ));
            }
            let matches_current = session.token_hash == token_hash;
            let in_grace = session.prev_token_hash.as_deref() == Some(token_hash.as_str())
                && session
                    .prev_token_expires_at
                    .map(|t| t > now)
                    .unwrap_or(false);
            if !matches_current && !in_grace {
                let _ = sessions_coll(&database)
                    .delete_one(doc! { "_id": sid, "userId": sub })
                    .await;
                return Err(AppError::unauthorized_msg(
                    "Phiên đăng nhập không hợp lệ, vui lòng đăng nhập lại",
                ));
            }
            let user = find_user_by_id(state, sub)
                .await?
                .ok_or_else(|| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
            match rotate_session_tokens(state, &session, &user, meta).await? {
                Some(result) => return Ok(result),
                None => continue,
            }
        }
        return Err(AppError::unauthorized_msg(
            "Phiên đăng nhập không hợp lệ, vui lòng đăng nhập lại",
        ));
    }

    // Token kieu cu (truoc khi co session): xac thuc theo User roi nang cap sang session moi.
    let sub = ObjectId::parse_str(&payload.sub)
        .map_err(|_| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
    let user = find_user_by_id(state, sub)
        .await?
        .ok_or_else(|| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
    let matches_current = user.refresh_token_hash.as_deref() == Some(token_hash.as_str());
    let in_grace = user.prev_refresh_token_hash.as_deref() == Some(token_hash.as_str())
        && user
            .prev_refresh_token_expires_at
            .map(|t| t > now)
            .unwrap_or(false);
    let not_expired = user
        .refresh_token_expires_at
        .map(|t| t > now)
        .unwrap_or(false);
    if (!matches_current && !in_grace) || !not_expired {
        return Err(AppError::unauthorized_msg(
            "Phiên đăng nhập không hợp lệ, vui lòng đăng nhập lại",
        ));
    }
    let result = create_session_tokens(state, &user, meta, true).await?;
    users_coll(&database)
        .update_one(
            doc! { "_id": user.id },
            doc! { "$unset": {
                "refreshTokenHash": "",
                "refreshTokenExpiresAt": "",
                "prevRefreshTokenHash": "",
                "prevRefreshTokenExpiresAt": "",
            }},
        )
        .await?;
    Ok(result)
}

pub async fn logout_user(
    state: &AppState,
    session_id: Option<ObjectId>,
    user_id: ObjectId,
) -> Result<(), AppError> {
    let database = db(state)?;
    if let Some(sid) = session_id {
        sessions_coll(&database)
            .delete_one(doc! { "_id": sid, "userId": user_id })
            .await?;
        return Ok(());
    }
    sessions_coll(&database)
        .delete_many(doc! { "userId": user_id })
        .await?;
    users_coll(&database)
        .update_one(
            doc! { "_id": user_id },
            doc! { "$unset": {
                "refreshTokenHash": "",
                "refreshTokenExpiresAt": "",
                "prevRefreshTokenHash": "",
                "prevRefreshTokenExpiresAt": "",
            }},
        )
        .await?;
    Ok(())
}

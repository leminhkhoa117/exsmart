pub mod account;
pub mod account_delete;
pub mod extract;
pub mod google;
pub mod mailer;
pub mod password;
pub mod rate;
pub mod service;
pub mod store;
pub mod tokens;
pub mod validation;

use std::{
    collections::HashMap,
    net::SocketAddr,
    time::{Duration, Instant},
};

use axum::{
    extract::{Json, Query, State},
    http::{HeaderMap, StatusCode},
    middleware,
    response::{IntoResponse, Redirect},
    routing::{get, post},
    Router,
};
use axum_extra::extract::cookie::CookieJar;
use serde_json::{json, Value};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{app::AppState, error::AppError};

use extract::AuthUser;
use rate::{request_ip, ClientAddr};
use service::{login_user, register_user, rotate_session, Meta};
use store::user_to_dto;
use tokens::{
    apply_auth_cookies, apply_oauth_cookie, clear_auth_cookies, clear_oauth_cookie, hash_token,
    read_oauth_cookie, REFRESH_COOKIE,
};
use validation::{
    validate_forgot, validate_login, validate_register, validate_reset, ForgotPasswordRequest,
    JsonBody, LoginRequest, RegisterRequest, ResetPasswordRequest,
};

fn meta_from(
    headers: &HeaderMap,
    connect: Option<SocketAddr>,
    cfg: &crate::config::Config,
) -> Meta {
    let ua = headers
        .get("user-agent")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    Meta::new(ua, &request_ip(headers, connect, cfg))
}

fn with_auth_cookies(jar: CookieJar, state: &AppState, result: &service::AuthResult) -> CookieJar {
    apply_auth_cookies(
        jar,
        &state.config,
        &result.access_token,
        &result.refresh_token,
        result.remember,
    )
}

pub async fn providers(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({ "data": { "google": google::google_configured(&state.config) } }))
}

pub async fn register(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect: ClientAddr,
    payload: JsonBody<RegisterRequest>,
) -> Result<(StatusCode, CookieJar, Json<Value>), AppError> {
    let req = payload.0?;
    let v = validate_register(req)?;
    let meta = meta_from(&headers, connect.0, &state.config);
    let result = register_user(&state, &v.email, &v.password, &v.name, v.remember, &meta).await?;
    let jar = with_auth_cookies(jar, &state, &result);
    Ok((
        StatusCode::CREATED,
        jar,
        Json(json!({ "data": { "user": user_to_dto(&result.user) } })),
    ))
}

pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect: ClientAddr,
    payload: JsonBody<LoginRequest>,
) -> Result<(CookieJar, Json<Value>), AppError> {
    let req = payload.0?;
    let v = validate_login(req)?;
    let meta = meta_from(&headers, connect.0, &state.config);
    // Login limiter theo IP + hash email: ghi nhan truoc khi verify (chong burst song song),
    // thanh cong thi giam lai (chi dem lan that bai nhu ban cu).
    let login_key = format!("login:{}:{}", meta.ip, &hash_token(&v.email)[..16]);
    let limiter_on = state.config.node_env != "test";
    if limiter_on {
        if !state.rate_limiter.check_only_at(
            &login_key,
            10,
            Duration::from_secs(15 * 60),
            Instant::now(),
        ) {
            return Err(AppError::rate_limited(
                "Quá nhiều lần đăng nhập sai cho tài khoản này. Vui lòng thử lại sau 15 phút.",
            ));
        }
        state
            .rate_limiter
            .record_failure(&login_key, Duration::from_secs(15 * 60));
    }
    let result = match login_user(&state, &v.email, &v.password, v.remember, &meta).await {
        Ok(r) => {
            if limiter_on {
                state
                    .rate_limiter
                    .record_success(&login_key, Duration::from_secs(15 * 60));
            }
            r
        }
        Err(e) => return Err(e),
    };
    let jar = with_auth_cookies(jar, &state, &result);
    Ok((
        jar,
        Json(json!({ "data": { "user": user_to_dto(&result.user) } })),
    ))
}

pub async fn refresh(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect: ClientAddr,
) -> Result<(CookieJar, Json<Value>), AppError> {
    let token = jar.get(REFRESH_COOKIE).map(|c| c.value().to_string());
    let meta = meta_from(&headers, connect.0, &state.config);
    let result = rotate_session(&state, token.as_deref(), &meta).await?;
    let jar = with_auth_cookies(jar, &state, &result);
    Ok((
        jar,
        Json(json!({ "data": { "user": user_to_dto(&result.user) } })),
    ))
}

pub async fn logout(
    State(state): State<AppState>,
    jar: CookieJar,
    auth: AuthUser,
) -> Result<(CookieJar, Json<Value>), AppError> {
    service::logout_user(&state, auth.session_id, auth.user_id).await?;
    let jar = clear_auth_cookies(jar, &state.config);
    Ok((jar, Json(json!({ "data": { "ok": true } }))))
}

pub async fn google_start(
    State(state): State<AppState>,
    jar: CookieJar,
    Query(params): Query<HashMap<String, String>>,
) -> Result<(CookieJar, Redirect), AppError> {
    if !google::google_configured(&state.config) {
        return Err(AppError::coded(
            StatusCode::SERVICE_UNAVAILABLE,
            "GOOGLE_NOT_CONFIGURED",
            "Đăng nhập Google chưa được cấu hình trên máy chủ",
        ));
    }
    let remember_raw = params
        .get("remember")
        .map(|s| s.to_lowercase())
        .unwrap_or_default();
    let remember = !matches!(remember_raw.as_str(), "0" | "false");
    let (url, cookie_data) = google::create_google_auth_request(&state.config, remember);
    let jar = apply_oauth_cookie(jar, &state.config, &cookie_data);
    Ok((jar, Redirect::to(&url)))
}

pub async fn google_callback(
    State(state): State<AppState>,
    jar: CookieJar,
    headers: HeaderMap,
    connect: ClientAddr,
    Query(params): Query<HashMap<String, String>>,
) -> Result<(CookieJar, Redirect), AppError> {
    let client = state.config.primary_client_origin();
    let fail = |jar: CookieJar, reason: &str| {
        (
            jar,
            Redirect::to(&format!("{client}/login?oauth=error&reason={reason}")),
        )
    };
    let stored = read_oauth_cookie(&jar);
    let jar = clear_oauth_cookie(jar, &state.config);

    if params.contains_key("error") {
        return Ok(fail(jar, "denied"));
    }
    let code = params.get("code").cloned().unwrap_or_default();
    let callback_state = params.get("state").cloned().unwrap_or_default();
    let stored = match stored {
        Some(s) if !code.is_empty() && !callback_state.is_empty() && s.state == callback_state => s,
        _ => return Ok(fail(jar, "invalid_state")),
    };

    let profile = match google::exchange_google_code(
        &state.http_client,
        &state.config,
        &code,
        &stored.verifier,
    )
    .await
    {
        Ok(p) => p,
        Err(e) => {
            let reason = if e.code().starts_with("GOOGLE_") {
                e.code().to_string()
            } else {
                "failed".to_string()
            };
            tracing::warn!(error = %e, "Đăng nhập Google thất bại");
            return Ok(fail(jar, &reason));
        }
    };
    let meta = meta_from(&headers, connect.0, &state.config);
    let remember = stored.remember.unwrap_or(true);
    match service::login_with_google(&state, &profile, &meta, remember).await {
        Ok(result) => {
            let dest = if result.user.onboarding_required {
                "/welcome"
            } else {
                "/"
            };
            let jar = with_auth_cookies(jar, &state, &result);
            Ok((jar, Redirect::to(&format!("{client}{dest}"))))
        }
        Err(e) => {
            let reason = if e.code().starts_with("GOOGLE_") {
                e.code().to_string()
            } else {
                "failed".to_string()
            };
            Ok(fail(jar, &reason))
        }
    }
}

pub async fn forgot_password(
    State(state): State<AppState>,
    payload: JsonBody<ForgotPasswordRequest>,
) -> Result<Json<Value>, AppError> {
    let req = payload.0?;
    let email = validate_forgot(req)?;
    let outcome = account::request_password_reset(&state, &email).await?;
    let mut data = serde_json::Map::new();
    data.insert("requested".to_string(), Value::Bool(true));
    if let Some(url) = outcome.dev_reset_url {
        data.insert("devResetUrl".to_string(), Value::String(url));
    }
    Ok(Json(json!({ "data": Value::Object(data) })))
}

pub async fn reset_password(
    State(state): State<AppState>,
    payload: JsonBody<ResetPasswordRequest>,
) -> Result<Json<Value>, AppError> {
    let req = payload.0?;
    let (token, new_password) = validate_reset(req)?;
    account::reset_password(&state, &token, &new_password).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router(state: AppState) -> Router<AppState> {
    let auth_limited =
        |state: AppState| middleware::from_fn_with_state(state, rate::auth_limiter_mw);
    Router::new()
        .route("/providers", get(providers))
        .route(
            "/google/start",
            get(google_start).layer(auth_limited(state.clone())),
        )
        .route(
            "/google/callback",
            get(google_callback).layer(auth_limited(state.clone())),
        )
        .route(
            "/register",
            post(register).layer(auth_limited(state.clone())),
        )
        .route("/login", post(login).layer(auth_limited(state.clone())))
        .route("/refresh", post(refresh).layer(auth_limited(state.clone())))
        .route("/logout", post(logout))
        .route(
            "/forgot-password",
            post(forgot_password).layer(middleware::from_fn_with_state(
                state.clone(),
                rate::forgot_password_limiter_mw,
            )),
        )
        .route(
            "/reset-password",
            post(reset_password).layer(auth_limited(state.clone())),
        )
        .layer(SetResponseHeaderLayer::overriding(
            axum::http::header::CACHE_CONTROL,
            axum::http::HeaderValue::from_static("no-store"),
        ))
}

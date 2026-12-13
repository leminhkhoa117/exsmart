use axum::{
    extract::{Json, Path, State},
    http::{header::CACHE_CONTROL, HeaderValue, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{delete, get, post},
    Router,
};
use axum_extra::extract::cookie::CookieJar;
use bson::oid::ObjectId;
use serde_json::{json, Value};
use tower_http::set_header::SetResponseHeaderLayer;

use crate::{
    app::AppState,
    auth::{
        account,
        extract::AuthUser,
        tokens::{apply_auth_cookies, clear_auth_cookies},
        validation::{
            validate_change_password, validate_delete_account, validate_update_me,
            ChangePasswordRequest, DeleteAccountRequest, JsonBody, UpdateMeRequest,
        },
    },
    error::AppError,
};

use crate::auth::store::{age_of, user_to_dto};

pub async fn get_me(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = account::get_user(&state, auth.user_id).await?;
    let age = age_of(&user);
    Ok(Json(
        json!({ "data": { "user": user_to_dto(&user), "age": age } }),
    ))
}

pub async fn update_me(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<UpdateMeRequest>,
) -> Result<impl IntoResponse, AppError> {
    let req = payload.0?;
    let (name, profile) = validate_update_me(req)?;
    let user = account::update_user(&state, auth.user_id, name, profile).await?;
    let age = age_of(&user);
    Ok(Json(
        json!({ "data": { "user": user_to_dto(&user), "age": age } }),
    ))
}

pub async fn welcome_seen(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = account::mark_intro_seen(&state, auth.user_id).await?;
    let age = age_of(&user);
    Ok(Json(
        json!({ "data": { "user": user_to_dto(&user), "age": age } }),
    ))
}

pub async fn ai_usage(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let usage = account::get_ai_usage(&state, auth.user_id).await?;
    Ok(Json(json!({ "data": usage })))
}

pub async fn change_password(
    State(state): State<AppState>,
    jar: CookieJar,
    auth: AuthUser,
    payload: JsonBody<ChangePasswordRequest>,
) -> Result<(CookieJar, Json<Value>), AppError> {
    let req = payload.0?;
    let (current, new_password) = validate_change_password(req)?;
    let outcome = account::change_password(
        &state,
        auth.user_id,
        auth.session_id,
        current,
        &new_password,
    )
    .await?;
    let jar = apply_auth_cookies(
        jar,
        &state.config,
        &outcome.auth.access_token,
        &outcome.auth.refresh_token,
        outcome.auth.remember,
    );
    Ok((
        jar,
        Json(json!({ "data": {
            "user": user_to_dto(&outcome.auth.user),
            "age": age_of(&outcome.auth.user),
            "sessionsRevoked": outcome.sessions_revoked,
        }})),
    ))
}

pub async fn list_sessions(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let sessions = account::list_sessions(&state, auth.user_id, auth.session_id).await?;
    Ok(Json(json!({ "data": { "sessions": sessions } })))
}

pub async fn revoke_session(
    State(state): State<AppState>,
    jar: CookieJar,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<(CookieJar, Json<Value>), AppError> {
    let sid = ObjectId::parse_str(&id)
        .map_err(|_| AppError::coded(StatusCode::BAD_REQUEST, "INVALID_ID", "ID không hợp lệ"))?;
    let revoked = account::revoke_session(&state, auth.user_id, sid).await?;
    if !revoked {
        return Err(AppError::not_found("Không tìm thấy phiên"));
    }
    let current = auth.session_id == Some(sid);
    let jar = if current {
        clear_auth_cookies(jar, &state.config)
    } else {
        jar
    };
    Ok((
        jar,
        Json(json!({ "data": { "revoked": true, "current": current } })),
    ))
}

pub async fn revoke_other_sessions(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let revoked = account::revoke_other_sessions(&state, auth.user_id, auth.session_id).await?;
    Ok(Json(json!({ "data": { "revoked": revoked } })))
}

pub async fn delete_me(
    State(state): State<AppState>,
    jar: CookieJar,
    auth: AuthUser,
    payload: JsonBody<DeleteAccountRequest>,
) -> Result<(CookieJar, Json<Value>), AppError> {
    // Body rong da duoc JsonBody coi la {} (khong co mat khau).
    let req = payload.0?;
    let password = validate_delete_account(req)?;
    account::delete_account(&state, auth.user_id, password).await?;
    let jar = clear_auth_cookies(jar, &state.config);
    Ok((jar, Json(json!({ "data": { "ok": true } }))))
}

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/", get(get_me).patch(update_me).delete(delete_me))
        .route("/ai-usage", get(ai_usage))
        .route("/welcome-seen", post(welcome_seen))
        .route(
            "/password",
            post(change_password).layer(middleware::from_fn_with_state(
                state,
                crate::auth::rate::auth_limiter_mw,
            )),
        )
        .route(
            "/sessions",
            get(list_sessions).delete(revoke_other_sessions),
        )
        .route("/sessions/{id}", delete(revoke_session))
        .layer(SetResponseHeaderLayer::overriding(
            CACHE_CONTROL,
            HeaderValue::from_static("no-store"),
        ))
}

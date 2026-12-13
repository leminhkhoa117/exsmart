use axum::{
    extract::{FromRef, FromRequestParts, State},
    http::request::Parts,
};
use bson::{doc, oid::ObjectId};

use crate::{app::AppState, error::AppError};

use super::{
    store::{sessions_coll, users_coll},
    tokens::{verify_access_token, ACCESS_COOKIE},
};

/// Nguoi dung da xac thuc kem phien hien tai (neu co).
/// Kiem tra phien trong DB moi request de logout/doi mat khau thu hoi ngay (port requireAuth cu).
#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: ObjectId,
    pub session_id: Option<ObjectId>,
}

fn bearer_or_cookie(headers: &axum::http::HeaderMap) -> Option<String> {
    if let Some(v) = headers
        .get("authorization")
        .and_then(|h| h.to_str().ok())
        .and_then(|s| s.strip_prefix("Bearer "))
    {
        let t = v.trim();
        if !t.is_empty() {
            return Some(t.to_string());
        }
    }
    let cookie_header = headers.get("cookie").and_then(|h| h.to_str().ok())?;
    for part in cookie_header.split(';') {
        let part = part.trim();
        if let Some(value) = part.strip_prefix(&format!("{ACCESS_COOKIE}=")) {
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
    AppState: FromRef<S>,
{
    type Rejection = AppError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        let State(app) = State::<AppState>::from_request_parts(parts, state)
            .await
            .unwrap();
        let token = bearer_or_cookie(&parts.headers).ok_or_else(AppError::unauthorized)?;
        let payload = verify_access_token(&app.config, &token)?;
        let sub = ObjectId::parse_str(&payload.sub)
            .map_err(|_| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
        let database = app.db.clone().ok_or_else(AppError::internal)?;

        if let Some(sid_str) = &payload.sid {
            let sid = ObjectId::parse_str(sid_str).map_err(|_| {
                AppError::unauthorized_msg("Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại")
            })?;
            let session = sessions_coll(&database)
                .find_one(doc! { "_id": sid, "userId": sub })
                .await?;
            let session = session.ok_or_else(|| {
                AppError::unauthorized_msg("Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại")
            })?;
            // So sanh thoi gian bang millis de tranh lech kieu du lieu.
            let now_ms = crate::auth::store::now_dt().timestamp_millis();
            if session.expires_at.timestamp_millis() <= now_ms {
                return Err(AppError::unauthorized_msg(
                    "Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại",
                ));
            }
            if payload.ver.unwrap_or(0) != session.auth_version {
                return Err(AppError::unauthorized_msg(
                    "Phiên đăng nhập đã thay đổi, vui lòng đăng nhập lại",
                ));
            }
            return Ok(AuthUser {
                user_id: sub,
                session_id: Some(sid),
            });
        }

        // Access token kieu cu khong co sid: kiem tra user + mat khau chua doi sau iat.
        let user = users_coll(&database)
            .find_one(doc! { "_id": sub })
            .await?
            .ok_or_else(|| AppError::unauthorized_msg("Tài khoản không tồn tại"))?;
        if let (Some(changed), Some(iat)) = (user.password_changed_at, payload.iat) {
            if iat.saturating_mul(1000) < changed.timestamp_millis() {
                return Err(AppError::unauthorized_msg(
                    "Mật khẩu đã thay đổi, vui lòng đăng nhập lại",
                ));
            }
        }
        Ok(AuthUser {
            user_id: sub,
            session_id: None,
        })
    }
}

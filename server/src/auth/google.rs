use std::time::Duration;

use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::{config::Config, error::AppError};

use super::tokens::OAuthCookieData;

pub const GOOGLE_AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
const GOOGLE_TOKEN_URL: &str = "https://oauth2.googleapis.com/token";
const GOOGLE_USERINFO_URL: &str = "https://openidconnect.googleapis.com/v1/userinfo";

#[derive(Debug, Clone)]
pub struct GoogleProfile {
    pub sub: String,
    pub email: String,
    pub name: String,
    pub picture: String,
}

pub fn google_configured(cfg: &Config) -> bool {
    !cfg.google_client_id.is_empty() && !cfg.google_client_secret.is_empty()
}

pub fn google_redirect_uri(cfg: &Config) -> String {
    if !cfg.google_redirect_uri.is_empty() {
        cfg.google_redirect_uri.clone()
    } else {
        format!("{}/api/auth/google/callback", cfg.primary_client_origin())
    }
}

/// Sinh state + PKCE (S256), tra kem payload de luu cookie tam.
pub fn create_google_auth_request(cfg: &Config, remember: bool) -> (String, OAuthCookieData) {
    let state = format!(
        "{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let verifier = format!(
        "{}{}{}",
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple(),
        uuid::Uuid::new_v4().simple()
    );
    let challenge = URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()));
    let mut url = reqwest::Url::parse(GOOGLE_AUTH_URL).expect("google auth url static");
    {
        let mut q = url.query_pairs_mut();
        q.append_pair("client_id", &cfg.google_client_id)
            .append_pair("redirect_uri", &google_redirect_uri(cfg))
            .append_pair("response_type", "code")
            .append_pair("scope", "openid email profile")
            .append_pair("state", &state)
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", "S256")
            .append_pair("access_type", "online")
            .append_pair("prompt", "select_account");
    }
    (
        url.to_string(),
        OAuthCookieData {
            state,
            verifier,
            remember: Some(remember),
        },
    )
}

#[derive(Debug, Deserialize)]
struct TokenResponse {
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserInfo {
    sub: Option<String>,
    email: Option<String>,
    name: Option<String>,
    picture: Option<String>,
    email_verified: Option<bool>,
}

fn google_err(code: &str, status: axum::http::StatusCode, message: &str) -> AppError {
    AppError::coded(status, code.to_string(), message.to_string())
}

/// Doi authorization code lay access token roi doc userinfo.
/// Chi tin email khi Google tra email_verified=true.
pub async fn exchange_google_code(
    http: &reqwest::Client,
    cfg: &Config,
    code: &str,
    verifier: &str,
) -> Result<GoogleProfile, AppError> {
    if !google_configured(cfg) {
        return Err(google_err(
            "GOOGLE_NOT_CONFIGURED",
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "Đăng nhập Google chưa được cấu hình",
        ));
    }
    if code.is_empty() || verifier.is_empty() {
        return Err(google_err(
            "GOOGLE_BAD_CALLBACK",
            axum::http::StatusCode::BAD_REQUEST,
            "Thiếu mã xác thực Google",
        ));
    }
    let token_resp = http
        .post(GOOGLE_TOKEN_URL)
        .timeout(Duration::from_secs(10))
        .form(&[
            ("code", code),
            ("client_id", cfg.google_client_id.as_str()),
            ("client_secret", cfg.google_client_secret.as_str()),
            ("redirect_uri", google_redirect_uri(cfg).as_str()),
            ("grant_type", "authorization_code"),
            ("code_verifier", verifier),
        ])
        .send()
        .await
        .map_err(|_| {
            google_err(
                "GOOGLE_TOKEN_FAILED",
                axum::http::StatusCode::UNAUTHORIZED,
                "Không đổi được mã xác thực Google",
            )
        })?;
    let token_ok = token_resp.status().is_success();
    let token_json: TokenResponse = token_resp.json().await.map_err(|_| {
        google_err(
            "GOOGLE_TOKEN_FAILED",
            axum::http::StatusCode::UNAUTHORIZED,
            "Không đổi được mã xác thực Google",
        )
    })?;
    let access_token = match (token_ok, token_json.access_token) {
        (true, Some(t)) if !t.is_empty() => t,
        _ => {
            return Err(google_err(
                "GOOGLE_TOKEN_FAILED",
                axum::http::StatusCode::UNAUTHORIZED,
                "Không đổi được mã xác thực Google",
            ))
        }
    };

    let info_resp = http
        .get(GOOGLE_USERINFO_URL)
        .bearer_auth(&access_token)
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .map_err(|_| {
            google_err(
                "GOOGLE_PROFILE_FAILED",
                axum::http::StatusCode::UNAUTHORIZED,
                "Không đọc được thông tin tài khoản Google",
            )
        })?;
    let info_ok = info_resp.status().is_success();
    let info: UserInfo = info_resp.json().await.map_err(|_| {
        google_err(
            "GOOGLE_PROFILE_FAILED",
            axum::http::StatusCode::UNAUTHORIZED,
            "Không đọc được thông tin tài khoản Google",
        )
    })?;
    let sub = match (info_ok, info.sub.clone()) {
        (true, Some(s)) if !s.is_empty() => s,
        _ => {
            return Err(google_err(
                "GOOGLE_PROFILE_FAILED",
                axum::http::StatusCode::UNAUTHORIZED,
                "Không đọc được thông tin tài khoản Google",
            ))
        }
    };
    let email = info.email.clone().unwrap_or_default().trim().to_lowercase();
    if email.is_empty() || info.email_verified != Some(true) {
        return Err(google_err(
            "GOOGLE_EMAIL_UNVERIFIED",
            axum::http::StatusCode::UNAUTHORIZED,
            "Email Google chưa được xác minh, không thể đăng nhập",
        ));
    }
    let fallback_name = email.split('@').next().unwrap_or("nguoi-dung").to_string();
    let name: String = info
        .name
        .unwrap_or(fallback_name)
        .chars()
        .take(80)
        .collect();
    let picture: String = info.picture.unwrap_or_default().chars().take(500).collect();
    Ok(GoogleProfile {
        sub,
        email,
        name,
        picture,
    })
}

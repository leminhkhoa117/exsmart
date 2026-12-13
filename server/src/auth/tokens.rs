use axum_extra::extract::cookie::{Cookie, CookieJar, SameSite};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::{config::Config, error::AppError};

pub const ACCESS_COOKIE: &str = "pt_access";
pub const REFRESH_COOKIE: &str = "pt_refresh";
pub const OAUTH_COOKIE: &str = "pt_oauth";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccessClaims {
    pub sub: String,
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ver: Option<i64>,
    #[serde(default)]
    pub iat: Option<i64>,
    pub exp: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RefreshClaims {
    pub sub: String,
    #[serde(rename = "type")]
    pub typ: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sid: Option<String>,
    pub jti: String,
    #[serde(default)]
    pub iat: Option<i64>,
    pub exp: i64,
}

fn enc_key(secret: &[u8]) -> Result<EncodingKey, AppError> {
    EncodingKey::from_secret(secret).map_err(|_| AppError::internal())
}

fn now_unix() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Doi chuoi TTL dang "15m"/"1h"/"7d"/"500ms"/"30s" sang giay (port accessTokenMaxAgeMs cu).
pub fn parse_ttl_seconds(ttl: &str) -> i64 {
    let s = ttl.trim();
    let split = s.find(|c: char| !c.is_ascii_digit());
    let (num, unit) = match split {
        Some(i) => (&s[..i], &s[i..]),
        None => (s, "s"),
    };
    let value: i64 = num.parse().unwrap_or(0);
    let secs = match unit {
        "ms" => (value + 999) / 1000,
        "s" => value,
        "m" => value * 60,
        "h" => value * 3600,
        "d" => value * 86400,
        _ => return 900,
    };
    if secs <= 0 {
        900
    } else {
        secs
    }
}

fn validation_hs256() -> Validation {
    let mut v = Validation::new(Algorithm::HS256);
    v.leeway = 0;
    v
}

pub fn sign_access_token(
    cfg: &Config,
    user_id: &str,
    session_id: Option<&str>,
    auth_version: i64,
) -> Result<String, AppError> {
    let now = now_unix();
    let claims = AccessClaims {
        sub: user_id.to_string(),
        typ: "access".to_string(),
        sid: session_id.map(|s| s.to_string()),
        ver: session_id.map(|_| auth_version),
        iat: Some(now),
        exp: now + parse_ttl_seconds(&cfg.access_token_ttl),
    };
    encode(
        &Header::default(),
        &claims,
        &enc_key(cfg.jwt_access_secret.as_bytes())?,
    )
    .map_err(|e| {
        tracing::error!(error = %e, "Ky access token that bai");
        AppError::internal()
    })
}

pub fn sign_refresh_token(
    cfg: &Config,
    user_id: &str,
    session_id: Option<&str>,
) -> Result<String, AppError> {
    let now = now_unix();
    let claims = RefreshClaims {
        sub: user_id.to_string(),
        typ: "refresh".to_string(),
        sid: session_id.map(|s| s.to_string()),
        jti: uuid::Uuid::new_v4().to_string(),
        iat: Some(now),
        exp: now + (cfg.refresh_token_ttl_days as i64).saturating_mul(86400),
    };
    encode(
        &Header::default(),
        &claims,
        &enc_key(cfg.jwt_refresh_secret.as_bytes())?,
    )
    .map_err(|e| {
        tracing::error!(error = %e, "Ky refresh token that bai");
        AppError::internal()
    })
}

pub fn verify_access_token(cfg: &Config, token: &str) -> Result<AccessClaims, AppError> {
    let key = DecodingKey::from_secret(cfg.jwt_access_secret.as_bytes()).map_err(|_| {
        AppError::unauthorized_msg("Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại")
    })?;
    let data = decode::<AccessClaims>(token, &key, &validation_hs256()).map_err(|_| {
        AppError::unauthorized_msg("Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại")
    })?;
    if data.claims.typ != "access" {
        return Err(AppError::unauthorized_msg(
            "Phiên đăng nhập đã hết hạn, vui lòng đăng nhập lại",
        ));
    }
    Ok(data.claims)
}

pub fn verify_refresh_token(cfg: &Config, token: &str) -> Result<RefreshClaims, AppError> {
    let key = DecodingKey::from_secret(cfg.jwt_refresh_secret.as_bytes())
        .map_err(|_| AppError::unauthorized_msg("Refresh token không hợp lệ hoặc đã hết hạn"))?;
    let data = decode::<RefreshClaims>(token, &key, &validation_hs256())
        .map_err(|_| AppError::unauthorized_msg("Refresh token không hợp lệ hoặc đã hết hạn"))?;
    if data.claims.typ != "refresh" {
        return Err(AppError::unauthorized_msg(
            "Refresh token không hợp lệ hoặc đã hết hạn",
        ));
    }
    Ok(data.claims)
}

pub fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    digest.iter().map(|b| format!("{b:02x}")).collect()
}

fn make_cookie(
    name: &'static str,
    value: String,
    secure: bool,
    max_age_secs: Option<i64>,
) -> Cookie<'static> {
    let mut builder = Cookie::build((name, value))
        .http_only(true)
        .same_site(SameSite::Lax)
        .path("/")
        .secure(secure);
    if let Some(secs) = max_age_secs {
        builder = builder.max_age(cookie::time::Duration::seconds(secs));
    }
    builder.build()
}

/// Gan cookie auth vao jar. remember=false: cookie phien (khong max_age) nhu ban cu.
pub fn apply_auth_cookies(
    jar: CookieJar,
    cfg: &Config,
    access_token: &str,
    refresh_token: &str,
    remember: bool,
) -> CookieJar {
    let secure = cfg.secure_cookie();
    let access_max = if remember {
        Some(parse_ttl_seconds(&cfg.access_token_ttl))
    } else {
        None
    };
    let refresh_max = if remember {
        Some((cfg.refresh_token_ttl_days as i64).saturating_mul(86400))
    } else {
        None
    };
    jar.add(make_cookie(
        ACCESS_COOKIE,
        access_token.to_string(),
        secure,
        access_max,
    ))
    .add(make_cookie(
        REFRESH_COOKIE,
        refresh_token.to_string(),
        secure,
        refresh_max,
    ))
}

pub fn clear_auth_cookies(jar: CookieJar, cfg: &Config) -> CookieJar {
    let secure = cfg.secure_cookie();
    let mut jar = jar;
    for name in [ACCESS_COOKIE, REFRESH_COOKIE] {
        jar = jar.remove(make_cookie(name, "".to_string(), secure, None));
    }
    jar
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthCookieData {
    pub state: String,
    pub verifier: String,
    #[serde(default)]
    pub remember: Option<bool>,
}

pub fn apply_oauth_cookie(jar: CookieJar, cfg: &Config, data: &OAuthCookieData) -> CookieJar {
    let json = serde_json::to_string(data).unwrap_or_default();
    let value = URL_SAFE_NO_PAD.encode(json.as_bytes());
    jar.add(make_cookie(
        OAUTH_COOKIE,
        value,
        cfg.secure_cookie(),
        Some(600),
    ))
}

pub fn clear_oauth_cookie(jar: CookieJar, cfg: &Config) -> CookieJar {
    jar.remove(make_cookie(
        OAUTH_COOKIE,
        "".to_string(),
        cfg.secure_cookie(),
        None,
    ))
}

pub fn read_oauth_cookie(jar: &CookieJar) -> Option<OAuthCookieData> {
    let raw = jar.get(OAUTH_COOKIE)?;
    let bytes = URL_SAFE_NO_PAD.decode(raw.value()).ok()?;
    let parsed: OAuthCookieData = serde_json::from_slice(&bytes).ok()?;
    if parsed.state.is_empty() || parsed.verifier.is_empty() {
        return None;
    }
    Some(parsed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn test_cfg() -> Config {
        Config::from_map(&HashMap::new()).unwrap()
    }

    #[test]
    fn ttl_parsing() {
        assert_eq!(parse_ttl_seconds("15m"), 900);
        assert_eq!(parse_ttl_seconds("1h"), 3600);
        assert_eq!(parse_ttl_seconds("7d"), 604800);
        assert_eq!(parse_ttl_seconds("30s"), 30);
        assert_eq!(parse_ttl_seconds("bad"), 900);
    }

    #[test]
    fn jwt_roundtrip_and_type_check() {
        let cfg = test_cfg();
        let access = sign_access_token(&cfg, "user123", Some("sess1"), 2).unwrap();
        let claims = verify_access_token(&cfg, &access).unwrap();
        assert_eq!(claims.sub, "user123");
        assert_eq!(claims.sid.as_deref(), Some("sess1"));
        assert_eq!(claims.ver, Some(2));
        // Refresh token khong dung duoc lam access token.
        let refresh = sign_refresh_token(&cfg, "user123", Some("sess1")).unwrap();
        assert!(verify_access_token(&cfg, &refresh).is_err());
        assert!(verify_refresh_token(&cfg, &access).is_err());
    }

    #[test]
    fn hash_token_is_sha256_hex() {
        let h = hash_token("abc");
        assert_eq!(h.len(), 64);
        assert!(h.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(hash_token("abc"), hash_token("abd"));
    }
}

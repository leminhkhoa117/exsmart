use axum::{
    extract::{Request, State},
    http::Method,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{app::AppState, config::Config, error::AppError};

fn host_of(origin: &str) -> String {
    let after_scheme = origin.split("://").nth(1).unwrap_or(origin);
    let host_port = after_scheme.split('/').next().unwrap_or("");
    if let Some(rest) = host_port.strip_prefix('[') {
        return rest.split(']').next().unwrap_or("").to_string();
    }
    host_port.split(':').next().unwrap_or("").to_string()
}

/// Origin localhost/LAN rieng chi duoc nới ngoai production (port tu middleware/csrf.js cu).
pub fn is_dev_local_origin(origin: &str, is_production: bool) -> bool {
    if is_production {
        return false;
    }
    let hostname = host_of(origin);
    if hostname == "localhost" || hostname == "127.0.0.1" || hostname == "::1" {
        return true;
    }
    let parts: Vec<&str> = hostname.split('.').collect();
    if parts.len() != 4 {
        return false;
    }
    let nums: Option<Vec<u32>> = parts.iter().map(|p| p.parse::<u32>().ok()).collect();
    let Some([a, b, _, _]) = nums.as_deref() else {
        return false;
    };
    (*a == 192 && *b == 168)
        || *a == 10
        || (*a == 172 && (16..=31).contains(b))
        || (*a == 100 && (64..=127).contains(b))
}

/// Quyet dinh CSRF thuan (de unit test): port nguyen luat cua csrfGuard cu.
pub fn csrf_allows(
    method: &Method,
    origin: Option<&str>,
    sec_fetch_site: Option<&str>,
    x_requested_with: Option<&str>,
    cfg: &Config,
) -> bool {
    if method == Method::GET || method == Method::HEAD || method == Method::OPTIONS {
        return true;
    }
    if let Some(origin) = origin {
        let normalized = origin.trim_end_matches('/');
        return cfg.client_origins.iter().any(|o| o == normalized)
            || is_dev_local_origin(normalized, cfg.is_production());
    }
    if sec_fetch_site == Some("cross-site") {
        return false;
    }
    if x_requested_with == Some("XMLHttpRequest") {
        return true;
    }
    cfg.node_env == "test"
}

pub async fn csrf_guard(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let cfg = state.config.clone();
    let origin = req
        .headers()
        .get("origin")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let sec_fetch = req
        .headers()
        .get("sec-fetch-site")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    let xrw = req
        .headers()
        .get("x-requested-with")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.to_string());
    if csrf_allows(
        req.method(),
        origin.as_deref(),
        sec_fetch.as_deref(),
        xrw.as_deref(),
        &cfg,
    ) {
        next.run(req).await
    } else {
        AppError::csrf_blocked().into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn dev_cfg() -> Config {
        Config::from_map(&HashMap::new()).unwrap()
    }

    #[test]
    fn safe_methods_pass() {
        assert!(csrf_allows(
            &Method::GET,
            Some("https://evil.example"),
            None,
            None,
            &dev_cfg()
        ));
    }

    #[test]
    fn allowed_and_dev_origins_pass() {
        let cfg = dev_cfg();
        assert!(csrf_allows(
            &Method::POST,
            Some("http://localhost:5173"),
            None,
            None,
            &cfg
        ));
        assert!(csrf_allows(
            &Method::POST,
            Some("http://192.168.1.20:5173"),
            None,
            None,
            &cfg
        ));
        assert!(csrf_allows(
            &Method::POST,
            Some("http://100.80.1.2:5173"),
            None,
            None,
            &cfg
        ));
    }

    #[test]
    fn foreign_origin_blocked_even_with_xrw() {
        let cfg = dev_cfg();
        assert!(!csrf_allows(
            &Method::POST,
            Some("https://evil.example.com"),
            None,
            Some("XMLHttpRequest"),
            &cfg
        ));
    }

    #[test]
    fn production_blocks_dev_origin_not_in_allowlist() {
        let mut env = HashMap::new();
        env.insert("NODE_ENV".to_string(), "production".to_string());
        env.insert(
            "JWT_ACCESS_SECRET".to_string(),
            "a-very-long-real-secret-value-1".to_string(),
        );
        env.insert(
            "JWT_REFRESH_SECRET".to_string(),
            "a-very-long-real-secret-value-2".to_string(),
        );
        let cfg = Config::from_map(&env).unwrap();
        assert!(!csrf_allows(
            &Method::POST,
            Some("http://192.168.1.20:5173"),
            None,
            None,
            &cfg
        ));
        assert!(csrf_allows(
            &Method::POST,
            Some("http://localhost:5173"),
            None,
            None,
            &cfg
        ));
    }

    #[test]
    fn no_origin_requires_xrw_outside_test() {
        let cfg = dev_cfg();
        assert!(csrf_allows(
            &Method::POST,
            None,
            None,
            Some("XMLHttpRequest"),
            &cfg
        ));
        assert!(!csrf_allows(&Method::POST, None, None, None, &cfg));
        assert!(!csrf_allows(
            &Method::POST,
            None,
            Some("cross-site"),
            Some("XMLHttpRequest"),
            &cfg
        ));
    }
}

use std::{
    collections::HashMap,
    net::SocketAddr,
    sync::Mutex,
    time::{Duration, Instant},
};

use axum::{
    extract::{Request, State},
    http::HeaderMap,
    middleware::Next,
    response::{IntoResponse, Response},
};

use crate::{app::AppState, config::Config, error::AppError};

#[derive(Debug)]
struct Entry {
    count: u32,
    window_start: Instant,
    window: Duration,
}

/// Rate limiter fixed-window trong bo nho (thay express-rate-limit cu).
/// Han che da biet: chi co tac dung trong mot tien trinh (giong tower-governor in-memory).
#[derive(Debug, Default)]
pub struct RateLimiter {
    map: Mutex<HashMap<String, Entry>>,
}

impl RateLimiter {
    pub fn new() -> Self {
        Self::default()
    }

    fn entry<'a>(
        map: &'a mut HashMap<String, Entry>,
        key: &str,
        now: Instant,
        window: Duration,
    ) -> &'a mut Entry {
        let entry = map.entry(key.to_string()).or_insert(Entry {
            count: 0,
            window_start: now,
            window,
        });
        entry.window = window;
        if now.duration_since(entry.window_start) >= window {
            entry.count = 0;
            entry.window_start = now;
        }
        entry
    }

    /// Kiem tra va ghi nhan mot luot truy cap. Tra ve true neu duoc phep.
    pub fn check_and_record_at(
        &self,
        key: &str,
        limit: u32,
        window: Duration,
        now: Instant,
    ) -> bool {
        let mut map = self.map.lock().expect("rate limiter lock");
        if map.len() > 10_000 {
            map.retain(|_, e| now.duration_since(e.window_start) < e.window);
        }
        let entry = Self::entry(&mut map, key, now, window);
        if entry.count >= limit {
            return false;
        }
        entry.count += 1;
        true
    }

    pub fn check_and_record(&self, key: &str, limit: u32, window: Duration) -> bool {
        self.check_and_record_at(key, limit, window, Instant::now())
    }

    /// Giam mot luot dem sau khi request thanh cong (login limiter: chi dem lan that bai,
    /// nhung phai ghi nhan truoc de chong burst song song).
    pub fn record_success(&self, key: &str, window: Duration) {
        self.record_success_at(key, window, Instant::now());
    }

    pub fn record_success_at(&self, key: &str, window: Duration, now: Instant) {
        let mut map = self.map.lock().expect("rate limiter lock");
        let entry = Self::entry(&mut map, key, now, window);
        entry.count = entry.count.saturating_sub(1);
    }

    /// Kiem tra ma khong ghi nhan (dung cho login limiter: chi dem lan that bai).
    pub fn check_only_at(&self, key: &str, limit: u32, window: Duration, now: Instant) -> bool {
        let mut map = self.map.lock().expect("rate limiter lock");
        let entry = Self::entry(&mut map, key, now, window);
        entry.count < limit
    }

    pub fn record_failure(&self, key: &str, window: Duration) {
        self.record_failure_at(key, window, Instant::now());
    }

    pub fn record_failure_at(&self, key: &str, window: Duration, now: Instant) {
        let mut map = self.map.lock().expect("rate limiter lock");
        let entry = Self::entry(&mut map, key, now, window);
        entry.count = entry.count.saturating_add(1);
    }
}

/// IP cua request theo ngu nghia trust-proxy cua Express/proxy-addr:
/// TRUST_PROXY=n nút tin từ phía gần socket nhất; IP client la phan tu chua duoc tin
/// dau tien tinh tu phai sang cua X-Forwarded-For (phan tu trai nhat do client tu dat, khong tin duoc).
pub fn request_ip(headers: &HeaderMap, connect: Option<SocketAddr>, cfg: &Config) -> String {
    if cfg.trust_proxy >= 1 {
        if let Some(v) = headers.get("x-forwarded-for").and_then(|h| h.to_str().ok()) {
            let parts: Vec<&str> = v
                .split(',')
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .collect();
            if !parts.is_empty() {
                let idx = parts.len().saturating_sub(cfg.trust_proxy as usize);
                return parts[idx].to_string();
            }
        }
    }
    connect.map(|a| a.ip().to_string()).unwrap_or_default()
}

fn connect_ip(req: &Request) -> Option<SocketAddr> {
    req.extensions()
        .get::<axum::extract::ConnectInfo<SocketAddr>>()
        .map(|c| c.0)
}

async fn limit_guard(
    state: AppState,
    req: Request,
    next: Next,
    prefix: &str,
    limit: u32,
    window_secs: u64,
    message: &str,
) -> Response {
    if state.config.node_env == "test" {
        return next.run(req).await;
    }
    let ip = request_ip(req.headers(), connect_ip(&req), &state.config);
    let key = format!("{prefix}:{ip}");
    if state
        .rate_limiter
        .check_and_record(&key, limit, Duration::from_secs(window_secs))
    {
        next.run(req).await
    } else {
        AppError::rate_limited(message.to_string()).into_response()
    }
}

pub async fn general_limiter_mw(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    limit_guard(
        state,
        req,
        next,
        "general",
        600,
        15 * 60,
        "Quá nhiều yêu cầu, vui lòng thử lại sau ít phút.",
    )
    .await
}

pub async fn auth_limiter_mw(State(state): State<AppState>, req: Request, next: Next) -> Response {
    limit_guard(
        state,
        req,
        next,
        "auth",
        30,
        15 * 60,
        "Quá nhiều lần thử đăng nhập, vui lòng thử lại sau 15 phút.",
    )
    .await
}

pub async fn forgot_password_limiter_mw(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    limit_guard(
        state,
        req,
        next,
        "forgot",
        5,
        15 * 60,
        "Bạn yêu cầu đặt lại mật khẩu quá nhiều lần. Vui lòng thử lại sau 15 phút.",
    )
    .await
}

/// Dia chi ket noi cua client (neu co ConnectInfo), khong bao gio reject.
#[derive(Debug, Clone, Copy)]
pub struct ClientAddr(pub Option<SocketAddr>);

impl<S> axum::extract::FromRequestParts<S> for ClientAddr
where
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut axum::http::request::Parts,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        Ok(ClientAddr(
            parts
                .extensions
                .get::<axum::extract::ConnectInfo<SocketAddr>>()
                .map(|c| c.0),
        ))
    }
}

pub async fn barcode_limiter_mw(
    State(state): State<AppState>,
    req: Request,
    next: Next,
) -> Response {
    limit_guard(
        state,
        req,
        next,
        "barcode",
        30,
        60,
        "Bạn tra mã vạch quá nhanh, vui lòng chờ một chút.",
    )
    .await
}

pub async fn ai_limiter_mw(State(state): State<AppState>, req: Request, next: Next) -> Response {
    limit_guard(
        state,
        req,
        next,
        "ai",
        10,
        60,
        "Bạn gọi AI quá nhanh, vui lòng chờ một chút.",
    )
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fixed_window_counts_and_resets() {
        let limiter = RateLimiter::new();
        let t0 = Instant::now();
        let window = Duration::from_secs(60);
        assert!(limiter.check_and_record_at("k", 2, window, t0));
        assert!(limiter.check_and_record_at("k", 2, window, t0 + Duration::from_secs(10)));
        assert!(!limiter.check_and_record_at("k", 2, window, t0 + Duration::from_secs(20)));
        assert!(limiter.check_and_record_at("k", 2, window, t0 + Duration::from_secs(61)));
    }

    #[test]
    fn check_only_does_not_consume_and_failures_count() {
        let limiter = RateLimiter::new();
        let t0 = Instant::now();
        let window = Duration::from_secs(60);
        assert!(limiter.check_only_at("login", 2, window, t0));
        limiter.record_failure_at("login", window, t0);
        limiter.record_failure_at("login", window, t0);
        assert!(!limiter.check_only_at("login", 2, window, t0));
        assert!(limiter.check_only_at("login", 2, window, t0 + Duration::from_secs(61)));
    }

    #[test]
    fn record_success_frees_slot() {
        let limiter = RateLimiter::new();
        let t0 = Instant::now();
        let window = Duration::from_secs(60);
        limiter.record_failure_at("k", window, t0);
        limiter.record_failure_at("k", window, t0);
        limiter.record_success_at("k", window, t0);
        assert!(limiter.check_only_at("k", 2, window, t0));
    }

    #[test]
    fn xff_uses_rightmost_untrusted_hop() {
        use axum::http::HeaderMap;
        use std::collections::HashMap;
        let mut cfg_map = HashMap::new();
        cfg_map.insert("TRUST_PROXY".to_string(), "1".to_string());
        let cfg1 = crate::config::Config::from_map(&cfg_map).unwrap();
        cfg_map.insert("TRUST_PROXY".to_string(), "2".to_string());
        let cfg2 = crate::config::Config::from_map(&cfg_map).unwrap();
        let mut cfg0_map = HashMap::new();
        cfg0_map.insert("TRUST_PROXY".to_string(), "0".to_string());
        let cfg0 = crate::config::Config::from_map(&cfg0_map).unwrap();

        let mut headers = HeaderMap::new();
        headers.insert("x-forwarded-for", "9.9.9.9, 203.0.113.7".parse().unwrap());
        let peer: SocketAddr = "10.0.0.9:4000".parse().unwrap();
        // trust=1: proxy gan nhat (Render edge) da append 203.0.113.7 -> do la client that.
        assert_eq!(request_ip(&headers, Some(peer), &cfg1), "203.0.113.7");
        // trust=2: hai proxy ben phai deu duoc tin, client la phan tu con lai ben trai hon.
        assert_eq!(request_ip(&headers, Some(peer), &cfg2), "9.9.9.9");
        // trust=0: bo qua XFF hoan toan.
        assert_eq!(request_ip(&headers, Some(peer), &cfg0), "10.0.0.9");
    }
}

use std::{path::Path, sync::Arc, time::Instant};

use axum::{
    body::Body,
    extract::{Request, State},
    http::{HeaderName, HeaderValue, Method, StatusCode},
    middleware,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use chrono::{SecondsFormat, Utc};
use mongodb::Database;
use serde_json::json;
use tower::ServiceExt;
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
    services::ServeFile,
    set_header::SetResponseHeaderLayer,
    trace::TraceLayer,
};

use crate::{
    config::Config, contract::HealthResponse, db, error::AppError, middleware::csrf_guard,
};

#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub db: Option<Database>,
    pub started_at: Instant,
    pub http_client: reqwest::Client,
    pub rate_limiter: Arc<crate::auth::rate::RateLimiter>,
}

impl AppState {
    pub fn new(config: Arc<Config>, db: Option<Database>) -> Self {
        AppState {
            config,
            db,
            started_at: Instant::now(),
            http_client: reqwest::Client::new(),
            rate_limiter: Arc::new(crate::auth::rate::RateLimiter::new()),
        }
    }
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(SecondsFormat::Millis, true)
}

async fn health_payload(state: &AppState, check_db: bool) -> (StatusCode, HealthResponse) {
    let db_up = match (&state.db, check_db) {
        (Some(database), true) => db::ping_ok(database).await,
        _ => false,
    };
    let ok = db_up;
    let status = if ok {
        StatusCode::OK
    } else {
        StatusCode::SERVICE_UNAVAILABLE
    };
    (
        status,
        HealthResponse {
            ok,
            service: "pt-brain-api".to_string(),
            db: if db_up {
                "up".to_string()
            } else {
                "down".to_string()
            },
            uptime_sec: state.started_at.elapsed().as_secs(),
            time: now_iso(),
        },
    )
}

async fn health(State(state): State<AppState>) -> impl IntoResponse {
    let (status, payload) = health_payload(&state, true).await;
    (status, Json(json!({ "data": payload })))
}

async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    let (status, payload) = health_payload(&state, true).await;
    (status, Json(json!({ "data": payload })))
}

async fn live() -> impl IntoResponse {
    Json(json!({ "data": {
        "ok": true,
        "service": "pt-brain-api",
        "time": now_iso()
    }}))
}

fn not_found_response(req: &Request) -> Response {
    AppError::not_found(format!("Không tìm thấy {} {}", req.method(), req.uri())).into_response()
}

/// Fallback khi khong khop route API nao:
/// - Duong /api/* hoac SERVE_CLIENT=false: giu 404 JSON nhu cu.
/// - SERVE_CLIENT=true: phuc vu file tinh trong CLIENT_DIST_DIR (production 1 container),
///   duong khong co file khop thi tra index.html de SPA router xu ly (vd /dashboard).
async fn fallback(State(state): State<AppState>, req: Request) -> Response {
    let path = req.uri().path().to_string();
    if !state.config.serve_client
        || path == "/api"
        || path.starts_with("/api/")
        || (*req.method() != Method::GET && *req.method() != Method::HEAD)
    {
        return not_found_response(&req);
    }
    let dist = Path::new(&state.config.client_dist_dir);
    let index = dist.join("index.html");
    if !index.is_file() {
        return not_found_response(&req);
    }
    let not_found = not_found_response(&req);
    let rel = path.trim_start_matches('/');
    let traversal = rel.split('/').any(|seg| seg == "..");
    let candidate = dist.join(rel);
    let (file, is_index) = if !rel.is_empty() && !traversal && candidate.is_file() {
        (candidate, false)
    } else {
        (index, true)
    };
    match ServeFile::new(file).oneshot(req).await {
        Ok(resp) => {
            let mut resp = resp.map(Body::new);
            let cache = if is_index {
                "no-cache"
            } else if rel.starts_with("assets/") {
                "public, max-age=31536000, immutable"
            } else {
                "public, max-age=3600"
            };
            if let Ok(value) = HeaderValue::from_str(cache) {
                resp.headers_mut()
                    .insert(axum::http::header::CACHE_CONTROL, value);
            }
            resp
        }
        Err(_) => not_found,
    }
}

fn catch_panic(err: Box<dyn std::any::Any + Send>) -> Response {
    // Bốc payload thật (thường là String/&str) để log chỉ ra chỗ panic,
    // thay vì chỉ hiện "Any { .. }" vô nghĩa như trước.
    let detail = if let Some(s) = err.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = err.downcast_ref::<String>() {
        s.clone()
    } else {
        format!("{err:?}")
    };
    tracing::error!(error = %detail, "Panic trong handler");
    AppError::internal().into_response()
}

fn redact_uri_query(uri: &str) -> String {
    let Some((path, query)) = uri.split_once('?') else {
        return uri.to_string();
    };
    let parts: Vec<String> = query
        .split('&')
        .map(|kv| {
            let key = kv.split('=').next().unwrap_or("");
            let lk = key.to_lowercase();
            if lk == "token" || lk == "code" || lk == "state" {
                format!("{key}=[redacted]")
            } else {
                kv.to_string()
            }
        })
        .collect();
    format!("{path}?{}", parts.join("&"))
}

pub fn build_app(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(
            state
                .config
                .client_origins
                .iter()
                .filter_map(|o| o.parse::<HeaderValue>().ok()),
        ))
        .allow_credentials(true)
        .allow_methods([
            Method::GET,
            Method::HEAD,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([
            axum::http::header::CONTENT_TYPE,
            axum::http::header::AUTHORIZATION,
            axum::http::HeaderName::from_static("x-requested-with"),
        ]);

    let api = Router::new()
        .route("/health", get(health))
        .route("/health/live", get(live))
        .route("/ready", get(ready))
        .nest("/auth", crate::auth::router(state.clone()))
        .nest("/me", crate::me::router(state.clone()))
        .nest("/metrics", crate::body::router())
        .nest("/calc", crate::calc::router())
        .merge(crate::training::router(state.clone()))
        .merge(crate::learning::router(state.clone()))
        .merge(crate::nutrition::router(state.clone()))
        .merge(crate::muscles::router(state.clone()))
        .merge(crate::assessments::router(state.clone()))
        .merge(crate::research::router(state.clone()))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            crate::auth::rate::general_limiter_mw,
        ))
        .layer(middleware::from_fn_with_state(state.clone(), csrf_guard));

    Router::new()
        .nest("/api", api)
        .fallback(fallback)
        .layer(CatchPanicLayer::custom(catch_panic))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http().make_span_with(
            |request: &axum::http::Request<axum::body::Body>| {
                tracing::debug_span!(
                    "request",
                    method = %request.method(),
                    uri = %redact_uri_query(&request.uri().to_string()),
                    version = ?request.version()
                )
            },
        ))
        .layer(cors)
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("x-frame-options"),
            HeaderValue::from_static("DENY"),
        ))
        .with_state(state)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn static_state(dist: &Path) -> AppState {
        let mut cfg = Config::from_map(&HashMap::new()).unwrap();
        cfg.serve_client = true;
        cfg.client_dist_dir = dist.to_string_lossy().into_owned();
        AppState::new(Arc::new(cfg), None)
    }

    async fn get(app: Router, uri: &str) -> (StatusCode, HeaderValue, String) {
        let resp = app
            .oneshot(
                axum::http::Request::builder()
                    .uri(uri)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status();
        let cache = resp
            .headers()
            .get(axum::http::header::CACHE_CONTROL)
            .cloned()
            .unwrap_or_else(|| HeaderValue::from_static(""));
        let bytes = axum::body::to_bytes(resp.into_body(), usize::MAX)
            .await
            .unwrap();
        (status, cache, String::from_utf8_lossy(&bytes).into_owned())
    }

    #[tokio::test]
    async fn serve_client_spa_fallback_va_api_404() {
        let dir = std::env::temp_dir().join(format!("ptbrain-static-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(dir.join("assets")).unwrap();
        std::fs::write(dir.join("index.html"), "<title>PT Brain</title>").unwrap();
        std::fs::write(dir.join("assets").join("app.js"), "console.log(1)").unwrap();

        let app = build_app(static_state(&dir));
        let (status, cache, body) = get(app.clone(), "/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("PT Brain"));
        assert_eq!(cache, "no-cache");

        // Duong SPA khong co file thuc: tra index.html de client router xu ly.
        let (status, _, body) = get(app.clone(), "/dashboard").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("PT Brain"));

        // Asset da hash cua Vite: cache immutable dai han.
        let (status, cache, body) = get(app.clone(), "/assets/app.js").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("console.log"));
        assert!(cache.to_str().unwrap().contains("immutable"));

        // Duong /api khong ton tai van la 404 JSON, khong phai index.html.
        let (status, _, body) = get(app.clone(), "/api/khong-co-that").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("\"error\""));

        // Traversal: khong duoc thoat khoi thu muc dist.
        let (status, _, body) = get(app.clone(), "/../app.rs").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("PT Brain"));

        std::fs::remove_dir_all(&dir).ok();
    }

    #[tokio::test]
    async fn serve_client_tat_thi_giu_404_json() {
        let mut cfg = Config::from_map(&HashMap::new()).unwrap();
        cfg.serve_client = false;
        let app = build_app(AppState::new(Arc::new(cfg), None));
        let (status, _, body) = get(app, "/dashboard").await;
        assert_eq!(status, StatusCode::NOT_FOUND);
        assert!(body.contains("\"error\""));
    }
}

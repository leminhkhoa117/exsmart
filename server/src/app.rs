use std::{sync::Arc, time::Instant};

use axum::{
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
use tower_http::{
    catch_panic::CatchPanicLayer,
    compression::CompressionLayer,
    cors::{AllowOrigin, CorsLayer},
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

async fn not_found_fallback(req: Request) -> Response {
    AppError::not_found(format!("Không tìm thấy {} {}", req.method(), req.uri())).into_response()
}

fn catch_panic(err: Box<dyn std::any::Any + Send>) -> Response {
    tracing::error!(error = ?err, "Panic trong handler");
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
        .fallback(not_found_fallback)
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

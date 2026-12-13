use std::{sync::Arc, time::Instant};

use axum::{
    extract::{Request, State},
    http::{HeaderValue, Method, StatusCode},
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
        .layer(middleware::from_fn_with_state(state.clone(), csrf_guard));

    Router::new()
        .nest("/api", api)
        .fallback(not_found_fallback)
        .layer(CatchPanicLayer::custom(catch_panic))
        .layer(CompressionLayer::new())
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

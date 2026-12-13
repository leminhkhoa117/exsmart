use std::{collections::HashMap, sync::Arc, time::Instant};

use axum::{
    body::to_bytes,
    http::{Request, StatusCode},
};
use pt_brain_server::{
    app::{build_app, AppState},
    config::Config,
};
use tower::ServiceExt;

fn test_state() -> AppState {
    let cfg = Config::from_map(&HashMap::new()).expect("config mặc định hợp lệ");
    AppState {
        config: Arc::new(cfg),
        db: None,
        started_at: Instant::now(),
    }
}

async fn body_string(res: axum::response::Response) -> String {
    let bytes = to_bytes(res.into_body(), usize::MAX).await.unwrap();
    String::from_utf8_lossy(&bytes).to_string()
}

#[tokio::test]
async fn live_health_ok_without_db() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/health/live")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let text = body_string(res).await;
    assert!(text.contains("\"ok\":true"), "body={text}");
}

#[tokio::test]
async fn health_without_db_is_503_with_envelope() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/health")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let text = body_string(res).await;
    assert!(text.contains("\"db\":\"down\""), "body={text}");
    assert!(text.contains("\"uptimeSec\""), "body={text}");
}

#[tokio::test]
async fn ready_mirrors_health_without_db() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/ready")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn unknown_route_404_envelope() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/nope")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let text = body_string(res).await;
    assert!(text.contains("\"code\":\"NOT_FOUND\""), "body={text}");
}

#[tokio::test]
async fn csrf_blocks_post_without_origin_or_xrw() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .method("POST")
                .uri("/api/health")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    let text = body_string(res).await;
    assert!(text.contains("CSRF_BLOCKED"), "body={text}");
}

#[tokio::test]
async fn cors_allows_configured_origin_with_credentials() {
    let app = build_app(test_state());
    let res = app
        .oneshot(
            Request::builder()
                .uri("/api/health/live")
                .header("origin", "http://localhost:5173")
                .body(axum::body::Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let acao = res
        .headers()
        .get("access-control-allow-origin")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_eq!(acao, "http://localhost:5173");
}

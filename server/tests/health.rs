mod common;

use std::{collections::HashMap, sync::Arc};

use axum::{
    body::to_bytes,
    http::{Request, StatusCode},
};
use mongodb::{
    bson::{doc, Document},
    IndexModel,
};
use pt_brain_server::{
    app::{build_app, AppState},
    config::Config,
};
use tower::ServiceExt;

fn test_state() -> AppState {
    let cfg = Config::from_map(&HashMap::new()).expect("config mặc định hợp lệ");
    AppState::new(Arc::new(cfg), None)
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

/// DB cu (Mongoose) co index expiresAt_1 nhung khong phai TTL: ensure_indexes phai
/// drop index do roi tao lai TTL thay vi fail-fast (IndexOptionsConflict).
/// Day la loi chi lo khi smoke tren DB that, DB test trong khong co index san.
#[tokio::test]
async fn ttl_index_khong_ttl_tu_db_cu_duoc_tao_lai() {
    let (_state, _app, database) = common::setup(&[]).await;
    let coll = database.collection::<Document>("oaverifications");
    let _ = coll.drop_index("expiresAt_1").await;
    coll.create_index(
        IndexModel::builder()
            .keys(doc! { "expiresAt": 1 })
            .options(
                mongodb::options::IndexOptions::builder()
                    .name("expiresAt_1".to_string())
                    .build(),
            )
            .build(),
    )
    .await
    .unwrap();

    pt_brain_server::db::ensure_indexes(&database)
        .await
        .expect("ensure_indexes phai sua duoc drift TTL");

    let reply = database
        .run_command(doc! { "listIndexes": "oaverifications" })
        .await
        .unwrap();
    let first_batch = reply
        .get_document("cursor")
        .unwrap()
        .get_array("firstBatch")
        .unwrap();
    let has_ttl = first_batch.iter().any(|v| {
        matches!(
            v.as_document().and_then(|d| d.get("expireAfterSeconds")),
            Some(mongodb::bson::Bson::Int32(_)) | Some(mongodb::bson::Bson::Int64(_))
        )
    });
    assert!(has_ttl, "index expiresAt_1 phai tro thanh TTL sau ensure");
}

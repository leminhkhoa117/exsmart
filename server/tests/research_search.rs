mod common;

use axum::http::StatusCode;
use serde_json::json;

use pt_brain_server::app::AppState;

use common::{
    call, register, research_env, setup, start_fake_ai, start_fake_research, unique_email, FakeAi,
};

async fn setup_with_fakes(
    extra: &[(&str, &str)],
) -> (AppState, axum::Router, mongodb::Database, FakeAi) {
    let fake_ai = start_fake_ai().await;
    let base = start_fake_research().await;
    let mut owned: Vec<(String, String)> = vec![("AI_BASE_URL".to_string(), fake_ai.uri.clone())];
    for (k, v) in research_env(&base) {
        owned.push((k.to_string(), v));
    }
    for (k, v) in extra {
        owned.push((k.to_string(), v.to_string()));
    }
    let refs: Vec<(&str, &str)> = owned
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    let (state, app, database) = setup(&refs).await;
    (state, app, database, fake_ai)
}

#[tokio::test]
async fn finder_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("finder")).await;
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/research/search",
        Some(&cookie),
        Some(json!({
            "question": "Tăng tải dần có hiệu quả không?",
            "queries": ["progressive overload strength"],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let results = body["data"]["results"]
        .as_array()
        .unwrap_or_else(|| panic!("results khong phai array: {body}"));
    assert!(!results.is_empty(), "results rong: {body}");
    assert_eq!(results[0]["access"]["isOa"], true, "body={body}");
    assert_eq!(body["data"]["policy"], "oa_fulltext", "body={body}");
    let not_oa = body["data"]["dropped"]["notOa"].as_u64().unwrap_or(0);
    assert!(not_oa >= 1, "dropped.notOa={not_oa} body={body}");
    let checked = body["data"]["probe"]["checked"].as_u64().unwrap_or(0);
    assert!(checked >= 1, "probe.checked={checked} body={body}");
}

#[tokio::test]
async fn synthesize_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("synthesize")).await;
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(json!({ "doi": "10.1000/test.1" })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "body={body}");
    let id = body["data"]["summary"]["_id"]
        .as_str()
        .expect("summary id")
        .to_string();
    common::wait_ready(&app, &cookie, &id).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/research/synthesize",
        Some(&cookie),
        Some(json!({
            "question": "Tăng tải dần hiệu quả không?",
            "summaryIds": [id],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let answer = body["data"]["answer"].as_str().unwrap_or("");
    assert!(answer.contains("[1]"), "answer khong chua [1]: {body}");
    assert_eq!(body["data"]["verification"]["passed"], true, "body={body}");
}

#[tokio::test]
async fn graph_and_fulltext() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("graph")).await;

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/research/fulltext?doi=10.1000/test.1",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["isOa"], true, "body={body}");
    let candidates = body["data"]["candidates"]
        .as_array()
        .unwrap_or_else(|| panic!("candidates khong phai array: {body}"));
    assert!(
        candidates.iter().any(|c| c["kind"] == "landing"),
        "candidates khong co kind=landing: {body}"
    );

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/research/graph?doi=10.1000/test.1&kind=references",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let items = body["data"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("items khong phai array: {body}"));
    assert!(!items.is_empty(), "items rong: {body}");
    assert_eq!(items[0]["title"], "Bài tham chiếu", "body={body}");
}

#[tokio::test]
async fn papers_and_ssrf() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("papers")).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/papers",
        Some(&cookie),
        Some(json!({ "title": "Bài của tôi", "doi": "10.1000/mine.1" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["existed"], false, "body={body}");
    let id = body["data"]["paper"]["_id"]
        .as_str()
        .expect("paper id")
        .to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/papers",
        Some(&cookie),
        Some(json!({ "title": "Bài của tôi", "doi": "10.1000/mine.1" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["existed"], true, "body={body}");
    assert_eq!(body["data"]["paper"]["_id"], id, "body={body}");

    let (status, _, body) = call(&app, "GET", "/api/papers?q=Bài", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let papers = body["data"]["papers"]
        .as_array()
        .unwrap_or_else(|| panic!("papers khong phai array: {body}"));
    assert_eq!(papers.len(), 1, "body={body}");

    let (status, _, body) = call(
        &app,
        "DELETE",
        &format!("/api/papers/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
}

#[tokio::test]
async fn ssrf_blocked_when_private_urls_disallowed() {
    let (_state, app, _db, _fake) =
        setup_with_fakes(&[("RESEARCH_ALLOW_PRIVATE_URLS", "false")]).await;
    let cookie = register(&app, &unique_email("ssrf")).await;
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(json!({ "url": "http://127.0.0.1:9/paper.html" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    let message = body["error"]["message"].as_str().unwrap_or("");
    assert!(
        message.contains("nội bộ"),
        "error.message={message} body={body}"
    );
}

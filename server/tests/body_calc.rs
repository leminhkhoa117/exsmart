use std::{
    collections::HashMap,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use axum::{
    body::Body,
    http::{HeaderMap, Request, StatusCode},
    Router,
};
use mongodb::Database;
use pt_brain_server::{
    app::{build_app, AppState},
    config::Config,
    db,
};
use serde_json::{json, Value};
use tower::ServiceExt;

fn unique_email(prefix: &str) -> String {
    let ms = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("{prefix}-{ms}@example.com")
}

async fn setup() -> (Router, Database) {
    let uri = std::env::var("TEST_MONGO_URI")
        .unwrap_or_else(|_| "mongodb://127.0.0.1:27018/pt-brain-test?replicaSet=rs0".to_string());
    let database = db::connect(&uri)
        .await
        .unwrap_or_else(|e| panic!("khong ket noi duoc Mongo test ({uri}): {e}"));
    db::ensure_indexes(&database).await.expect("ensure indexes");
    let _ = db::apply_validators(&database).await;
    let mut env = HashMap::new();
    env.insert("NODE_ENV".to_string(), "test".to_string());
    env.insert(
        "JWT_ACCESS_SECRET".to_string(),
        "test-access-secret-0123456789".to_string(),
    );
    env.insert(
        "JWT_REFRESH_SECRET".to_string(),
        "test-refresh-secret-0123456789".to_string(),
    );
    let cfg = Config::from_map(&env).expect("config test hop le");
    let app = build_app(AppState::new(Arc::new(cfg), Some(database.clone())));
    (app, database)
}

fn cookies_from(headers: &HeaderMap) -> String {
    headers
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.split(';').next().unwrap_or("").trim().to_string())
        .filter(|s| !s.is_empty() && !s.ends_with('='))
        .collect::<Vec<_>>()
        .join("; ")
}

async fn call(
    app: &Router,
    method: &str,
    path: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("x-requested-with", "XMLHttpRequest");
    if let Some(c) = cookie {
        builder = builder.header("cookie", c);
    }
    let body_bytes = match &body {
        Some(v) => {
            builder = builder.header("content-type", "application/json");
            Body::from(serde_json::to_vec(v).unwrap())
        }
        None => Body::empty(),
    };
    let req = builder.body(body_bytes).expect("build request");
    let res = app.clone().oneshot(req).await.expect("oneshot");
    let status = res.status();
    let headers = res.headers().clone();
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("read body");
    let value: Value = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, headers, value)
}

async fn register(app: &Router, email: &str) -> String {
    let (status, headers, body) = call(app, "POST", "/api/auth/register", None,
        Some(json!({ "email": email, "password": "StrongPass987", "name": "Lan Anh", "remember": true }))).await;
    assert_eq!(status, StatusCode::CREATED, "register: {body}");
    cookies_from(&headers)
}

#[tokio::test]
async fn body_and_calc_flow() {
    let (app, _db) = setup().await;
    let email = unique_email("body-calc");
    let cookie = register(&app, &email).await;

    let (status, _, _) = call(&app, "GET", "/api/metrics/2026-12-01", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, body) = call(
        &app,
        "PUT",
        "/api/metrics/2026-12-01",
        Some(&cookie),
        Some(json!({ "weightKg": 80, "steps": 9000, "sleepHours": 7.5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["log"]["weightKg"].as_f64(), Some(80.0));
    assert_eq!(body["data"]["log"]["steps"], 9000);

    let (status, _, _) = call(&app, "PATCH", "/api/me", Some(&cookie),
        Some(json!({ "profile": { "sex": "male", "heightCm": 180, "birthDate": "1996-06-01", "activityLevel": "moderate" } }))).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, body) = call(&app, "PUT", "/api/metrics/2026-12-01", Some(&cookie),
        Some(json!({ "weightKg": 80, "steps": 10000, "measurements": { "waistCm": 85, "neckCm": 40 } }))).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let computed = &body["data"]["log"]["computed"];
    assert_eq!(computed["bmi"], 24.7);
    assert_eq!(computed["bmr"].as_f64(), Some(1780.0));
    assert_eq!(computed["tdee"].as_f64(), Some(2759.0));
    let navy = computed["bodyFatNavy"].as_f64().expect("bodyFatNavy");
    assert!((navy - 14.5).abs() < 0.2, "bodyFatNavy={navy}");

    let (status, _, body) = call(&app, "GET", "/api/metrics/2026-12-01", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["log"]["dateKey"], "2026-12-01");

    let (status, _, body) = call(&app, "GET", "/api/metrics?days=3650", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["logs"].as_array().unwrap().len(), 1);

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/metrics/summary?days=90",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["count"], 1);
    assert_eq!(body["data"]["latest"]["dateKey"], "2026-12-01");
    assert!(body["data"]["warnings"].is_array());
    assert_eq!(body["data"]["profile"]["heightCm"].as_f64(), Some(180.0));

    let (status, _, body) = call(
        &app,
        "PUT",
        "/api/metrics/2026-12-02",
        Some(&cookie),
        Some(json!({ "weightKg": 10 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");

    let (status, _, _) = call(
        &app,
        "PUT",
        "/api/metrics/2026-13-40",
        Some(&cookie),
        Some(json!({ "weightKg": 80 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, headers, _) =
        call(&app, "GET", "/api/metrics/export.csv", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    let ct = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert!(ct.contains("text/csv"), "ct={ct}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/calc/bmr",
        Some(&cookie),
        Some(json!({ "sex": "male", "weightKg": 80, "heightCm": 180, "age": 30 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["output"]["bmr"].as_f64(), Some(1780.0));

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/calc/bmr?save=true",
        Some(&cookie),
        Some(json!({ "sex": "female", "weightKg": 60, "heightCm": 165, "age": 28 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/calc/tonnage",
        Some(&cookie),
        Some(json!({ "sets": [{ "weightKg": 100, "reps": 5, "muscleGroup": "chest" }] })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["output"]["tonnage"].as_f64(), Some(500.0));
    assert_eq!(body["data"]["output"]["setsByMuscle"]["chest"], 1);

    let (status, _, body) = call(&app, "GET", "/api/calc/history", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let history = body["data"]["history"].as_array().expect("history array");
    assert_eq!(history.len(), 1);
    let hist_id = history[0]["_id"].as_str().unwrap().to_string();
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/calc/history/{hist_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = call(&app, "GET", "/api/calc/history", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["history"].as_array().unwrap().len(), 0);

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/calc/khong-ton-tai",
        Some(&cookie),
        Some(json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "body={body}");
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/calc/bmi",
        Some(&cookie),
        Some(json!({ "weightKg": 80 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");

    let email2 = unique_email("body-calc-other");
    let cookie2 = register(&app, &email2).await;
    let (status, _, _) = call(&app, "GET", "/api/metrics/2026-12-01", Some(&cookie2), None).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, body) = call(&app, "GET", "/api/metrics?days=3650", Some(&cookie2), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["logs"].as_array().unwrap().len(), 0);
}

#[tokio::test]
async fn photo_upload_serve_delete() {
    let (app, _db) = setup().await;
    let email = unique_email("body-photo");
    let cookie = register(&app, &email).await;
    let (status, _, _) = call(
        &app,
        "PUT",
        "/api/metrics/2026-12-01",
        Some(&cookie),
        Some(json!({ "weightKg": 80 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let boundary = "----ptbtestboundary1234";
    let mut payload: Vec<u8> = Vec::new();
    payload.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    payload.extend_from_slice(b"Content-Disposition: form-data; name=\"note\"\r\n\r\n");
    payload.extend_from_slice("sau 1 thang".as_bytes());
    payload.extend_from_slice(b"\r\n");
    payload.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
    payload.extend_from_slice(
        b"Content-Disposition: form-data; name=\"photo\"; filename=\"test.png\"\r\n",
    );
    payload.extend_from_slice(b"Content-Type: image/png\r\n\r\n");
    let mut png: Vec<u8> = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&[0u8; 32]);
    payload.extend_from_slice(&png);
    payload.extend_from_slice(b"\r\n");
    payload.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());

    let req = Request::builder()
        .method("POST")
        .uri("/api/metrics/2026-12-01/photos")
        .header("x-requested-with", "XMLHttpRequest")
        .header("cookie", &cookie)
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(payload))
        .expect("multipart request");
    let res = app.clone().oneshot(req).await.expect("oneshot");
    assert_eq!(res.status(), StatusCode::CREATED);
    let bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("body");
    let body: Value = serde_json::from_slice(&bytes).expect("json");
    let filename = body["data"]["photo"]["filename"]
        .as_str()
        .expect("filename")
        .to_string();
    assert!(filename.ends_with(".png"), "filename={filename}");
    assert_eq!(body["data"]["log"]["photos"].as_array().unwrap().len(), 1);

    let (status, headers, _) = call(
        &app,
        "GET",
        &format!("/api/metrics/photos/{filename}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let ct = headers
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("");
    assert_eq!(ct, "image/png");

    let cookie2 = register(&app, &unique_email("body-photo-other")).await;
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/metrics/photos/{filename}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/metrics/2026-12-01/photos/{filename}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/metrics/photos/{filename}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

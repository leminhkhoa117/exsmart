//! Integration test cho lat S1 (Auth + Me) tren MongoDB test that.
//! Can TEST_MONGO_URI (mac dinh mongodb://127.0.0.1:27018/pt-brain-test?replicaSet=rs0).
//! Trong verify.ps1, test chay trong docker network voi TEST_MONGO_URI tro vao mongo-test.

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
use bson::doc;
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
    user_agent: Option<&str>,
) -> (StatusCode, HeaderMap, Value) {
    let mut builder = Request::builder()
        .method(method)
        .uri(path)
        .header("x-requested-with", "XMLHttpRequest");
    if let Some(c) = cookie {
        builder = builder.header("cookie", c);
    }
    if let Some(ua) = user_agent {
        builder = builder.header("user-agent", ua);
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

async fn login_with(app: &Router, email: &str, ua: &str) -> (StatusCode, HeaderMap, Value) {
    call(
        app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "StrongPass987", "remember": true })),
        Some(ua),
    )
    .await
}

#[tokio::test]
async fn auth_full_flow() {
    let (app, database) = setup().await;
    let email = unique_email("auth-flow");

    // providers: chua cau hinh Google trong test config
    let (status, _, body) = call(&app, "GET", "/api/auth/providers", None, None, None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["google"], false);

    // register
    let (status, headers, body) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "StrongPass987", "name": "Lan Anh", "remember": true })),
        Some("Mozilla/5.0 Chrome/120 Windows"),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let cookie1 = cookies_from(&headers);
    assert!(cookie1.contains("pt_access="), "cookie1={cookie1}");
    assert!(cookie1.contains("pt_refresh="), "cookie1={cookie1}");
    assert_eq!(body["data"]["user"]["email"], email);
    assert_eq!(body["data"]["user"]["hasPassword"], true);
    assert_eq!(body["data"]["user"]["onboardingRequired"], true);
    assert!(
        body["data"]["user"].get("passwordHash").is_none(),
        "khong lo hash: {body}"
    );

    // register trung email -> 409
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "StrongPass987", "name": "Lan Anh" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");

    // /me khong cookie -> 401; co cookie -> 200
    let (status, _, _) = call(&app, "GET", "/api/me", None, None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, _, body) = call(&app, "GET", "/api/me", Some(&cookie1), None, None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["user"]["email"], email);

    // cap nhat ho so
    let (status, _, body) = call(
        &app,
        "PATCH",
        "/api/me",
        Some(&cookie1),
        Some(json!({ "profile": {
            "sex": "female", "birthDate": "1996-05-20", "heightCm": 168,
            "weightKg": 62, "healthConditions": ["knee_pain"]
        }})),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["user"]["profile"]["heightCm"], 168.0);
    assert_eq!(body["data"]["age"], 30); // 2026-12 - 1996-05

    // refresh xoay token; token cu van dung duoc trong cua so an han
    let (status, headers, _) = call(
        &app,
        "POST",
        "/api/auth/refresh",
        Some(&cookie1),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let cookie2 = cookies_from(&headers);
    assert!(cookie2.contains("pt_refresh="));
    let (status, headers, _) = call(
        &app,
        "POST",
        "/api/auth/refresh",
        Some(&cookie1),
        None,
        None,
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "token cu trong an han phai duoc chap nhan"
    );
    let _cookie3 = cookies_from(&headers);
    // token dau tien nay da het an han (prev da chuyen sang token thu hai) -> bi tu choi + phien bi thu hoi
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/auth/refresh",
        Some(&cookie1),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // dang nhap lai (thiet bi 1 va 2)
    let (status, headers, _) = login_with(&app, &email, "Mozilla/5.0 Chrome/120 Windows").await;
    assert_eq!(status, StatusCode::OK);
    let dev1 = cookies_from(&headers);
    let (status, headers, _) = login_with(&app, &email, "Mozilla/5.0 Firefox/121 Linux").await;
    assert_eq!(status, StatusCode::OK);
    let dev2 = cookies_from(&headers);

    // danh sach phien: thay ca 2 thiet bi, dung phien hien tai
    let (status, _, body) = call(&app, "GET", "/api/me/sessions", Some(&dev2), None, None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let sessions = body["data"]["sessions"].as_array().expect("sessions array");
    assert!(sessions.len() >= 2, "sessions={sessions:?}");
    let current = sessions
        .iter()
        .find(|s| s["current"] == true)
        .expect("co phien hien tai");
    let other = sessions
        .iter()
        .find(|s| s["current"] != true)
        .expect("co phien khac");
    let other_id = other["id"].as_str().unwrap().to_string();
    assert_eq!(current["device"], "Firefox · Linux");

    // thu hoi phien thiet bi 1 bang cookie thiet bi 2
    let (status, _, body) = call(
        &app,
        "DELETE",
        &format!("/api/me/sessions/{other_id}"),
        Some(&dev2),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["revoked"], true);
    let (status, _, _) = call(&app, "GET", "/api/me", Some(&dev1), None, None).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "phien bi thu hoi khong con dung duoc"
    );

    // doi mat khau sai hien tai -> 400; dung -> 200 va phien hien tai duoc cap lai token moi
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/me/password",
        Some(&dev2),
        Some(json!({ "currentPassword": "WrongPass123", "newPassword": "NewStrongPass456" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, headers, body) = call(
        &app,
        "POST",
        "/api/me/password",
        Some(&dev2),
        Some(json!({ "currentPassword": "StrongPass987", "newPassword": "NewStrongPass456" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["sessionsRevoked"], true);
    let dev2_new = cookies_from(&headers);
    let (status, _, _) = call(&app, "GET", "/api/me", Some(&dev2), None, None).await;
    assert_eq!(
        status,
        StatusCode::UNAUTHORIZED,
        "access token cu mat hieu luc ngay sau doi mat khau"
    );
    let (status, _, _) = call(&app, "GET", "/api/me", Some(&dev2_new), None, None).await;
    assert_eq!(status, StatusCode::OK);

    // dang nhap bang mat khau cu -> 401; bang mat khau moi -> 200
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "StrongPass987" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    let (status, headers, _) = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "NewStrongPass456" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let dev3 = cookies_from(&headers);

    // quen mat khau: dev/test khong co RESEND_API_KEY -> tra devResetUrl
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/forgot-password",
        None,
        Some(json!({ "email": email })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["requested"], true);
    let reset_url = body["data"]["devResetUrl"]
        .as_str()
        .expect("devResetUrl trong test")
        .to_string();
    let token = reset_url
        .split("token=")
        .nth(1)
        .expect("token trong url")
        .to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/reset-password",
        None,
        Some(json!({ "token": token.clone(), "newPassword": "ResetPass7890" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");

    // token dung lai lan hai -> 400; moi session cu bi dang xuat
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/auth/reset-password",
        None,
        Some(json!({ "token": token, "newPassword": "ResetPass7890" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, _) = call(&app, "GET", "/api/me", Some(&dev3), None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    // dang nhap bang mat khau moi sau reset
    let (status, headers, _) = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "ResetPass7890" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let dev4 = cookies_from(&headers);

    // xoa tai khoan: sai mat khau -> 400; dung -> 200 va user bi xoa khoi DB
    let (status, _, _) = call(
        &app,
        "DELETE",
        "/api/me",
        Some(&dev4),
        Some(json!({ "password": "WrongPass123" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, _, body) = call(
        &app,
        "DELETE",
        "/api/me",
        Some(&dev4),
        Some(json!({ "password": "ResetPass7890" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let remaining = database
        .collection::<bson::Document>("users")
        .count_documents(doc! { "email": email.clone() })
        .await
        .expect("count users");
    assert_eq!(remaining, 0, "user da bi xoa khoi DB");
    let (status, _, _) = call(&app, "GET", "/api/me", Some(&dev4), None, None).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn lockout_after_five_failed_logins() {
    let (app, _db) = setup().await;
    let email = unique_email("lockout");
    let (status, _, _) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": email, "password": "LockoutPass123", "name": "Khoa Test" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);

    for i in 0..5 {
        let (status, _, body) = call(
            &app,
            "POST",
            "/api/auth/login",
            None,
            Some(json!({ "email": email, "password": "WrongPass999" })),
            None,
        )
        .await;
        assert_eq!(
            status,
            StatusCode::UNAUTHORIZED,
            "lan sai thu {}: {body}",
            i + 1
        );
    }
    // Khoa tam 15 phut: mat khau dung van bi tu choi voi thong bao chung chung.
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/login",
        None,
        Some(json!({ "email": email, "password": "LockoutPass123" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "body={body}");
    assert_eq!(body["error"]["message"], "Email hoặc mật khẩu không đúng");
}

#[tokio::test]
async fn validation_errors_use_envelope() {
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
    let cfg = Config::from_map(&env).expect("config");
    let app = build_app(AppState::new(Arc::new(cfg), None));

    // Mat khau qua ngan/khong co chu/so
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(json!({ "email": "weak@example.com", "password": "short", "name": "Lan Anh" })),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let details = body["error"]["details"].as_array().expect("details");
    assert!(details.iter().any(|d| d["path"] == "password"));

    // Email sai dinh dang
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(
            json!({ "email": "khong-phai-email", "password": "StrongPass987", "name": "Lan Anh" }),
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");

    // Mat khau pho bien
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/auth/register",
        None,
        Some(
            json!({ "email": "common@example.com", "password": "password123", "name": "Lan Anh" }),
        ),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
}

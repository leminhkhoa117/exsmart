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

fn percent_encode(s: &str) -> String {
    let mut out = String::new();
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(byte as char)
            }
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[tokio::test]
async fn training_flow() {
    let (app, _db) = setup().await;
    let email = unique_email("training");
    let cookie = register(&app, &email).await;

    // Thu vien bai tap da seed (110 bai, loc theo nhom co va tim kiem)
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/exercises?muscle=chest",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let chest = body["data"]["exercises"].as_array().unwrap();
    assert!(chest.len() >= 5, "bai chest: {}", chest.len());
    assert!(
        chest.first().unwrap()["isCompound"].as_bool() == Some(true),
        "bai compound dung dau"
    );
    let (status, _, body) = call(&app, "GET", "/api/exercises?q=squat", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    let squats = body["data"]["exercises"].as_array().unwrap();
    assert!(
        squats.iter().any(|e| e["nameVi"]
            .as_str()
            .unwrap()
            .to_lowercase()
            .contains("squat")),
        "tim squat: {squats:?}"
    );

    // Suggest theo quy tac (khong AI)
    let (status, _, body) = call(&app, "POST", "/api/programs/suggest", Some(&cookie),
        Some(json!({ "daysPerWeek": 4, "goal": "cut", "experience": "beginner", "equipment": ["barbell", "dumbbell"], "sessionMinutes": 60 }))).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["split"], "upper_lower");
    assert_eq!(body["data"]["days"].as_array().unwrap().len(), 4);
    for day in body["data"]["days"].as_array().unwrap() {
        assert!(day["exercises"].as_array().unwrap().len() <= 5);
    }
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/programs/suggest",
        Some(&cookie),
        Some(json!({ "goal": "sai" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");

    // Tao giao an tu do + volume
    let (status, _, body) = call(&app, "POST", "/api/programs", Some(&cookie),
        Some(json!({
            "name": "Test A", "daysPerWeek": 2, "goal": "maintain",
            "days": [{ "name": "Ngày A", "exercises": [{ "name": "Squat", "muscleGroup": "quads", "sets": 4, "repRange": { "min": 6, "max": 10 } }] }]
        }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let program_id = body["data"]["program"]["_id"].as_str().unwrap().to_string();
    assert_eq!(
        body["data"]["program"]["days"][0]["exercises"][0]["targetRir"].as_f64(),
        Some(2.0)
    );
    assert_eq!(
        body["data"]["program"]["days"][0]["exercises"][0]["restSec"],
        120
    );

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/programs/{program_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["volume"]["totalSets"].as_f64(), Some(4.0));
    assert_eq!(
        body["data"]["volume"]["volume"]["quads"].as_f64(),
        Some(4.0)
    );

    let (status, _, body) = call(
        &app,
        "PATCH",
        &format!("/api/programs/{program_id}"),
        Some(&cookie),
        Some(json!({ "name": "Test B" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["program"]["name"], "Test B");

    // Apply changes: 1 hop le, 1 bi bo qua (repMin > repMax)
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/programs/{program_id}/apply-changes"),
        Some(&cookie),
        Some(json!({ "changes": [
            { "dayName": "Ngày A", "exerciseName": "Squat", "field": "sets", "after": 5 },
            { "dayName": "Ngày A", "exerciseName": "Squat", "field": "repMin", "after": 12 }
        ]})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["applied"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"]["skipped"].as_array().unwrap().len(), 1);
    assert_eq!(body["data"]["skipped"][0]["reason"], "repMin > repMax");

    // Tat ca thay doi deu sai -> 400 NO_CHANGES_APPLIED
    let (status, _, body) = call(&app, "POST", &format!("/api/programs/{program_id}/apply-changes"), Some(&cookie),
        Some(json!({ "changes": [{ "dayName": "KhongCo", "exerciseName": "Squat", "field": "sets", "after": 5 }] }))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert_eq!(body["error"]["code"], "NO_CHANGES_APPLIED");

    // Workout suc manh: computed tonnage/1RM dung cong thuc cu
    let (status, _, body) = call(&app, "POST", "/api/workouts", Some(&cookie),
        Some(json!({
            "date": "2026-12-01", "programId": program_id, "dayName": "Ngày A",
            "sets": [
                { "exercise": "Squat", "muscleGroup": "quads", "weightKg": 100, "reps": 5, "rir": 2 },
                { "exercise": "Squat", "muscleGroup": "quads", "weightKg": 100, "reps": 6 }
            ]
        }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(
        body["data"]["workout"]["computed"]["tonnage"].as_f64(),
        Some(1100.0)
    );
    let est = body["data"]["workout"]["computed"]["estimated1RMs"]["Squat"]
        .as_f64()
        .expect("estimated1RM");
    assert!((est - 118.1).abs() < 0.2, "estimated1RM={est}");
    let workout_id = body["data"]["workout"]["_id"].as_str().unwrap().to_string();

    // Cardio uoc tinh calo theo can nang ho so
    let (status, _, _) = call(
        &app,
        "PATCH",
        "/api/me",
        Some(&cookie),
        Some(json!({ "profile": { "weightKg": 70 } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = call(&app, "POST", "/api/workouts", Some(&cookie),
        Some(json!({ "date": "2026-12-02", "kind": "cardio", "activity": "running", "durationMin": 30, "distanceKm": 5 }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["workout"]["caloriesBurned"], 385);
    assert_eq!(body["data"]["workout"]["caloriesSource"], "estimated");
    assert_eq!(
        body["data"]["workout"]["computed"]["met"].as_f64(),
        Some(11.0)
    );

    // Cardio nhap tay + thieu activity
    let (status, _, body) = call(&app, "POST", "/api/workouts", Some(&cookie),
        Some(json!({ "date": "2026-12-03", "kind": "cardio", "activity": "walking", "durationMin": 20, "caloriesBurned": 150 }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["workout"]["caloriesSource"], "manual");
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/workouts",
        Some(&cookie),
        Some(json!({ "date": "2026-12-03", "kind": "cardio", "durationMin": 20 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");

    // List cardio + progression
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/workouts?kind=cardio",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["workouts"].as_array().unwrap().len(), 2);
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/workouts/progression/Squat",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let points = body["data"]["points"].as_array().unwrap();
    assert_eq!(points.len(), 1);
    assert!((points[0]["estimated1RM"].as_f64().unwrap() - 118.1).abs() < 0.2);

    // Suggestions cho ngay tap: chua dat repMax -> add_reps
    let day_q = percent_encode("Ngày A");
    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/programs/{program_id}/suggestions?dayName={day_q}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(
        body["data"]["suggestions"][0]["suggestion"]["action"],
        "add_reps"
    );
    assert_eq!(body["data"]["suggestions"][0]["lastDate"], "2026-12-01");

    // IDOR: user khac khong thay giao an/buoi tap cua nguoi nay
    let cookie2 = register(&app, &unique_email("training-other")).await;
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/programs/{program_id}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/workouts/{workout_id}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (_status, _, body) = call(&app, "GET", "/api/programs", Some(&cookie2), None).await;
    assert_eq!(body["data"]["programs"].as_array().unwrap().len(), 0);

    // Xoa workout + program
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/workouts/{workout_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/programs/{program_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/programs/{program_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

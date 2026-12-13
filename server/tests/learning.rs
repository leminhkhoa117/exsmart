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
    learning::sm2::{review_flashcard, Sm2Card},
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

#[test]
fn sm2_golden_sequence() {
    let path = format!("{}/tests/fixtures/sm2.json", env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(&path).expect("doc sm2 fixture");
    let fixture: Value = serde_json::from_str(&text).expect("parse sm2 fixture");
    let now_ms = chrono::DateTime::parse_from_rfc3339("2026-01-01T00:00:00.000Z")
        .unwrap()
        .timestamp_millis();
    for step in fixture["steps"].as_array().expect("steps") {
        let input = &step["input"];
        let card = Sm2Card {
            ease: input["ease"].as_f64().unwrap_or(2.5),
            interval_days: input["intervalDays"].as_i64().unwrap_or(0),
            reps: input["reps"].as_i64().unwrap_or(0),
            lapses: input["lapses"].as_i64().unwrap_or(0),
        };
        let next = review_flashcard(&card, step["quality"].as_i64().unwrap(), now_ms);
        let expected = &step["expected"];
        assert_eq!(next.ease, expected["ease"].as_f64().unwrap(), "ease");
        assert_eq!(
            next.interval_days,
            expected["intervalDays"].as_i64().unwrap(),
            "interval"
        );
        assert_eq!(next.reps, expected["reps"].as_i64().unwrap(), "reps");
        assert_eq!(next.lapses, expected["lapses"].as_i64().unwrap(), "lapses");
        let due_iso = chrono::DateTime::from_timestamp_millis(next.due_ms)
            .unwrap()
            .format("%Y-%m-%dT%H:%M:%S%.3fZ")
            .to_string();
        assert_eq!(due_iso, expected["dueDate"].as_str().unwrap(), "dueDate");
        assert_eq!(next.last_quality, expected["lastQuality"].as_i64().unwrap());
    }
}

#[tokio::test]
async fn curriculum_flow() {
    let (app, _db) = setup().await;
    let cookie = register(&app, &unique_email("learning")).await;

    // Cay giao trinh
    let (status, _, body) = call(&app, "GET", "/api/curriculum", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["overall"]["totalLessons"], 73);
    assert_eq!(body["data"]["modules"].as_array().unwrap().len(), 6);
    assert!(body["data"]["disclaimer"]
        .as_str()
        .unwrap()
        .contains("không thay thế"));
    assert!(body["data"]["continueLesson"].as_str().is_some());

    // Chi tiet bai + danh dau dang doc
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/curriculum/lessons/anat-1-1",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["lesson"]["slug"], "anat-1-1");
    assert_eq!(body["data"]["progress"]["status"], "reading"); // recordView tao progress reading ngay lan xem dau (nhu ban cu)
    assert!(body["data"]["lesson"]["images"][0]["url"]
        .as_str()
        .unwrap()
        .starts_with("/curriculum/images/"));
    let answers: Vec<i64> = body["data"]["lesson"]["quiz"]
        .as_array()
        .unwrap()
        .iter()
        .map(|q| q["answer"].as_i64().unwrap())
        .collect();
    assert!(answers.len() >= 4);

    let (status, _, body) = call(
        &app,
        "PUT",
        "/api/curriculum/progress/anat-1-1",
        Some(&cookie),
        Some(json!({ "status": "reading" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["progress"]["status"], "reading");

    let (_status, _, body) = call(
        &app,
        "GET",
        "/api/curriculum/lessons/anat-1-1",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["progress"]["status"], "reading");
    assert!(body["data"]["progress"]["lastViewedAt"].is_string());

    // Quiz sai do dai -> 400 co thong bao dung so cau
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/quiz",
        Some(&cookie),
        Some(json!({ "answers": [0, 1] })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "body={body}");
    assert!(body["error"]["message"]
        .as_str()
        .unwrap()
        .contains("đáp án"));

    // Lam dung het -> 100; lam sai het -> 0 nhung quizBest giu nguyen
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/quiz",
        Some(&cookie),
        Some(json!({ "answers": answers })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["score"], 100);
    assert_eq!(body["data"]["quizBest"], 100);
    assert_eq!(body["data"]["quizAttempts"], 1);
    let wrong: Vec<i64> = answers.iter().map(|a| (a + 1) % 4).collect();
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/quiz",
        Some(&cookie),
        Some(json!({ "answers": wrong })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["score"], 0);
    assert_eq!(body["data"]["quizBest"], 100);
    assert_eq!(body["data"]["quizAttempts"], 2);

    // Bai khong ton tai
    let (status, _, _) = call(
        &app,
        "GET",
        "/api/curriculum/lessons/khong-co-1-1",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    // Hoan thanh bai
    let (status, _, body) = call(
        &app,
        "PUT",
        "/api/curriculum/progress/anat-1-1",
        Some(&cookie),
        Some(json!({ "status": "completed" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(body["data"]["progress"]["completedAt"].is_string());

    // Learning hub: summary/next/recommendations/apply/dismiss/track
    let (status, _, body) = call(&app, "GET", "/api/learning/summary", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["totals"]["total"], 73);
    assert_eq!(body["data"]["totals"]["completed"], 1);
    assert!(body["data"]["week"]["views"].as_i64().unwrap() >= 1);
    assert!(body["data"]["streakDays"].as_i64().unwrap() >= 1);

    let (status, _, body) = call(&app, "GET", "/api/learning/next", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(body["data"]["recommendations"].is_array());

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/learning/recommendations?surface=dashboard",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let recs = body["data"]["recommendations"].as_array().unwrap();
    assert!(!recs.is_empty(), "phai co goi y dashboard");
    assert!(recs[0]["reason"].as_str().is_some());

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/learning/lessons/anat-1-1/apply",
        Some(&cookie),
        Some(json!({ "actionType": "open_calculator", "label": "test", "surface": "dashboard" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["mastery"], 70);
    assert_eq!(
        body["data"]["progress"]["appliedActions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );

    let (status, _, _) = call(
        &app,
        "POST",
        "/api/learning/track",
        Some(&cookie),
        Some(
            json!({ "type": "recommend_click", "lessonSlug": "anat-1-1", "surface": "dashboard" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    let (status, _, _) = call(
        &app,
        "POST",
        "/api/learning/dismiss",
        Some(&cookie),
        Some(json!({ "lessonSlug": "anat-1-1", "surface": "dashboard" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = call(
        &app,
        "GET",
        "/api/learning/recommendations?surface=dashboard",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let recs2 = body["data"]["recommendations"].as_array().unwrap();
    assert!(
        !recs2.iter().any(|r| r["slug"] == "anat-1-1"),
        "bai da dismiss khong xuat hien lai: {recs2:?}"
    );

    let (status, _, _) = call(
        &app,
        "GET",
        "/api/learning/recommendations?surface=khong-co",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    // S6: quiz-ai goi AI that; test env chua cau hinh AI_API_KEY -> 503 AI_NOT_CONFIGURED
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "body={body}");
    assert_eq!(body["error"]["code"], "AI_NOT_CONFIGURED");
}

#[tokio::test]
async fn flashcards_notes_terms_flow() {
    let (app, _db) = setup().await;
    let cookie = register(&app, &unique_email("cards")).await;

    // Term: tao moi -> 201 existed false; tao lai cung en -> 200 existed true va cap nhat vi
    let (status, _, body) = call(&app, "POST", "/api/terms", Some(&cookie),
        Some(json!({ "en": "Progressive overload", "vi": "Tăng tiến dần", "explanation": "Tăng tải dần" }))).await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["existed"], false);
    let term_id = body["data"]["term"]["_id"].as_str().unwrap().to_string();
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/terms",
        Some(&cookie),
        Some(json!({ "en": "Progressive overload", "vi": "Tăng tải tiến dần (mới)" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["existed"], true);
    assert_eq!(body["data"]["term"]["vi"], "Tăng tải tiến dần (mới)");

    // Flashcard tu term + on tap SM-2
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/flashcards",
        Some(&cookie),
        Some(json!({ "termId": term_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    assert_eq!(body["data"]["card"]["front"], "Progressive overload");
    let card_id = body["data"]["card"]["_id"].as_str().unwrap().to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/flashcards/{card_id}/review"),
        Some(&cookie),
        Some(json!({ "quality": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["card"]["reps"], 1);
    assert_eq!(body["data"]["card"]["intervalDays"], 1);
    assert!((body["data"]["card"]["ease"].as_f64().unwrap() - 2.6).abs() < 1e-9);

    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/flashcards/{card_id}/review"),
        Some(&cookie),
        Some(json!({ "quality": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["card"]["reps"], 2);
    assert_eq!(body["data"]["card"]["intervalDays"], 6);

    // Due list: the vua on (due +6 ngay) khong nam trong due=true
    let (status, _, body) =
        call(&app, "GET", "/api/flashcards?due=true", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["stats"]["total"], 1);
    assert_eq!(body["data"]["stats"]["due"], 0);

    // Flashcard thu cong + sua + xoa
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/flashcards",
        Some(&cookie),
        Some(json!({ "front": "1RM?", "back": "Muc ta toi da 1 rep" })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let card2 = body["data"]["card"]["_id"].as_str().unwrap().to_string();
    let (status, _, body) = call(
        &app,
        "PATCH",
        &format!("/api/flashcards/{card2}"),
        Some(&cookie),
        Some(json!({ "front": "1RM la gi?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["card"]["front"], "1RM la gi?");
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/flashcards/{card2}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, _) = call(&app, "GET", "/api/flashcards", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);

    // Notes: tao, tim kiem, sua, xoa
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/notes",
        Some(&cookie),
        Some(json!({ "text": "Ghi chu ve squat form", "tags": ["form"] })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let note_id = body["data"]["note"]["_id"].as_str().unwrap().to_string();
    let (status, _, body) = call(&app, "GET", "/api/notes?q=SQUAT", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["notes"].as_array().unwrap().len(), 1);
    let (status, _, body) = call(
        &app,
        "PATCH",
        &format!("/api/notes/{note_id}"),
        Some(&cookie),
        Some(json!({ "text": "Ghi chu ve squat depth" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["note"]["text"], "Ghi chu ve squat depth");
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/notes/{note_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // Term update + xoa
    let (status, _, body) = call(
        &app,
        "PATCH",
        &format!("/api/terms/{term_id}"),
        Some(&cookie),
        Some(json!({ "vi": "Tăng tiến dần v2" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["term"]["vi"], "Tăng tiến dần v2");
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/terms/{term_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);

    // IDOR: user khac khong thay flashcard/note/term cua user nay
    let cookie2 = register(&app, &unique_email("cards-other")).await;
    let (status, _, body) = call(&app, "GET", "/api/flashcards", Some(&cookie2), None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["data"]["stats"]["total"], 0);
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/flashcards/{card_id}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

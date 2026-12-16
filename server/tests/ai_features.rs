mod common;

use axum::{
    body::Body,
    http::{HeaderMap, StatusCode},
    Router,
};
use serde_json::{json, Value};

use pt_brain_server::app::AppState;

use common::{
    call, call_raw, call_text, create_ready_summary, long_text, png_1x1, register, research_env,
    setup, start_fake_ai, start_fake_research, unique_email, FakeAi, MultiPart,
};

// build_multipart trong common de quote cua name/filename chua dong nen
// truong file khong duoc nhan dien (test PDF o research_ai cung fail vi
// builder nay). Test file nay dung builder dung quote rieng, khong sua common.
fn build_multipart_correct(parts: &[MultiPart]) -> (Vec<u8>, String) {
    let boundary = "----ptbrain-test-boundary-9f3a";
    let mut body: Vec<u8> = Vec::new();
    for part in parts {
        body.extend_from_slice(format!("--{boundary}\r\n").as_bytes());
        let mut disposition = format!("Content-Disposition: form-data; name=\"{}\"", part.name);
        if let Some(filename) = &part.filename {
            disposition.push_str(&format!("; filename=\"{}\"", filename));
        }
        disposition.push_str("\r\n");
        body.extend_from_slice(disposition.as_bytes());
        if let Some(ct) = &part.content_type {
            body.extend_from_slice(format!("Content-Type: {ct}\r\n").as_bytes());
        }
        body.extend_from_slice(b"\r\n");
        body.extend_from_slice(&part.data);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{boundary}--\r\n").as_bytes());
    (body, format!("multipart/form-data; boundary={boundary}"))
}

async fn call_multipart_correct(
    app: &Router,
    path: &str,
    cookie: &str,
    parts: &[MultiPart],
) -> (StatusCode, HeaderMap, Value) {
    let (bytes, ct) = build_multipart_correct(parts);
    let (status, headers, raw) = call_raw(
        app,
        "POST",
        path,
        Some(cookie),
        Some(Body::from(bytes)),
        Some(&ct),
    )
    .await;
    let value: Value = if raw.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&raw).unwrap_or(Value::Null)
    };
    (status, headers, value)
}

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
async fn lesson_ai_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("lesson-ai")).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "quiz-ai: {body}");
    assert_eq!(
        body["data"]["quiz"]["questions"].as_array().unwrap().len(),
        5,
        "body={body}"
    );

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/ask",
        Some(&cookie),
        Some(json!({ "message": "Cơ này làm gì?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "ask: {body}");
    assert!(
        !body["data"]["answer"].as_str().unwrap_or("").is_empty(),
        "body={body}"
    );
    assert!(body["data"]["evidence"].is_array(), "body={body}");

    let (status, _, streamed) = call_text(
        &app,
        "POST",
        "/api/curriculum/lessons/anat-1-1/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "Cơ này làm gì?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "ask/stream: {streamed}");
    assert!(streamed.contains("event: delta"), "streamed={streamed}");
    assert!(streamed.contains("event: done"), "streamed={streamed}");

    let (status, _, body) = call(&app, "GET", "/api/me/ai-usage", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "ai-usage: {body}");
    assert!(
        body["data"]["quiz"].as_i64().unwrap_or(0) >= 1,
        "body={body}"
    );
    assert!(
        body["data"]["curriculum"].as_i64().unwrap_or(0) >= 2,
        "body={body}"
    );
}

#[tokio::test]
async fn module_quiz_ai_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("module-quiz-ai")).await;

    // Ca cuon (module) -> 400 khi chapter khong ton tai, 404 khi module sai.
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/khong-co/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "unknown module: {body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/anat/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5, "chapter": 99 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "bad chapter: {body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/anat/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5, "chapter": 1 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "module quiz-ai: {body}");
    assert_eq!(body["data"]["moduleKey"], "anat");
    assert_eq!(body["data"]["chapter"], 1);
    assert!(
        body["data"]["lessonCount"].as_i64().unwrap_or(0) >= 1,
        "body={body}"
    );
    assert_eq!(
        body["data"]["quiz"]["questions"].as_array().unwrap().len(),
        5,
        "body={body}"
    );

    // Ca cuon khong truyen chapter cung tao duoc quiz tu noi dung giao trinh.
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/phys/quiz-ai",
        Some(&cookie),
        Some(json!({ "count": 5 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "whole-book quiz-ai: {body}");
    assert!(body["data"]["chapter"].is_null(), "body={body}");
    // Fake AI luôn trả 5 câu mẫu bất kể count yêu cầu (giống lesson_ai_flow).
    assert_eq!(
        body["data"]["quiz"]["questions"].as_array().unwrap().len(),
        5,
        "body={body}"
    );
}

#[tokio::test]
async fn module_ask_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("module-ask")).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/khong-co/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "Hỏi gì đó" })),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND, "unknown module: {body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/anat/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "Hỏi gì đó", "lesson": "nutr-1-1" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "foreign lesson: {body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/anat/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "Hỏi gì đó", "chapter": 99 })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "bad chapter: {body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/curriculum/modules/anat/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "   " })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "empty message: {body}");

    let (status, _, streamed) = call_text(
        &app,
        "POST",
        "/api/curriculum/modules/anat/ask/stream",
        Some(&cookie),
        Some(json!({ "message": "Giải thích mặt phẳng sagittal", "lesson": "anat-1-1" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "module ask/stream: {streamed}");
    assert!(streamed.contains("event: delta"), "streamed={streamed}");
    assert!(streamed.contains("event: done"), "streamed={streamed}");

    let (status, _, body) = call(&app, "GET", "/api/me/ai-usage", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "ai-usage: {body}");
    assert!(
        body["data"]["curriculum"].as_i64().unwrap_or(0) >= 1,
        "body={body}"
    );
}

#[tokio::test]
async fn quizzes_from_summary() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("quizzes-summary")).await;

    let summary_id = create_ready_summary(&app, &cookie, &long_text()).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/quizzes",
        Some(&cookie),
        Some(json!({ "summaryId": summary_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "quizzes: {body}");
    assert_eq!(
        body["data"]["quiz"]["questions"].as_array().unwrap().len(),
        5,
        "body={body}"
    );
    assert!(
        !body["data"]["paperTitle"].as_str().unwrap_or("").is_empty(),
        "body={body}"
    );
}

#[tokio::test]
async fn program_ai_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("program-ai")).await;

    let suggest_payload = json!({
        "goal": "maintain",
        "experience": "intermediate",
        "daysPerWeek": 3,
        "equipment": [],
        "sessionMinutes": 60
    });
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/programs/suggest-ai",
        Some(&cookie),
        Some(suggest_payload.clone()),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "suggest-ai: {body}");
    assert_eq!(body["data"]["source"], "ai", "body={body}");
    let days = body["data"]["days"].as_array().expect("days array").clone();
    assert_eq!(days.len(), 3, "body={body}");
    let first_exercise_id = body["data"]["days"][0]["exercises"][0]["exerciseId"]
        .as_str()
        .unwrap_or("")
        .to_string();
    assert!(!first_exercise_id.is_empty(), "body={body}");
    let program_name = body["data"]["name"]
        .as_str()
        .unwrap_or("Giáo án AI")
        .to_string();
    let days_per_week = body["data"]["daysPerWeek"].clone();

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/programs",
        Some(&cookie),
        Some(json!({ "name": program_name, "goal": "maintain", "daysPerWeek": days_per_week, "days": days })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create program: {body}");
    let program_id = body["data"]["program"]["_id"]
        .as_str()
        .expect("program id")
        .to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/programs/{program_id}/evaluate"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "evaluate: {body}");
    assert!(
        body["data"]["evaluation"]["score"].is_number(),
        "body={body}"
    );

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/programs/{program_id}/evaluations"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "evaluations: {body}");
    assert_eq!(body["data"]["evaluations"].as_array().unwrap().len(), 1);

    let mut fallback_payload = suggest_payload;
    fallback_payload["name"] = json!("INVALID_PLAN_XYZ");
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/programs/suggest-ai",
        Some(&cookie),
        Some(fallback_payload),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "suggest-ai fallback: {body}");
    assert_eq!(body["data"]["source"], "fallback", "body={body}");
}

#[tokio::test]
async fn meal_ai_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("meal-ai")).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meals/estimate",
        Some(&cookie),
        Some(json!({
            "mealType": "lunch",
            "items": [
                { "name": "Cơm", "grams": 200 },
                { "name": "Thịt gà", "grams": 150 }
            ]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "estimate: {body}");
    assert_eq!(
        body["data"]["analysis"]["totals"]["calories"].as_f64(),
        Some(700.0),
        "body={body}"
    );
    assert_eq!(
        body["data"]["analysis"]["items"][0]["per100g"]["calories"].as_f64(),
        Some(200.0),
        "body={body}"
    );

    let photo = png_1x1();
    let (status, _, body) = call_multipart_correct(
        &app,
        "/api/meals",
        &cookie,
        &[
            MultiPart {
                name: "photo".to_string(),
                filename: Some("meal.png".to_string()),
                content_type: Some("image/png".to_string()),
                data: photo.clone(),
            },
            MultiPart {
                name: "mealType".to_string(),
                filename: None,
                content_type: None,
                data: b"lunch".to_vec(),
            },
        ],
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "photo meal: {body}");
    assert_eq!(body["data"]["meal"]["source"], "ai", "body={body}");
    assert!(!body["data"]["meal"]["image"].is_null(), "body={body}");
    let meal_id = body["data"]["meal"]["_id"]
        .as_str()
        .expect("meal id")
        .to_string();

    let (status, _, bytes) = call_raw(
        &app,
        "GET",
        &format!("/api/meals/{meal_id}/photo"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(bytes, png_1x1());
}

#[tokio::test]
async fn meal_plan_ai_flow() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("meal-plan-ai")).await;

    let (status, _, body) = call(
        &app,
        "PATCH",
        "/api/me",
        Some(&cookie),
        Some(json!({ "profile": { "sex": "male", "heightCm": 175, "birthDate": "1996-06-01", "activityLevel": "moderate" } })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "patch me: {body}");

    let (status, _, body) = call(
        &app,
        "PUT",
        "/api/metrics/2026-12-01",
        Some(&cookie),
        Some(json!({ "weightKg": 70 })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "put metrics: {body}");

    // Server tu choi review tuan chua co ngay nao thuoc plan tinh den hom nay
    // (counted_days=0 khi cursor > today), nen plan bat dau tu hom nay (VN)
    // thay vi 2027-01-01 co dinh; weekStart o duoi dung bang startDate nay.
    let plan_start = (chrono::Utc::now() + chrono::Duration::hours(7)).date_naive();
    let plan_end = plan_start + chrono::Duration::days(13);
    let start_date = plan_start.format("%Y-%m-%d").to_string();
    let end_date = plan_end.format("%Y-%m-%d").to_string();
    let suggest_payload = json!({
        "goal": "maintain",
        "startDate": start_date,
        "endDate": end_date,
        "mealsPerDay": 3,
        "allergies": [],
        "dietStyle": "omnivore",
        "budget": "medium",
        "cookingMinutes": 30
    });
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meal-plans/suggest-ai",
        Some(&cookie),
        Some(suggest_payload),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "meal-plan suggest-ai: {body}");
    let preview = body["data"].clone();
    assert_eq!(
        preview["dailyTargets"]["calories"].as_f64(),
        Some(2556.0),
        "preview={preview}"
    );
    let cycle_days = preview["cycleDays"].as_array().expect("cycleDays array");
    assert_eq!(cycle_days.len(), 7, "preview={preview}");
    for day in cycle_days {
        assert_eq!(
            day["meals"].as_array().unwrap().len(),
            3,
            "preview={preview}"
        );
    }

    // Preview chua totals o tang day/meals (deny_unknown_fields khi tao plan),
    // nen giu nguyen label/meals/foods, bo totals truoc khi gui lai.
    let create_cycle_days: Vec<Value> = cycle_days
        .iter()
        .map(|day| {
            json!({
                "label": day["label"],
                "meals": day["meals"].as_array().unwrap().iter().map(|meal| {
                    json!({
                        "type": meal["type"],
                        "name": meal["name"],
                        "foods": meal["foods"]
                    })
                }).collect::<Vec<_>>()
            })
        })
        .collect();

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meal-plans",
        Some(&cookie),
        Some(json!({
            "name": preview["name"],
            "goal": preview["goal"],
            "startDate": preview["startDate"],
            "endDate": preview["endDate"],
            "cycleDays": create_cycle_days,
            "rationale": preview["rationale"],
            "cautions": preview["cautions"],
            "evidenceIds": preview["evidenceIds"],
            "source": preview["source"],
            "model": preview["model"]
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create meal-plan: {body}");
    let plan_id = body["data"]["plan"]["_id"]
        .as_str()
        .expect("plan id")
        .to_string();

    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/meal-plans/{plan_id}/reviews"),
        Some(&cookie),
        Some(json!({ "weekStart": start_date })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "create review: {body}");

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/meal-plans/{plan_id}/reviews"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "list reviews: {body}");
    assert_eq!(body["data"]["weeks"][0]["hasReview"], true, "body={body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/meal-plans/suggest-ai",
        Some(&cookie),
        Some(json!({
            "goal": "maintain",
            "startDate": "2020-01-01",
            "endDate": "2020-01-07",
            "mealsPerDay": 3,
            "allergies": [],
            "dietStyle": "omnivore",
            "budget": "medium",
            "cookingMinutes": 30
        })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "past suggest: {body}");
}

#[tokio::test]
async fn muscles_and_assessments() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("muscles-ai")).await;

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/muscles/chat",
        Some(&cookie),
        Some(json!({ "kind": "muscle", "slug": "pectoralis-major", "message": "Cơ ngực làm gì?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "muscles/chat: {body}");
    assert!(
        !body["data"]["answer"].as_str().unwrap_or("").is_empty(),
        "body={body}"
    );
    assert_eq!(body["data"]["structure"]["kind"], "muscle", "body={body}");

    let (status, _, body) = call(
        &app,
        "POST",
        "/api/muscles/chat",
        Some(&cookie),
        Some(json!({ "kind": "muscle", "slug": "khong-co", "message": "Cơ này làm gì?" })),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "bad slug: {body}");

    let (status, _, streamed) = call_text(
        &app,
        "POST",
        "/api/muscles/chat/stream",
        Some(&cookie),
        Some(json!({ "kind": "muscle", "slug": "pectoralis-major", "message": "Cơ ngực làm gì?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "muscles/chat/stream: {streamed}");
    assert!(streamed.contains("event: delta"), "streamed={streamed}");
    assert!(streamed.contains("event: done"), "streamed={streamed}");

    // Body assessment bang anh vision
    let views = serde_json::to_string(&json!(["front"])).unwrap();
    let (status, _, body) = call_multipart_correct(
        &app,
        "/api/body-assessments",
        &cookie,
        &[
            MultiPart {
                name: "photos".to_string(),
                filename: Some("body.png".to_string()),
                content_type: Some("image/png".to_string()),
                data: png_1x1(),
            },
            MultiPart {
                name: "notes".to_string(),
                filename: None,
                content_type: None,
                data: b"test".to_vec(),
            },
            MultiPart {
                name: "goal".to_string(),
                filename: None,
                content_type: None,
                data: b"maintain".to_vec(),
            },
            MultiPart {
                name: "views".to_string(),
                filename: None,
                content_type: None,
                data: views.into_bytes(),
            },
        ],
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body-assessment: {body}");
    assert!(
        !body["data"]["assessment"]["analysis"]["overall"]
            .as_str()
            .unwrap_or("")
            .is_empty(),
        "body={body}"
    );
    assert_eq!(
        body["data"]["evidence"].as_array().unwrap().len(),
        3,
        "body={body}"
    );
    let assessment_id = body["data"]["assessment"]["_id"]
        .as_str()
        .expect("assessment id")
        .to_string();
    let filename = body["data"]["assessment"]["images"][0]["filename"]
        .as_str()
        .expect("assessment image filename")
        .to_string();

    let (status, _, body) = call(&app, "GET", "/api/body-assessments", Some(&cookie), None).await;
    assert_eq!(status, StatusCode::OK, "list assessments: {body}");
    assert!(
        !body["data"]["assessments"].as_array().unwrap().is_empty(),
        "body={body}"
    );

    let (status, _, bytes) = call_raw(
        &app,
        "GET",
        &format!("/api/body-assessments/{assessment_id}/photos/{filename}"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(!bytes.is_empty());

    let (status, _, body) = call(
        &app,
        "DELETE",
        &format!("/api/body-assessments/{assessment_id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "delete assessment: {body}");

    let (status, _, body) = call(
        &app,
        "GET",
        "/api/body-assessments/evidence",
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "evidence: {body}");
}

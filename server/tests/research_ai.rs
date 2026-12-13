mod common;

use axum::http::StatusCode;
use bson::{doc, oid::ObjectId};
use serde_json::{json, Value};
use tower::ServiceExt;

use pt_brain_server::app::AppState;

use common::{
    call, call_raw, call_text, create_ready_summary, long_text, minimal_pdf, register,
    research_env, setup, start_fake_ai, start_fake_research, unique_email, FakeAi,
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
async fn summaries_text_flow_ask_translate_export() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("summary-text")).await;
    let text = long_text();
    let id = create_ready_summary(&app, &cookie, &text).await;

    let (status, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["summary"]["status"], "ready");
    assert!(body["data"]["summary"]["content"]["tldr"]
        .as_str()
        .unwrap_or("")
        .contains("12%"));
    assert_eq!(body["data"]["summary"]["needsReview"], false);
    assert!(
        body["data"]["summary"].get("facts").is_none(),
        "facts khong duoc tra ve"
    );
    assert_eq!(body["data"]["summary"]["sourceKind"], "user_text");

    // Tao lai cung text -> cache hit 200
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(json!({ "text": text })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["cached"], true);

    // Hoi dap thuong
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/ask"),
        Some(&cookie),
        Some(json!({ "question": "Bài này kết luận gì về tăng tải?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert!(!body["data"]["answer"].as_str().unwrap_or("").is_empty());

    // Hoi dap stream
    let (status, _, streamed) = call_text(
        &app,
        "POST",
        &format!("/api/summaries/{id}/ask/stream"),
        Some(&cookie),
        Some(json!({ "question": "Áp dụng thế nào?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "streamed={streamed}");
    assert!(streamed.contains("event: delta"), "streamed={streamed}");
    assert!(streamed.contains("event: done"), "streamed={streamed}");

    // Lich su QA duoc luu (2 luot)
    let (_, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["summary"]["qa"].as_array().unwrap().len(), 2);

    // Dich: lan dau chua co, lan hai cached
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/translate"),
        Some(&cookie),
        Some(Value::Null),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["cached"], false);
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/translate"),
        Some(&cookie),
        Some(Value::Null),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    assert_eq!(body["data"]["cached"], true);

    // Export markdown + pdf + citation
    let (status, _, md) = call_text(
        &app,
        "GET",
        &format!("/api/summaries/{id}/export.md"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert!(md.starts_with("# ") && md.contains("12%"), "md={md}");
    let (status, _, pdf_bytes) = call_raw(
        &app,
        "GET",
        &format!("/api/summaries/{id}/export.pdf"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(&pdf_bytes[..4], b"%PDF");
    let (status, _, bib) = call_text(
        &app,
        "GET",
        &format!("/api/summaries/{id}/citation?format=bibtex"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK, "bib={bib}");
    assert!(bib.contains("@article"), "bib={bib}");

    // Xoa chat
    let (status, _, _) = call(
        &app,
        "DELETE",
        &format!("/api/summaries/{id}/chat"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (_, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["summary"]["qa"].as_array().unwrap().len(), 0);

    // IDOR: user khac khong doc duoc
    let cookie2 = register(&app, &unique_email("summary-other")).await;
    let (status, _, _) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie2),
        None,
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn summaries_doi_paywall_and_resume() {
    let (state, app, database, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("summary-doi")).await;

    // DOI OA -> tom tat tu PMC fulltext
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(json!({ "doi": "10.1000/test.1" })),
    )
    .await;
    assert_eq!(status, StatusCode::ACCEPTED, "body={body}");
    let id = body["data"]["summary"]["_id"].as_str().unwrap().to_string();
    common::wait_ready(&app, &cookie, &id).await;
    let (_, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["summary"]["basedOn"], "fulltext");
    assert_eq!(
        body["data"]["summary"]["sourceKind"],
        "open_access_fulltext"
    );

    // DOI paywall -> 422 FULLTEXT_REQUIRED kem details
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(json!({ "doi": "10.1000/paywall.1" })),
    )
    .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY, "body={body}");
    assert_eq!(body["error"]["code"], "FULLTEXT_REQUIRED");
    assert_eq!(body["error"]["details"]["doi"], "10.1000/paywall.1");

    // Resume: chen summary processing mồ côi + paper, goi resume truc tiep
    let user_id_hex = body.to_string(); // khong dung; lay userId tu /me
    let _ = user_id_hex;
    let (_, _, me_body) = call(&app, "GET", "/api/me", Some(&cookie), None).await;
    let user_id_str = me_body["data"]["user"]["_id"]
        .as_str()
        .or_else(|| me_body["data"]["_id"].as_str())
        .expect("user id tu /me")
        .to_string();
    let user_oid = ObjectId::parse_str(&user_id_str).expect("user oid");
    let paper_id = ObjectId::new();
    let now = pt_brain_server::auth::store::now_dt();
    database
        .collection::<bson::Document>("papers")
        .insert_one(doc! {
            "_id": paper_id,
            "userId": user_oid,
            "title": "Bài resume",
            "authors": ["Nguyễn A"],
            "doi": "10.1000/resume.1",
            "evidenceLevel": 5,
            "source": "manual",
            "createdAt": now,
            "updatedAt": now,
        })
        .await
        .expect("insert paper");
    let summary_id = ObjectId::new();
    database
        .collection::<bson::Document>("summaries")
        .insert_one(doc! {
            "_id": summary_id,
            "userId": user_oid,
            "paperId": paper_id,
            "inputType": "text",
            "basedOn": "fulltext",
            "content": { "metadata": { "title": "Bài resume" }, "tldr": "Đang xử lý...", "mainResults": [] },
            "status": "processing",
            "progress": "Đang trích xuất...",
            "error": "",
            "needsReview": false,
            "sourceText": long_text(),
            "sourceUrl": "",
            "sourceKind": "user_text",
            "pdfHash": "",
            "pdfPages": 0,
            "figureHints": [],
            "tags": [],
            "isFavorite": false,
            "qa": [],
            "model": "",
            "promptVersion": "v4",
            "cacheKey": "text:resume-test:v4",
            "language": "vi",
            "createdAt": now,
            "updatedAt": now,
        })
        .await
        .expect("insert summary processing");
    let (resumed, _failed) =
        pt_brain_server::research::reader::resume_interrupted_summaries(&state)
            .await
            .expect("resume ok");
    assert!(resumed >= 1, "resumed={resumed}");
    common::wait_ready(&app, &cookie, &summary_id.to_hex()).await;
    let (_, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{}", summary_id.to_hex()),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["summary"]["status"], "ready");
}

#[tokio::test]
async fn summaries_apply_gate_and_proposal() {
    let (_state, app, database, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("summary-apply")).await;
    let id = create_ready_summary(&app, &cookie, &long_text()).await;

    // Tao program co ngay/bai khop voi goi y gia lap cua AI
    let (status, _, body) = call(
        &app,
        "POST",
        "/api/programs",
        Some(&cookie),
        Some(json!({
            "name": "Giáo án test",
            "daysPerWeek": 1,
            "days": [{ "name": "Ngày 1", "exercises": [{ "name": "Bench press", "muscleGroup": "chest", "sets": 3, "repRange": { "min": 8, "max": 12 }, "targetRir": 2, "restSec": 120 }] }],
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "body={body}");
    let program_id = body["data"]["program"]["_id"].as_str().unwrap().to_string();

    // Tamper: chua qua kiem chung -> apply bi chan 409
    let oid = ObjectId::parse_str(&id).unwrap();
    database
        .collection::<bson::Document>("summaries")
        .update_one(
            doc! { "_id": oid },
            doc! { "$set": { "needsReview": true, "reviewedAt": bson::Bson::Null } },
        )
        .await
        .expect("tamper needsReview");
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/apply-to-plan"),
        Some(&cookie),
        Some(json!({ "programId": program_id })),
    )
    .await;
    assert_eq!(status, StatusCode::CONFLICT, "body={body}");
    assert_eq!(body["error"]["code"], "SUMMARY_NEEDS_REVIEW");

    // Danh dau da doi chieu -> apply duoc, proposal hop le
    let (status, _, _) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/review"),
        Some(&cookie),
        Some(Value::Null),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/apply-to-plan"),
        Some(&cookie),
        Some(json!({ "programId": program_id })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");
    let changes = body["data"]["proposal"]["changes"]
        .as_array()
        .expect("changes");
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["field"], "sets");
    assert_eq!(changes[0]["after"], 4);
    assert_eq!(changes[0]["before"], 3);
}

#[tokio::test]
async fn summaries_pdf_upload_and_source_range() {
    let (_state, app, _db, _fake) = setup_with_fakes(&[]).await;
    let cookie = register(&app, &unique_email("summary-pdf")).await;
    let pdf_text = "Nghiên cứu về tăng tải dần cho người tập lâu năm. ".repeat(30);
    let pdf_bytes = minimal_pdf(&pdf_text);
    // Build multipart chuan truc tiep: helper cua common thieu dau ngoac kem
    // sau name/filename nen server khong nhan duoc truong file.
    let boundary = "----ptbrain-test-boundary-manual";
    let mut mp: Vec<u8> = Vec::new();
    mp.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"paper.pdf\"\r\nContent-Type: application/pdf\r\n\r\n"
        )
        .as_bytes(),
    );
    mp.extend_from_slice(&pdf_bytes);
    mp.extend_from_slice(
        format!(
            "\r\n--{boundary}\r\nContent-Disposition: form-data; name=\"title\"\r\n\r\nPaper upload\r\n--{boundary}--\r\n"
        )
        .as_bytes(),
    );
    let (status, _, raw) = call_raw(
        &app,
        "POST",
        "/api/summaries",
        Some(&cookie),
        Some(axum::body::Body::from(mp)),
        Some(&format!("multipart/form-data; boundary={boundary}")),
    )
    .await;
    let body: Value = serde_json::from_slice(&raw).unwrap_or(Value::Null);
    assert_eq!(status, StatusCode::ACCEPTED, "body={body}");
    let id = body["data"]["summary"]["_id"].as_str().unwrap().to_string();
    common::wait_ready(&app, &cookie, &id).await;
    let (_, _, body) = call(
        &app,
        "GET",
        &format!("/api/summaries/{id}"),
        Some(&cookie),
        None,
    )
    .await;
    assert_eq!(body["data"]["summary"]["sourceKind"], "user_pdf");
    assert!(!body["data"]["summary"]["pdfHash"]
        .as_str()
        .unwrap_or("")
        .is_empty());

    // Tuan tu toan bo PDF
    let (status, _, bytes) = call_raw(
        &app,
        "GET",
        &format!("/api/summaries/{id}/source.pdf"),
        Some(&cookie),
        None,
        None,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(&bytes[..4], b"%PDF");

    // Range request
    let req = axum::http::Request::builder()
        .method("GET")
        .uri(format!("/api/summaries/{id}/source.pdf"))
        .header("x-requested-with", "XMLHttpRequest")
        .header("cookie", cookie.clone())
        .header("range", "bytes=0-99")
        .body(axum::body::Body::empty())
        .expect("build range request");
    let res = app.clone().oneshot(req).await.expect("oneshot range");
    assert_eq!(res.status(), StatusCode::PARTIAL_CONTENT);
    let range_header = res
        .headers()
        .get("content-range")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    assert!(
        range_header.starts_with("bytes 0-99/"),
        "content-range={range_header}"
    );
    let range_bytes = axum::body::to_bytes(res.into_body(), usize::MAX)
        .await
        .expect("range body");
    assert_eq!(range_bytes.len(), 100);
}

#[tokio::test]
async fn summaries_quota_blocks_before_ai() {
    let (_state, app, _db, fake) = setup_with_fakes(&[("AI_DAILY_LIMIT_PER_USER", "1")]).await;
    let cookie = register(&app, &unique_email("summary-quota")).await;
    let id = create_ready_summary(&app, &cookie, &long_text()).await;
    let before = fake.counter.load(std::sync::atomic::Ordering::SeqCst);

    // Lan ask dau: qua quota chua bi dung (ask rieng) -> thanh cong
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/ask"),
        Some(&cookie),
        Some(json!({ "question": "Câu hỏi một?" })),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "body={body}");

    // Lan hai: cham quota ask=1 -> 429 va khong goi them AI
    let midway = fake.counter.load(std::sync::atomic::Ordering::SeqCst);
    assert!(midway > before);
    let (status, _, body) = call(
        &app,
        "POST",
        &format!("/api/summaries/{id}/ask"),
        Some(&cookie),
        Some(json!({ "question": "Câu hỏi hai?" })),
    )
    .await;
    assert_eq!(status, StatusCode::TOO_MANY_REQUESTS, "body={body}");
    assert_eq!(body["error"]["code"], "AI_QUOTA_EXCEEDED");
    assert_eq!(
        fake.counter.load(std::sync::atomic::Ordering::SeqCst),
        midway
    );
}

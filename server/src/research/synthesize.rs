//! Tong hop tu cac ban tom tat toan van (port synthesize.js cu).

use axum::http::StatusCode;
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, ChatOptions, Usage},
        jsonx, quota,
    },
    app::AppState,
    auth::service::db,
    error::AppError,
};

use super::doc::{papers_coll, summaries_coll};
use super::verifier::find_ungrounded_numbers;

const MAX_PAPERS: usize = 8;

fn compact(value: &Value, key: &str, max_chars: usize) -> String {
    jsonx::truncate_chars(jsonx::get_str(value, key), max_chars)
}

fn compact_text(text: &str, max_chars: usize) -> String {
    jsonx::truncate_chars(text, max_chars)
}

pub fn build_fulltext_synthesis_payload(
    summaries: &[super::doc::SummaryDoc],
    papers: &[super::doc::PaperDoc],
) -> Vec<Value> {
    let mut payload: Vec<Value> = Vec::new();
    for summary in summaries.iter().take(MAX_PAPERS) {
        let paper = papers.iter().find(|p| p.id == summary.paper_id);
        if paper.map(|p| p.is_retracted).unwrap_or(false) {
            continue;
        }
        let content = &summary.content;
        let metadata = content.get("metadata").cloned().unwrap_or(Value::Null);
        let title = paper
            .map(|p| p.title.clone())
            .filter(|t| !t.trim().is_empty())
            .unwrap_or_else(|| jsonx::get_str(&metadata, "title").to_string());
        let authors: Vec<String> = paper
            .map(|p| p.authors.clone())
            .filter(|a| !a.is_empty())
            .unwrap_or_else(|| jsonx::str_array(metadata.get("authors")))
            .into_iter()
            .take(3)
            .collect();
        let main_results: Vec<Value> = content
            .get("mainResults")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .take(5)
                    .map(|item| {
                        json!({
                            "finding": compact_text(jsonx::get_str(item, "finding"), 420),
                            "numbers": compact_text(jsonx::get_str(item, "numbers"), 220),
                            "certainty": item.pointer("/certainty/rating").and_then(|v| v.as_str()).unwrap_or(""),
                        })
                    })
                    .collect()
            })
            .unwrap_or_default();
        let limitations: Vec<String> = {
            let structured = jsonx::str_array(content.pointer("/limitationsStructured/ai"));
            let plain = jsonx::str_array(content.get("limitations"));
            let chosen = if !structured.is_empty() {
                structured
            } else {
                plain
            };
            chosen
                .into_iter()
                .take(5)
                .map(|s| compact_text(&s, 320))
                .collect()
        };
        payload.push(json!({
            "id": payload.len() + 1,
            "summaryId": summary.id.to_hex(),
            "title": if title.trim().is_empty() { "Không rõ tiêu đề".to_string() } else { title },
            "authors": authors,
            "year": paper.and_then(|p| p.year).unwrap_or_else(|| jsonx::get_i64(&metadata, "year")),
            "journal": paper.map(|p| p.journal.clone()).filter(|j| !j.trim().is_empty()).unwrap_or_else(|| jsonx::get_str(&metadata, "journal").to_string()),
            "studyType": compact(content, "studyType", 160),
            "tldr": compact(content, "tldr", 900),
            "mainResults": main_results,
            "conclusion": compact_text(
                content.pointer("/conclusion/summary").and_then(|v| v.as_str()).unwrap_or_else(|| jsonx::get_str(content, "authorsConclusion")),
                900,
            ),
            "practicalTakeaways": jsonx::str_array(content.get("practicalTakeaways"))
                .into_iter().take(5).map(|s| compact_text(&s, 320)).collect::<Vec<_>>(),
            "limitations": limitations,
            "application": jsonx::str_array(content.pointer("/application/supported"))
                .into_iter().take(5).map(|s| compact_text(&s, 320)).collect::<Vec<_>>(),
        }));
    }
    payload
}

pub fn verify_synthesis_answer(answer: &str, payload: &[Value]) -> (bool, Vec<String>) {
    let mut issues: Vec<String> = Vec::new();
    let valid_ids: Vec<i64> = payload.iter().map(|p| jsonx::get_i64(p, "id")).collect();
    let mut cited: Vec<i64> = Vec::new();
    let chars: Vec<char> = answer.chars().collect();
    let mut i = 0usize;
    while i < chars.len() {
        if chars[i] == '[' {
            let mut j = i + 1;
            let mut num = String::new();
            while j < chars.len() && chars[j].is_ascii_digit() {
                num.push(chars[j]);
                j += 1;
            }
            if !num.is_empty() && j < chars.len() && chars[j] == ']' {
                if let Ok(n) = num.parse::<i64>() {
                    if !cited.contains(&n) {
                        cited.push(n);
                    }
                }
                i = j;
            }
        }
        i += 1;
    }
    for id in &cited {
        if !valid_ids.contains(id) {
            issues.push(format!(
                "Trích dẫn [{id}] không nằm trong danh sách {} nguồn đã cấp.",
                payload.len()
            ));
        }
    }
    let unsupported = find_ungrounded_numbers(
        answer,
        &[serde_json::to_string(payload).unwrap_or_default()],
    );
    if !unsupported.is_empty() {
        issues.push(format!(
            "Số liệu không có trong các bản tóm tắt: {}.",
            unsupported
                .iter()
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join(", ")
        ));
    }
    (issues.is_empty(), issues)
}

const SYNTHESIS_SYSTEM: &str = "Bạn tổng hợp bằng chứng khoa học cho huấn luyện viên, bằng tiếng Việt.\n- CHỈ dùng thông tin trong các bản tóm tắt toàn văn được cung cấp.\n- Trích dẫn bằng số thứ tự trong ngoặc vuông, ví dụ [1], [2].\n- Nêu rõ chỗ các bài mâu thuẫn, khác population/liều/volume/thời gian, hoặc bằng chứng còn yếu.\n- Không thêm bài báo ngoài danh sách, không bịa số liệu.\n- Trả lời 4-8 câu hoặc gạch đầu dòng, kết thúc bằng 1 câu về mức độ chắc chắn.\n- Không đưa lời khuyên y tế cá nhân.";

pub async fn synthesize_from_fulltext(
    state: &AppState,
    user_id: ObjectId,
    question: &str,
    summary_ids: &[String],
) -> Result<Value, AppError> {
    let database = db(state)?;
    let mut summaries: Vec<super::doc::SummaryDoc> = Vec::new();
    let mut ordered: Vec<super::doc::SummaryDoc> = Vec::new();
    for id_str in summary_ids {
        if let Ok(oid) = ObjectId::parse_str(id_str) {
            if let Ok(Some(doc)) = summaries_coll(&database)
                .find_one(doc! {
                    "_id": oid,
                    "userId": user_id,
                    "status": "ready",
                    "basedOn": "fulltext",
                })
                .await
            {
                summaries.push(doc);
            }
        }
    }
    for id_str in summary_ids {
        if let Some(doc) = summaries.iter().find(|d| &d.id.to_hex() == id_str) {
            ordered.push(doc.clone());
        }
    }
    if ordered.is_empty() {
        return Err(AppError::coded(
            StatusCode::UNPROCESSABLE_ENTITY,
            "NO_FULLTEXT_SUMMARIES",
            "Chưa có bản tóm tắt nào từ toàn văn để tổng hợp. Hãy đọc/tóm tắt ít nhất một bài OA hoặc PDF trước.",
        ));
    }
    let paper_ids: Vec<ObjectId> = ordered.iter().map(|s| s.paper_id).collect();
    let mut papers_cursor = papers_coll(&database)
        .find(doc! { "_id": { "$in": paper_ids }, "userId": user_id })
        .await?;
    let mut papers: Vec<super::doc::PaperDoc> = Vec::new();
    while let Some(item) = papers_cursor.next().await {
        papers.push(item?);
    }
    let payload = build_fulltext_synthesis_payload(&ordered, &papers);
    if payload.is_empty() {
        return Err(AppError::coded(
            StatusCode::UNPROCESSABLE_ENTITY,
            "RETRACTED_EXCLUDED",
            "Các bài đã chọn đều đã rút (retracted) nên không dùng để tổng hợp.",
        ));
    }
    quota::assert_quota(state, user_id, "synthesize").await?;
    let build_messages = |issues: &[String], previous: &str| -> Value {
        let mut messages: Vec<Value> = vec![
            json!({ "role": "system", "content": SYNTHESIS_SYSTEM }),
            json!({
                "role": "user",
                "content": format!(
                    "CÂU HỎI: {question}\n\nCÁC BẢN TÓM TẮT TOÀN VĂN:\n{}",
                    serde_json::to_string(&payload).unwrap_or_default()
                ),
            }),
        ];
        if !previous.is_empty() {
            messages.push(json!({ "role": "assistant", "content": previous }));
            messages.push(json!({
                "role": "user",
                "content": format!(
                    "Bản nháp trên chưa đạt kiểm chứng:\n- {}\nHãy viết lại: chỉ dùng thông tin trong CÁC BẢN TÓM TẮT TOÀN VĂN, trích dẫn đúng các [id] đã cấp và giữ nguyên số liệu có trong payload.",
                    issues.join("\n- ")
                ),
            }));
        }
        Value::Array(messages)
    };
    let mut usage = Usage::default();
    let mut model = String::new();
    let mut answer = String::new();
    let mut repairs: i64 = 0;
    let mut passed: bool;
    let mut issues = verify_synthesis_answer("", &payload).1;
    loop {
        let opts = ChatOptions {
            temperature: 0.2,
            max_tokens: 2200,
            timeout_ms: Some(180000),
            ..Default::default()
        };
        let previous = if repairs > 0 {
            answer.clone()
        } else {
            String::new()
        };
        let response = match chat_completion(state, build_messages(&issues, &previous), &opts).await
        {
            Ok(r) => r,
            Err(error) => {
                if repairs == 0 && answer.is_empty() {
                    return Err(error);
                }
                issues.push(format!("Không sửa được tự động: {}", error.message()));
                passed = false;
                break;
            }
        };
        usage.add(&response.usage);
        if !response.model.is_empty() {
            model = response.model.clone();
        }
        answer = response.text.trim().to_string();
        let (p, iss) = verify_synthesis_answer(&answer, &payload);
        passed = p;
        issues = iss;
        if passed || repairs >= 1 {
            break;
        }
        repairs += 1;
    }
    quota::record_call(state, user_id, "synthesize", &usage).await?;
    Ok(json!({
        "answer": answer,
        "papers": payload.iter().map(|paper| json!({
            "id": jsonx::get_i64(paper, "id"),
            "summaryId": jsonx::get_str(paper, "summaryId"),
            "title": jsonx::get_str(paper, "title"),
            "year": jsonx::get_i64(paper, "year"),
        })).collect::<Vec<_>>(),
        "usage": usage.to_value(),
        "model": model,
        "verification": { "passed": passed, "issues": issues, "rounds": repairs },
    }))
}

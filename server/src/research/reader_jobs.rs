//! Khoa job tom tat + chay nen + resume sau restart (tach tu reader.rs).

use std::time::Duration;

use bson::{doc, oid::ObjectId, DateTime};
use futures_util::StreamExt;
use serde_json::Value;
use tokio::sync::mpsc;

use crate::{
    ai::quota,
    app::AppState,
    auth::{service::db, store::now_dt},
    error::AppError,
};

use super::doc::{
    find_paper_by_id, oa_verifications_coll, papers_coll, summaries_coll, summary_locks_coll,
    SummaryDoc, PROMPT_VERSION,
};
use super::pipeline::summarize_3steps;
use super::reader::ResolvedInput;
use super::reader::{SUMMARY_JOB_TIMEOUT_SEC, SUMMARY_LOCK_TTL_MS};
use super::reader_resolve::resolved_from_stored;

fn lock_expiry(now: DateTime) -> DateTime {
    DateTime::from_millis(now.timestamp_millis() + SUMMARY_LOCK_TTL_MS)
}

pub(super) async fn acquire_summary_lock(
    state: &AppState,
    user_id: ObjectId,
    cache_key: &str,
) -> Result<Option<String>, AppError> {
    if cache_key.is_empty() {
        return Ok(None);
    }
    let owner = uuid::Uuid::new_v4().to_string();
    let now = now_dt();
    let expires = lock_expiry(now);
    let result = summary_locks_coll(&db(state)?)
        .update_one(
            doc! { "userId": user_id, "cacheKey": cache_key, "expiresAt": { "$lte": now } },
            doc! {
                "$set": { "expiresAt": expires, "updatedAt": now, "owner": owner.clone() },
                "$setOnInsert": { "createdAt": now },
            },
        )
        .upsert(true)
        .await;
    match result {
        Ok(update) => {
            if update.upserted_id.is_some() || update.modified_count == 1 {
                Ok(Some(owner))
            } else {
                Ok(None)
            }
        }
        Err(error) => {
            if format!("{error}").contains("E11000") {
                Ok(None)
            } else {
                Err(error.into())
            }
        }
    }
}

pub(super) async fn release_summary_lock(
    state: &AppState,
    user_id: ObjectId,
    cache_key: &str,
    owner: Option<&str>,
) {
    if cache_key.is_empty() {
        return;
    }
    let mut filter = doc! { "userId": user_id, "cacheKey": cache_key };
    if let Some(owner) = owner {
        filter.insert("owner", owner.to_string());
    }
    let _ = summary_locks_coll(&db(state).expect("db"))
        .delete_one(filter)
        .await;
}

async fn refresh_summary_lock(state: &AppState, user_id: ObjectId, cache_key: &str, owner: &str) {
    if cache_key.is_empty() || owner.is_empty() {
        return;
    }
    let now = now_dt();
    let _ = summary_locks_coll(&db(state).expect("db"))
        .update_one(
            doc! { "userId": user_id, "cacheKey": cache_key, "owner": owner },
            doc! { "$set": { "expiresAt": lock_expiry(now), "updatedAt": now } },
        )
        .await;
}

async fn clear_all_summary_locks(state: &AppState) {
    if let Ok(database) = db(state) {
        let _ = summary_locks_coll(&database)
            .delete_many(doc! { "expiresAt": { "$lte": now_dt() } })
            .await;
    }
}

pub(super) async fn release_summary_locks(state: &AppState, pairs: &[(ObjectId, String)]) {
    let or_conditions: Vec<Value> = pairs
        .iter()
        .filter(|(_, key)| !key.is_empty())
        .map(|(user_id, key)| bson_to_json(doc! { "userId": *user_id, "cacheKey": key.clone() }))
        .collect();
    if or_conditions.is_empty() {
        return;
    }
    let or_docs: Vec<bson::Document> = pairs
        .iter()
        .filter(|(_, key)| !key.is_empty())
        .map(|(user_id, key)| doc! { "userId": *user_id, "cacheKey": key.clone() })
        .collect();
    let _ = summary_locks_coll(&db(state).expect("db"))
        .delete_many(doc! { "$or": or_docs })
        .await;
}

fn bson_to_json(_value: bson::Document) -> Value {
    Value::Null
}

struct AbortOnDrop(tokio::task::AbortHandle);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn spawn_summary_job(
    state: AppState,
    summary_id: ObjectId,
    paper_id: ObjectId,
    user_id: ObjectId,
    resolved: ResolvedInput,
    cache_key: String,
    lock_owner: Option<String>,
    precomputed_facts: Option<Value>,
) {
    tokio::spawn(async move {
        let (progress_tx, mut progress_rx) = mpsc::channel::<String>(32);
        let drain_state = state.clone();
        let drain = tokio::spawn(async move {
            while let Some(message) = progress_rx.recv().await {
                if let Ok(database) = db(&drain_state) {
                    let _ = summaries_coll(&database)
                        .update_one(
                            doc! { "_id": summary_id, "status": "processing" },
                            doc! { "$set": { "progress": message, "updatedAt": now_dt() } },
                        )
                        .await;
                }
            }
        });
        let heartbeat_state = state.clone();
        let heartbeat_key = cache_key.clone();
        let heartbeat_owner = lock_owner.clone().unwrap_or_default();
        let heartbeat = tokio::spawn(async move {
            loop {
                tokio::time::sleep(Duration::from_secs(30)).await;
                refresh_summary_lock(&heartbeat_state, user_id, &heartbeat_key, &heartbeat_owner)
                    .await;
                if let Ok(database) = db(&heartbeat_state) {
                    let _ = summaries_coll(&database)
                        .update_one(
                            doc! { "_id": summary_id, "status": "processing" },
                            doc! { "$set": { "updatedAt": now_dt() } },
                        )
                        .await;
                }
            }
        });
        let _heartbeat_guard = AbortOnDrop(heartbeat.abort_handle());
        let pipeline = summarize_3steps(
            &state,
            &resolved.paper,
            &resolved.text,
            &resolved.based_on,
            &resolved.figure_hints,
            precomputed_facts,
            Some(progress_tx.clone()),
        );
        let outcome =
            tokio::time::timeout(Duration::from_secs(SUMMARY_JOB_TIMEOUT_SEC), pipeline).await;
        drop(progress_tx);
        match outcome {
            Ok(Ok(result)) => {
                // Bo sung metadata con thieu cho Paper tu metadata AI trich.
                if let Ok(database) = db(&state) {
                    let mut update = doc! {};
                    let metadata = result
                        .content
                        .get("metadata")
                        .cloned()
                        .unwrap_or(Value::Null);
                    let current = find_paper_by_id(&database, paper_id).await.ok().flatten();
                    if let Some(current_paper) = current {
                        let title_missing = current_paper.title.trim().is_empty()
                            || ["chưa có tiêu đề", "không rõ", "unknown"]
                                .iter()
                                .any(|m| current_paper.title.trim().to_lowercase().contains(m));
                        let ai_title = jsonx_get_str(&metadata, "title");
                        if title_missing
                            && !ai_title.trim().is_empty()
                            && !ai_title.trim().eq_ignore_ascii_case("không rõ")
                            && !ai_title.trim().eq_ignore_ascii_case("unknown")
                        {
                            update.insert("title", ai_title);
                        }
                        if current_paper.journal.trim().is_empty() {
                            let v = jsonx_get_str(&metadata, "journal");
                            if !v.trim().is_empty() {
                                update.insert("journal", v);
                            }
                        }
                        if current_paper.year.is_none() {
                            let y = metadata.get("year").and_then(|v| v.as_i64()).unwrap_or(0);
                            if y != 0 {
                                update.insert("year", y);
                            }
                        }
                        if current_paper.volume.trim().is_empty() {
                            let v = jsonx_get_str(&metadata, "volume");
                            if !v.trim().is_empty() {
                                update.insert("volume", v);
                            }
                        }
                        if current_paper.issue.trim().is_empty() {
                            let v = jsonx_get_str(&metadata, "issue");
                            if !v.trim().is_empty() {
                                update.insert("issue", v);
                            }
                        }
                        if current_paper.pages.trim().is_empty() {
                            let v = jsonx_get_str(&metadata, "pages");
                            if !v.trim().is_empty() {
                                update.insert("pages", v);
                            }
                        }
                        if current_paper.doi.trim().is_empty() {
                            let v = jsonx_get_str(&metadata, "doi");
                            if !v.trim().is_empty() {
                                update.insert("doi", v.to_lowercase());
                            }
                        }
                    }
                    if !update.is_empty() {
                        let _ = papers_coll(&database)
                            .update_one(doc! { "_id": paper_id }, doc! { "$set": update })
                            .await;
                    }
                    let needs_review = result
                        .content
                        .pointer("/verification/passed")
                        .and_then(|v| v.as_bool())
                        == Some(false);
                    let _ = summaries_coll(&database)
                        .update_one(
                            doc! { "_id": summary_id },
                            doc! { "$set": {
                                "content": bson::to_bson(&result.content).unwrap_or(bson::Bson::Null),
                                "facts": bson::to_bson(&result.facts).unwrap_or(bson::Bson::Null),
                                "model": result.model.clone(),
                                "promptVersion": PROMPT_VERSION,
                                "needsReview": needs_review,
                                "reviewedAt": bson::Bson::Null,
                                "status": "ready",
                                "progress": "",
                                "error": "",
                                "updatedAt": now_dt(),
                            }},
                        )
                        .await;
                }
                let _ = quota::record_call(&state, user_id, "summarize", &result.usage).await;
            }
            Ok(Err(error)) => {
                tracing::warn!(error = %error.message(), "Job tóm tắt thất bại");
                let _ = quota::record_call(
                    &state,
                    user_id,
                    "summarize",
                    &crate::ai::client::Usage::default(),
                )
                .await;
                mark_summary_failed(&state, summary_id, &error.message()).await;
            }
            Err(_) => {
                let _ = quota::record_call(
                    &state,
                    user_id,
                    "summarize",
                    &crate::ai::client::Usage::default(),
                )
                .await;
                mark_summary_failed(
                    &state,
                    summary_id,
                    "Tóm tắt quá thời gian cho phép (30 phút). Bấm \"Thử lại\" để chạy lại.",
                )
                .await;
            }
        }
        heartbeat.abort();
        let _ = drain.await;
        release_summary_lock(&state, user_id, &cache_key, lock_owner.as_deref()).await;
    });
}

fn jsonx_get_str(v: &Value, key: &str) -> String {
    v.get(key)
        .and_then(|x| x.as_str())
        .unwrap_or("")
        .to_string()
}

async fn mark_summary_failed(state: &AppState, summary_id: ObjectId, message: &str) {
    if let Ok(database) = db(state) {
        let short: String = message.chars().take(500).collect();
        let _ = summaries_coll(&database)
            .update_one(
                doc! { "_id": summary_id },
                doc! { "$set": { "status": "failed", "progress": "", "error": short, "updatedAt": now_dt() } },
            )
            .await;
    }
}

pub(super) async fn find_latest_summary(
    state: &AppState,
    user_id: ObjectId,
    cache_key: &str,
) -> Result<Option<SummaryDoc>, AppError> {
    let mut cursor = summaries_coll(&db(state)?)
        .find(doc! { "userId": user_id, "cacheKey": cache_key })
        .sort(doc! { "createdAt": -1 })
        .limit(1)
        .await?;
    match cursor.next().await {
        Some(Ok(doc)) => Ok(Some(doc)),
        Some(Err(e)) => Err(AppError::from(e)),
        None => Ok(None),
    }
}

pub async fn resume_interrupted_summaries(state: &AppState) -> Result<(usize, usize), AppError> {
    clear_all_summary_locks(state).await;
    let database = db(state)?;
    let mut cursor = summaries_coll(&database)
        .find(doc! { "status": "processing" })
        .sort(doc! { "updatedAt": 1 })
        .await?;
    let mut processing: Vec<SummaryDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        processing.push(item?);
    }
    let (selected, overflow) = processing.split_at(processing.len().min(5));
    let mut failed = 0usize;
    if !overflow.is_empty() {
        let ids: Vec<ObjectId> = overflow.iter().map(|s| s.id).collect();
        let _ = summaries_coll(&database)
            .update_many(
                doc! { "_id": { "$in": ids } },
                doc! { "$set": {
                    "status": "failed",
                    "progress": "",
                    "error": "Có quá nhiều job bị gián đoạn khi khởi động lại. Bấm \"Thử lại\" cho các job cần thiết.",
                    "updatedAt": now_dt(),
                }},
            )
            .await;
        let pairs: Vec<(ObjectId, String)> = overflow
            .iter()
            .map(|s| (s.user_id, s.cache_key.clone().unwrap_or_default()))
            .collect();
        release_summary_locks(state, &pairs).await;
        failed += overflow.len();
    }
    let mut resumed = 0usize;
    for summary in selected {
        let key = summary.cache_key.clone().unwrap_or_default();
        if summary.based_on != "fulltext" {
            let _ = summaries_coll(&database)
                .update_one(
                    doc! { "_id": summary.id },
                    doc! { "$set": {
                        "status": "failed",
                        "progress": "",
                        "error": "Bản cũ chỉ dựa trên abstract. Chính sách mới yêu cầu toàn văn — hãy tải PDF hoặc mở link OA.",
                        "updatedAt": now_dt(),
                    }},
                )
                .await;
            failed += 1;
            continue;
        }
        let paper = find_paper_by_id(&database, summary.paper_id)
            .await
            .ok()
            .flatten();
        let (Some(paper_doc), false) = (paper.as_ref(), summary.source_text.trim().is_empty())
        else {
            let _ = summaries_coll(&database)
                .update_one(
                    doc! { "_id": summary.id },
                    doc! { "$set": {
                        "status": "failed",
                        "progress": "",
                        "error": "Không thể khôi phục job sau khởi động lại vì thiếu nội dung nguồn. Hãy tải lại PDF/link.",
                        "updatedAt": now_dt(),
                    }},
                )
                .await;
            failed += 1;
            continue;
        };
        let lock_owner: Option<String> = if key.is_empty() {
            None
        } else {
            acquire_summary_lock(state, summary.user_id, &key)
                .await
                .unwrap_or(None)
        };
        if !key.is_empty() && lock_owner.is_none() {
            continue;
        }
        let _ = summaries_coll(&database)
            .update_one(
                doc! { "_id": summary.id, "status": "processing" },
                doc! { "$set": {
                    "progress": "Đang khôi phục sau khởi động lại...",
                    "needsReview": false,
                    "reviewedAt": bson::Bson::Null,
                    "updatedAt": now_dt(),
                }},
            )
            .await;
        let stored = resolved_from_stored(summary, paper_doc);
        let facts = if summary.prompt_version == PROMPT_VERSION {
            summary.facts.clone()
        } else {
            None
        };
        spawn_summary_job(
            state.clone(),
            summary.id,
            paper_doc.id,
            summary.user_id,
            stored,
            key.clone(),
            lock_owner,
            facts,
        );
        resumed += 1;
    }
    let _ = oa_verifications_coll(&database);
    Ok((resumed, failed))
}

//! Quan tri tom tat: het han job, QA, xoa ban ghi (tach tu reader.rs).

use bson::{doc, oid::ObjectId, DateTime};
use futures_util::StreamExt;

use crate::{
    app::AppState,
    auth::{service::db, store::now_dt},
    error::AppError,
};

use super::doc::{summaries_coll, SummaryDoc};
use super::reader::{STALE_ERROR, STALE_PROCESSING_MS};
use super::reader_jobs::release_summary_locks;

pub async fn expire_stale_summaries_for_user(
    state: &AppState,
    user_id: ObjectId,
) -> Result<i64, AppError> {
    let cutoff = DateTime::from_millis(now_dt().timestamp_millis() - STALE_PROCESSING_MS);
    let mut cursor = summaries_coll(&db(state)?)
        .find(doc! {
            "userId": user_id,
            "status": "processing",
            "updatedAt": { "$lt": cutoff },
        })
        .await?;
    let mut stale: Vec<SummaryDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        stale.push(item?);
    }
    if stale.is_empty() {
        return Ok(0);
    }
    let ids: Vec<ObjectId> = stale.iter().map(|s| s.id).collect();
    summaries_coll(&db(state)?)
        .update_many(
            doc! { "_id": { "$in": ids }, "status": "processing" },
            doc! { "$set": {
                "status": "failed",
                "progress": "",
                "error": STALE_ERROR,
                "updatedAt": now_dt(),
            }},
        )
        .await?;
    let pairs: Vec<(ObjectId, String)> = stale
        .iter()
        .map(|s| (user_id, s.cache_key.clone().unwrap_or_default()))
        .collect();
    release_summary_locks(state, &pairs).await;
    Ok(stale.len() as i64)
}

pub async fn append_qa(
    state: &AppState,
    user_id: ObjectId,
    id: ObjectId,
    question: &str,
    answer: &str,
) -> Result<(), AppError> {
    let mut each_doc = doc! {};
    each_doc.insert("question", question.to_string());
    each_doc.insert("answer", answer.to_string());
    each_doc.insert("createdAt", now_dt());
    let mut qa_doc = doc! {};
    qa_doc.insert("$each", vec![each_doc]);
    qa_doc.insert("$slice", -20);
    let mut push_doc = doc! {};
    push_doc.insert("qa", qa_doc);
    let mut update = doc! {};
    update.insert("$push", push_doc);
    summaries_coll(&db(state)?)
        .update_one(doc! { "_id": id, "userId": user_id }, update)
        .await?;
    Ok(())
}

pub async fn clear_qa(state: &AppState, user_id: ObjectId, id_str: &str) -> Result<(), AppError> {
    let oid = super::doc::parse_summary_id(id_str)?;
    let result = summaries_coll(&db(state)?)
        .update_one(
            doc! { "_id": oid, "userId": user_id },
            doc! { "$set": { "qa": [] } },
        )
        .await?;
    if result.matched_count == 0 {
        return Err(AppError::not_found("Không tìm thấy bản tóm tắt"));
    }
    Ok(())
}

pub async fn remove_orphan_pdfs(state: &AppState, hashes: &[String]) {
    let mut unique: Vec<String> = Vec::new();
    for hash in hashes {
        if !hash.trim().is_empty() && !unique.contains(hash) {
            unique.push(hash.clone());
        }
    }
    for hash in unique {
        let remaining = summaries_coll(&db(state).expect("db"))
            .count_documents(doc! { "pdfHash": hash.clone() })
            .await
            .unwrap_or(0);
        if remaining == 0 {
            super::pdf::remove_pdf_file(state, &hash).await;
        }
    }
}

pub async fn delete_abstract_only_summaries(
    state: &AppState,
    user_id: ObjectId,
) -> Result<i64, AppError> {
    let mut cursor = summaries_coll(&db(state)?)
        .find(doc! { "userId": user_id, "basedOn": "abstract_only" })
        .await?;
    let mut docs: Vec<SummaryDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        docs.push(item?);
    }
    if docs.is_empty() {
        return Ok(0);
    }
    let hashes: Vec<String> = docs.iter().map(|d| d.pdf_hash.clone()).collect();
    let ids: Vec<ObjectId> = docs.iter().map(|d| d.id).collect();
    summaries_coll(&db(state)?)
        .delete_many(doc! { "_id": { "$in": ids }, "userId": user_id, "basedOn": "abstract_only" })
        .await?;
    remove_orphan_pdfs(state, &hashes).await;
    Ok(docs.len() as i64)
}

pub async fn delete_summary_for_user(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(), AppError> {
    let oid = super::doc::parse_summary_id(id_str)?;
    let deleted = summaries_coll(&db(state)?)
        .find_one_and_delete(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
    if !deleted.pdf_hash.trim().is_empty() {
        remove_orphan_pdfs(state, std::slice::from_ref(&deleted.pdf_hash)).await;
    }
    Ok(())
}

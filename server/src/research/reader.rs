//! Dich vu tom tat: resolve nguon -> cache -> khoa job -> chay AI nen (port services/research/reader.js cu).

use std::time::Duration;

use bson::{doc, oid::ObjectId};
use serde_json::json;

use crate::{
    ai::quota,
    app::AppState,
    auth::{
        service::db,
        store::{now_dt, UserDoc},
    },
    error::AppError,
};

use super::access::fulltext_required_error;
use super::text::looks_like_binary_garbage;
use super::doc::{
    find_paper_by_id, paper_doc_from_meta, papers_coll, summaries_coll, FigureHintDoc, PaperDoc,
    PaperMeta, SummaryDoc, PROMPT_VERSION,
};
use super::metadata::ResolvedWork;
use super::pdf::{extract_figure_hints, sha256_hex, ParsedPdf};
pub use super::reader_jobs::resume_interrupted_summaries;
use super::reader_jobs::{
    acquire_summary_lock, find_latest_summary, release_summary_lock, spawn_summary_job,
};
use super::reader_resolve::resolve_input;

pub(super) const MANUAL_FULLTEXT_MIN_CHARS: usize = 5000;
const FULLTEXT_MIN_CHARS: usize = 500;
pub(super) const STALE_PROCESSING_MS: i64 = 3 * 60 * 1000;
pub(super) const SUMMARY_JOB_TIMEOUT_SEC: u64 = 30 * 60;
pub(super) const SUMMARY_LOCK_TTL_MS: i64 = 7 * 60 * 1000;
pub(super) const STALE_ERROR: &str = "Job tóm tắt bị gián đoạn (server khởi động lại hoặc quá thời gian). Bấm \"Thử lại\" để chạy lại.";

#[derive(Debug, Clone)]
pub enum CreateInput {
    Pdf {
        title: Option<String>,
        parsed: ParsedPdf,
        bytes: Vec<u8>,
    },
    Doi {
        doi: String,
        title: Option<String>,
    },
    Url {
        url: String,
        title: Option<String>,
    },
    Text {
        text: String,
        title: Option<String>,
    },
}

#[derive(Debug, Clone)]
pub struct ResolvedInput {
    pub paper: PaperMeta,
    pub text: String,
    pub based_on: String,
    pub source_kind: String,
    pub source_url: String,
    pub pdf_hash: String,
    pub pdf_pages: i64,
    pub figure_hints: Vec<FigureHintDoc>,
    pub input_type: String,
    pub pdf_bytes: Option<Vec<u8>>,
}

impl From<ResolvedWork> for ResolvedInput {
    fn from(work: ResolvedWork) -> Self {
        ResolvedInput {
            paper: work.paper,
            text: work.text,
            based_on: work.based_on,
            source_kind: work.source_kind,
            source_url: work.source_url,
            pdf_hash: String::new(),
            pdf_pages: 0,
            figure_hints: Vec::new(),
            input_type: String::new(),
            pdf_bytes: None,
        }
    }
}

pub fn assert_fulltext_ready(resolved: &ResolvedInput) -> Result<(), AppError> {
    if resolved.based_on == "fulltext" && resolved.text.chars().count() >= FULLTEXT_MIN_CHARS {
        return Ok(());
    }
    Err(fulltext_required_error(
        &resolved.paper.title,
        &resolved.paper.doi,
        &resolved.paper.url,
        &resolved.paper.oa_status,
        &resolved.source_url,
    ))
}

pub fn build_cache_key(resolved: &ResolvedInput) -> String {
    if !resolved.paper.doi.trim().is_empty() {
        return format!(
            "doi:{}:{}",
            resolved.paper.doi.trim().to_lowercase(),
            PROMPT_VERSION
        );
    }
    if !resolved.pdf_hash.trim().is_empty() {
        return format!("pdf:{}:{}", resolved.pdf_hash, PROMPT_VERSION);
    }
    if !resolved.source_url.trim().is_empty() {
        let hash = sha256_hex(resolved.source_url.as_bytes());
        return format!("url:{}:{}", &hash[..40], PROMPT_VERSION);
    }
    let hash = sha256_hex(resolved.text.as_bytes());
    format!("text:{}:{}", &hash[..40], PROMPT_VERSION)
}

async fn fail_if_stale(state: &AppState, summary: &mut SummaryDoc) -> Result<bool, AppError> {
    if summary.status != "processing" {
        return Ok(false);
    }
    let stale = match summary.updated_at {
        Some(updated) => {
            now_dt().timestamp_millis() - updated.timestamp_millis() >= STALE_PROCESSING_MS
        }
        None => true,
    };
    if !stale {
        return Ok(false);
    }
    summary.status = "failed".to_string();
    summary.progress = String::new();
    summary.error = STALE_ERROR.to_string();
    summary.updated_at = Some(now_dt());
    summaries_coll(&db(state)?)
        .update_one(
            doc! { "_id": summary.id },
            doc! { "$set": { "status": "failed", "progress": "", "error": STALE_ERROR, "updatedAt": now_dt() } },
        )
        .await?;
    if let Some(key) = &summary.cache_key {
        release_summary_lock(state, summary.user_id, key, None).await;
    }
    Ok(true)
}

async fn upsert_paper(
    state: &AppState,
    user_id: ObjectId,
    meta: &PaperMeta,
) -> Result<PaperDoc, AppError> {
    let now = now_dt();
    let normalized_title = if meta.title.trim().is_empty() {
        "Bài báo chưa có tiêu đề".to_string()
    } else {
        meta.title.trim().to_string()
    };
    let mut query = doc! { "userId": user_id };
    if !meta.doi.trim().is_empty() {
        query.insert("doi", meta.doi.trim().to_lowercase());
    } else if !meta.pmid.trim().is_empty() {
        query.insert("pmid", meta.pmid.trim().to_string());
    } else if !meta.pmcid.trim().is_empty() {
        query.insert("pmcid", meta.pmcid.trim().to_string());
    } else {
        query.insert("title", normalized_title.clone());
    }
    let database = db(state)?;
    let (mut paper, is_new) = match papers_coll(&database).find_one(query).await? {
        Some(existing) => (existing, false),
        None => (paper_doc_from_meta(user_id, meta, now), true),
    };
    let merge_str = |target: &mut String, incoming: &str| {
        if !incoming.trim().is_empty() {
            *target = incoming.to_string();
        }
    };
    merge_str(&mut paper.title, &normalized_title);
    if !meta.authors.is_empty() {
        paper.authors = meta.authors.clone();
    }
    if meta.year.is_some() {
        paper.year = meta.year;
    }
    merge_str(&mut paper.journal, &meta.journal);
    merge_str(&mut paper.volume, &meta.volume);
    merge_str(&mut paper.issue, &meta.issue);
    merge_str(&mut paper.pages, &meta.pages);
    if !meta.doi.trim().is_empty() {
        paper.doi = meta.doi.trim().to_lowercase();
    }
    merge_str(&mut paper.pmid, &meta.pmid);
    merge_str(&mut paper.pmcid, &meta.pmcid);
    merge_str(&mut paper.url, &meta.url);
    merge_str(&mut paper.abstract_text, &meta.abstract_text);
    if !meta.publication_types.is_empty() {
        paper.publication_types = meta.publication_types.clone();
    }
    if meta.evidence_level != 0 {
        paper.evidence_level = meta.evidence_level;
    }
    if paper.is_open_access != meta.is_open_access {
        paper.is_open_access = meta.is_open_access;
    }
    merge_str(&mut paper.oa_status, &meta.oa_status);
    if meta.is_retracted {
        paper.is_retracted = true;
    }
    if meta.journal_h_index.is_some() {
        paper.journal_h_index = meta.journal_h_index;
    }
    if meta.journal_impact_2yr.is_some() {
        paper.journal_impact_2yr = meta.journal_impact_2yr;
    }
    merge_str(&mut paper.full_text_url, &meta.full_text_url);
    merge_str(&mut paper.pdf_url, &meta.pdf_url);
    if !meta.source.is_empty() {
        paper.source = meta.source.clone();
    }
    paper.updated_at = Some(now);
    if is_new {
        papers_coll(&database).insert_one(&paper).await?;
    } else {
        papers_coll(&database)
            .replace_one(doc! { "_id": paper.id, "userId": user_id }, &paper)
            .await?;
    }
    Ok(paper)
}

pub struct CreateOutcome {
    pub summary: SummaryDoc,
    pub paper: Option<PaperDoc>,
    pub source_text: String,
    pub cached: bool,
    pub processing: bool,
}

async fn response_for_summary(
    state: &AppState,
    summary: SummaryDoc,
    cached: bool,
    processing: bool,
) -> Result<CreateOutcome, AppError> {
    let paper = find_paper_by_id(&db(state)?, summary.paper_id).await?;
    Ok(CreateOutcome {
        source_text: summary.source_text.clone(),
        summary,
        paper,
        cached,
        processing,
    })
}

fn facts_have_results(facts: &Option<serde_json::Value>) -> bool {
    facts.as_ref().and_then(|f| f.get("results")).and_then(|r| r.as_array()).is_some_and(|a| !a.is_empty())
}

pub(super) fn resolved_from_stored(summary: &SummaryDoc, paper: &PaperDoc) -> ResolvedInput {
    ResolvedInput {
        paper: paper.to_meta(),
        text: summary.source_text.clone(),
        based_on: summary.based_on.clone(),
        source_kind: summary.source_kind.clone(),
        source_url: summary.source_url.clone(),
        pdf_hash: summary.pdf_hash.clone(),
        pdf_pages: summary.pdf_pages,
        figure_hints: if summary.figure_hints.is_empty() {
            extract_figure_hints(&summary.source_text)
        } else {
            summary.figure_hints.clone()
        },
        input_type: summary.input_type.clone(),
        pdf_bytes: None,
    }
}

pub async fn create_summary_for_user(
    state: &AppState,
    user: &UserDoc,
    input: CreateInput,
) -> Result<CreateOutcome, AppError> {
    let resolved = resolve_input(state, input).await?;
    assert_fulltext_ready(&resolved)?;
    let mut resolved = resolved;
    if resolved.figure_hints.is_empty() {
        resolved.figure_hints = extract_figure_hints(&resolved.text);
    }
    let cache_key = build_cache_key(&resolved);
    let database = db(state)?;
    let mut existing = find_latest_summary(state, user.id, &cache_key).await?;
    if let Some(doc) = &mut existing {
        fail_if_stale(state, doc).await?;
    }
    // Bản sẵn nhưng toàn văn là PDF thô/rác: xóa để tạo mới từ bản resolved vừa lấy.
    if let Some(doc) = &existing {
        if doc.status != "processing" && looks_like_binary_garbage(&doc.source_text) {
            let _ = summaries_coll(&database).delete_one(doc! { "_id": doc.id, "userId": user.id }).await;
            existing = None;
        }
    }
    if let Some(doc) = &existing {
        if doc.status.is_empty() || doc.status == "ready" {
            return response_for_summary(state, doc.clone(), true, false).await;
        }
        if doc.status == "processing" {
            return response_for_summary(state, doc.clone(), false, true).await;
        }
    }
    // Lay khoa job; neu bi chan thi doi ngan va kiem tra lai cache.
    let mut locked_owner: Option<String> = None;
    for _attempt in 0..10 {
        if let Some(owner) = acquire_summary_lock(state, user.id, &cache_key).await? {
            locked_owner = Some(owner);
            break;
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
        existing = find_latest_summary(state, user.id, &cache_key).await?;
        if let Some(doc) = &existing {
            if doc.status == "processing" {
                return response_for_summary(state, doc.clone(), false, true).await;
            }
            if doc.status.is_empty() || doc.status == "ready" {
                return response_for_summary(state, doc.clone(), true, false).await;
            }
        }
    }
    if locked_owner.is_none() {
        return Err(AppError::conflict(
            "Bài này đang được xử lý, vui lòng thử lại sau vài giây",
        ));
    }
    let mut job_started = false;
    let work = async {
        existing = find_latest_summary(state, user.id, &cache_key).await?;
        if let Some(doc) = &existing {
            if doc.status.is_empty() || doc.status == "ready" {
                release_summary_lock(state, user.id, &cache_key, locked_owner.as_deref()).await;
                return response_for_summary(state, doc.clone(), true, false).await;
            }
            if doc.status == "processing" {
                release_summary_lock(state, user.id, &cache_key, locked_owner.as_deref()).await;
                return response_for_summary(state, doc.clone(), false, true).await;
            }
        }
        quota::assert_quota(state, user.id, "summarize").await?;
        if let Some(doc) = &existing {
            if doc.status == "failed" && !doc.source_text.trim().is_empty() && !looks_like_binary_garbage(&doc.source_text) {
                if let Some(paper_doc) = find_paper_by_id(&database, doc.paper_id).await? {
                    let mut reset = doc.clone();
                    reset.status = "processing".to_string();
                    reset.progress = "Đang chuẩn bị tài liệu...".to_string();
                    reset.error = String::new();
                    reset.needs_review = false;
                    reset.reviewed_at = None;
                    reset.updated_at = Some(now_dt());
                    summaries_coll(&database)
                        .replace_one(doc! { "_id": reset.id, "userId": user.id }, &reset)
                        .await?;
                    let stored_resolved = resolved_from_stored(&reset, &paper_doc);
                    let facts = if reset.prompt_version == PROMPT_VERSION && facts_have_results(&reset.facts) { reset.facts.clone() } else { None };
                    job_started = true;
                    spawn_summary_job(
                        state.clone(),
                        reset.id,
                        paper_doc.id,
                        user.id,
                        stored_resolved,
                        cache_key.clone(),
                        locked_owner.clone(),
                        facts,
                    );
                    return response_for_summary(state, reset, false, true).await;
                }
            }
        }
        if let Some(doc) = &existing {
            if doc.status == "failed" {
                let _ = summaries_coll(&database)
                    .delete_one(doc! { "_id": doc.id, "userId": user.id })
                    .await;
            }
        }
        let paper_doc = upsert_paper(state, user.id, &resolved.paper).await?;
        let now = now_dt();
        let source_text = truncate_chars(&resolved.text, 400000);
        if let Some(bytes) = &resolved.pdf_bytes {
            if !resolved.pdf_hash.is_empty() {
                let _ = super::pdf::save_pdf_buffer(state, bytes, &resolved.pdf_hash).await;
            }
        }
        let new_summary = SummaryDoc {
            id: ObjectId::new(),
            user_id: user.id,
            paper_id: paper_doc.id,
            input_type: resolved.input_type.clone(),
            based_on: resolved.based_on.clone(),
            content: json!({
                "metadata": {
                    "title": resolved.paper.title,
                    "authors": resolved.paper.authors,
                    "year": resolved.paper.year.unwrap_or(0),
                    "journal": resolved.paper.journal,
                    "volume": resolved.paper.volume,
                    "issue": resolved.paper.issue,
                    "pages": resolved.paper.pages,
                    "doi": resolved.paper.doi,
                },
                "tldr": "Đang xử lý...",
                "mainResults": [],
                "confidence": { "basedOn": resolved.based_on, "missingInfo": [] },
            }),
            facts: None,
            status: "processing".to_string(),
            progress: "Đang chuẩn bị tài liệu...".to_string(),
            error: String::new(),
            needs_review: false,
            reviewed_at: None,
            source_text: source_text.clone(),
            source_url: resolved.source_url.clone(),
            source_kind: resolved.source_kind.clone(),
            pdf_hash: resolved.pdf_hash.clone(),
            pdf_pages: resolved.pdf_pages,
            figure_hints: resolved.figure_hints.clone(),
            translation: Default::default(),
            tags: Vec::new(),
            is_favorite: false,
            saved_at: Some(now),
            qa: Vec::new(),
            model: String::new(),
            prompt_version: PROMPT_VERSION.to_string(),
            cache_key: Some(cache_key.clone()),
            language: "vi".to_string(),
            created_at: Some(now),
            updated_at: Some(now),
        };
        summaries_coll(&database).insert_one(&new_summary).await?;
        job_started = true;
        spawn_summary_job(
            state.clone(),
            new_summary.id,
            paper_doc.id,
            user.id,
            resolved.clone(),
            cache_key.clone(),
            locked_owner.clone(),
            None,
        );
        Ok(CreateOutcome {
            summary: new_summary,
            paper: Some(paper_doc),
            source_text,
            cached: false,
            processing: true,
        })
    };
    match work.await {
        Ok(outcome) => Ok(outcome),
        Err(error) => {
            if !job_started {
                release_summary_lock(state, user.id, &cache_key, locked_owner.as_deref()).await;
            }
            Err(error)
        }
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    super::http::truncate_text(text, max_chars)
}

pub async fn get_summary_for_user(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(SummaryDoc, Option<PaperDoc>), AppError> {
    let oid = super::doc::parse_summary_id(id_str)?;
    let mut summary = summaries_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
    fail_if_stale(state, &mut summary).await?;
    let paper = find_paper_by_id(&db(state)?, summary.paper_id).await?;
    Ok((summary, paper))
}

pub async fn retry_summary_for_user(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<SummaryDoc, AppError> {
    let oid = super::doc::parse_summary_id(id_str)?;
    let mut summary = summaries_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
    fail_if_stale(state, &mut summary).await?;
    if summary.status == "processing" {
        return Err(AppError::conflict(
            "Bài đang được tóm tắt, vui lòng chờ thêm",
        ));
    }
    let lock_key = summary.cache_key.clone().unwrap_or_default();
    let locked_owner: Option<String> = if lock_key.is_empty() {
        None
    } else {
        acquire_summary_lock(state, user_id, &lock_key).await?
    };
    if !lock_key.is_empty() && locked_owner.is_none() {
        return Err(AppError::conflict(
            "Bài này đang được xử lý, vui lòng chờ thêm",
        ));
    }
    let mut job_started = false;
    let work = async {
        let mut current = summaries_coll(&db(state)?)
            .find_one(doc! { "_id": oid, "userId": user_id })
            .await?
            .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
        if current.status == "processing" {
            return Err(AppError::conflict(
                "Bài đang được tóm tắt, vui lòng chờ thêm",
            ));
        }
        let paper_doc = find_paper_by_id(&db(state)?, current.paper_id)
            .await?
            .ok_or_else(|| AppError::not_found("Không tìm thấy metadata bài báo"))?;
        if current.based_on != "fulltext" {
            let meta = paper_doc.to_meta();
            return Err(fulltext_required_error(
                &meta.title,
                &meta.doi,
                &meta.url,
                &meta.oa_status,
                &current.source_url,
            ));
        }
        if current.source_text.trim().is_empty() || looks_like_binary_garbage(&current.source_text) {
            let resolved = super::reader_resolve::resolve_retry_source(state, &current, &paper_doc).await?;
            current.source_text = truncate_chars(&resolved.text, 400000);
            current.source_kind = resolved.source_kind.clone();
            current.based_on = resolved.based_on.clone();
            current.facts = None;
        }
        quota::assert_quota(state, user_id, "summarize").await?;
        current.status = "processing".to_string();
        current.progress = "Đang chuẩn bị tài liệu...".to_string();
        current.error = String::new();
        current.needs_review = false;
        current.reviewed_at = None;
        current.updated_at = Some(now_dt());
        summaries_coll(&db(state)?)
            .replace_one(doc! { "_id": current.id, "userId": user_id }, &current)
            .await?;
        let stored = resolved_from_stored(&current, &paper_doc);
        let facts = if current.prompt_version == PROMPT_VERSION && facts_have_results(&current.facts) { current.facts.clone() } else { None };
        job_started = true;
        spawn_summary_job(
            state.clone(),
            current.id,
            paper_doc.id,
            user_id,
            stored,
            lock_key.clone(),
            locked_owner.clone(),
            facts,
        );
        Ok(current)
    };
    match work.await {
        Ok(doc) => Ok(doc),
        Err(error) => {
            if !job_started && !lock_key.is_empty() {
                release_summary_lock(state, user_id, &lock_key, locked_owner.as_deref()).await;
            }
            Err(error)
        }
    }
}

/// Khoi phuc job processing do sau khi server restart (toi da 5 job).
pub use super::reader_admin::{
    append_qa, clear_qa, delete_abstract_only_summaries, delete_summary_for_user,
    expire_stale_summaries_for_user, remove_orphan_pdfs,
};

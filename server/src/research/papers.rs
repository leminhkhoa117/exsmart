//! CRUD bai bao cua nguoi dung (port paperController.js cu).

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;

use crate::{
    app::AppState,
    auth::{extract::AuthUser, service::db, store::now_dt, validation::JsonBody},
    contract::ErrorDetail,
    error::AppError,
};

use super::doc::{papers_coll, parse_paper_id, summaries_coll, PaperDoc};
use super::reader::remove_orphan_pdfs;

fn escape_regex(input: &str) -> String {
    let mut out = String::new();
    for ch in input.chars() {
        if matches!(
            ch,
            '.' | '*' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\u{5c}'
        ) {
            out.push('\\');
        }
        out.push(ch);
    }
    out
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PaperCreateInput {
    pub title: String,
    #[serde(default)]
    pub authors: Option<Vec<String>>,
    #[serde(default)]
    pub year: Option<f64>,
    #[serde(default)]
    pub journal: Option<String>,
    #[serde(default)]
    pub doi: Option<String>,
    #[serde(default)]
    pub pmid: Option<String>,
    #[serde(default)]
    pub pmcid: Option<String>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub abstract_text: Option<String>,
    #[serde(rename = "publicationTypes", default)]
    pub publication_types: Option<Vec<String>>,
    #[serde(rename = "evidenceLevel", default)]
    pub evidence_level: Option<f64>,
    #[serde(rename = "citationCount", default)]
    pub citation_count: Option<f64>,
    #[serde(rename = "isOpenAccess", default)]
    pub is_open_access: Option<bool>,
    #[serde(default)]
    pub source: Option<String>,
}

fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

fn check_len(details: &mut Vec<ErrorDetail>, path: &str, value: &str, min: usize, max: usize) {
    let len = value.trim().chars().count();
    if len < min {
        details.push(detail(path, format!("{path} tối thiểu {min} ký tự")));
    } else if len > max {
        details.push(detail(path, format!("{path} tối đa {max} ký tự")));
    }
}

fn check_int_range(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    value: Option<f64>,
    min: f64,
    max: f64,
) -> Option<i64> {
    let value = value?;
    if !value.is_finite() || value.fract() != 0.0 || value < min || value > max {
        details.push(detail(
            path,
            format!("{path} phải là số nguyên từ {min} đến {max}"),
        ));
        None
    } else {
        Some(value as i64)
    }
}

pub async fn create_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<PaperCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let mut details: Vec<ErrorDetail> = Vec::new();
    check_len(&mut details, "title", &input.title, 3, 500);
    let authors = input.authors.clone().unwrap_or_default();
    if authors.len() > 50 {
        details.push(detail("authors", "Tối đa 50 tác giả"));
    }
    for (i, author) in authors.iter().enumerate() {
        if author.trim().chars().count() > 200 {
            details.push(detail(
                &format!("authors[{i}]"),
                "Tên tác giả tối đa 200 ký tự",
            ));
        }
    }
    let year = check_int_range(&mut details, "year", input.year, 1800.0, 2200.0);
    if let Some(journal) = &input.journal {
        check_len(&mut details, "journal", journal, 0, 300);
    }
    if let Some(doi) = &input.doi {
        check_len(&mut details, "doi", doi, 0, 300);
    }
    if let Some(pmid) = &input.pmid {
        check_len(&mut details, "pmid", pmid, 0, 50);
    }
    if let Some(pmcid) = &input.pmcid {
        check_len(&mut details, "pmcid", pmcid, 0, 50);
    }
    if let Some(url) = &input.url {
        check_len(&mut details, "url", url, 0, 1000);
    }
    if let Some(abs) = &input.abstract_text {
        check_len(&mut details, "abstract", abs, 0, 50000);
    }
    let publication_types = input.publication_types.clone().unwrap_or_default();
    if publication_types.len() > 30 {
        details.push(detail("publicationTypes", "Tối đa 30 loại ấn phẩm"));
    }
    for (i, item) in publication_types.iter().enumerate() {
        if item.trim().chars().count() > 120 {
            details.push(detail(
                &format!("publicationTypes[{i}]"),
                "Loại ấn phẩm tối đa 120 ký tự",
            ));
        }
    }
    let evidence_level = check_int_range(
        &mut details,
        "evidenceLevel",
        input.evidence_level,
        1.0,
        5.0,
    );
    if let Some(level) = input.evidence_level {
        if !level.is_finite() || level.fract() != 0.0 || !(1.0..=5.0).contains(&level) {
            // da bao o check_int_range khi co gia tri; tranh trung lap neu None
            let _ = level;
        }
    }
    let citation_count = check_int_range(
        &mut details,
        "citationCount",
        input.citation_count,
        0.0,
        1.0e15,
    );
    let source = input.source.clone().unwrap_or_else(|| "manual".to_string());
    if !["pubmed", "europepmc", "openalex", "manual"].contains(&source.as_str()) {
        details.push(detail("source", "source không hợp lệ"));
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let database = db(&state)?;
    let doi_lower = input.doi.clone().unwrap_or_default().trim().to_lowercase();
    if !doi_lower.is_empty() {
        if let Some(existing) = papers_coll(&database)
            .find_one(doc! { "userId": auth.user_id, "doi": doi_lower.clone() })
            .await?
        {
            return Ok(Json(json!({ "data": {
                "paper": existing.to_dto(),
                "existed": true,
            }}))
            .into_response());
        }
    }
    let now = now_dt();
    let paper = PaperDoc {
        id: ObjectId::new(),
        user_id: auth.user_id,
        title: input.title.trim().to_string(),
        authors: authors.iter().map(|a| a.trim().to_string()).collect(),
        year,
        journal: input.journal.clone().unwrap_or_default().trim().to_string(),
        volume: String::new(),
        issue: String::new(),
        pages: String::new(),
        doi: doi_lower,
        pmid: input.pmid.clone().unwrap_or_default().trim().to_string(),
        pmcid: input.pmcid.clone().unwrap_or_default().trim().to_string(),
        url: input.url.clone().unwrap_or_default().trim().to_string(),
        full_text_url: String::new(),
        pdf_url: String::new(),
        abstract_text: input.abstract_text.clone().unwrap_or_default(),
        publication_types,
        evidence_level: evidence_level.unwrap_or(5),
        sample_size: None,
        citation_count: citation_count.unwrap_or(0),
        is_open_access: input.is_open_access.unwrap_or(false),
        oa_status: String::new(),
        is_retracted: false,
        journal_h_index: None,
        journal_impact_2yr: None,
        tags: Vec::new(),
        source,
        created_at: Some(now),
        updated_at: Some(now),
    };
    papers_coll(&database).insert_one(&paper).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "paper": paper.to_dto(), "existed": false } })),
    )
        .into_response())
}

pub async fn list_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<std::collections::HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let database = db(&state)?;
    let mut filter = doc! { "userId": auth.user_id };
    if let Some(q) = query.get("q") {
        if !q.trim().is_empty() {
            let safe = escape_regex(&q.trim().chars().take(100).collect::<String>());
            let regex_doc = |field: &str| -> bson::Document {
                let mut inner = doc! {};
                inner.insert("$regex", safe.clone());
                inner.insert("$options", "i");
                doc! { field: inner }
            };
            filter.insert("$or", vec![regex_doc("title"), regex_doc("authors")]);
        }
    }
    let mut cursor = papers_coll(&database)
        .find(filter)
        .sort(doc! { "createdAt": -1 })
        .limit(100)
        .await?;
    let mut dtos = Vec::new();
    while let Some(item) = cursor.next().await {
        dtos.push(item?.to_dto());
    }
    Ok(Json(json!({ "data": { "papers": dtos } })))
}

pub async fn get_one_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_paper_id(&id)?;
    let paper = papers_coll(&db(&state)?)
        .find_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bài báo"))?;
    Ok(Json(json!({ "data": { "paper": paper.to_dto() } })))
}

pub async fn remove_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_paper_id(&id)?;
    let database = db(&state)?;
    let deleted = papers_coll(&database)
        .find_one_and_delete(doc! { "_id": oid, "userId": auth.user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bài báo"))?;
    let mut cursor = summaries_coll(&database)
        .find(doc! { "userId": auth.user_id, "paperId": deleted.id })
        .await?;
    let mut hashes: Vec<String> = Vec::new();
    let mut summary_ids: Vec<ObjectId> = Vec::new();
    while let Some(item) = cursor.next().await {
        let summary = item?;
        summary_ids.push(summary.id);
        hashes.push(summary.pdf_hash.clone());
    }
    if !summary_ids.is_empty() {
        summaries_coll(&database)
            .delete_many(doc! { "userId": auth.user_id, "paperId": deleted.id })
            .await?;
    }
    remove_orphan_pdfs(&state, &hashes).await;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer = middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route(
            "/papers",
            post(create_handler).layer(ai_layer).get(list_handler),
        )
        .route("/papers/{id}", get(get_one_handler).delete(remove_handler))
}

//! Handlers REST cho summaries (port summaryController.js cu).

use std::collections::HashMap;

use axum::{
    extract::{FromRequest, Multipart, Path, Query, Request, State},
    http::{header, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::quota,
    app::AppState,
    auth::{
        account::get_user, extract::AuthUser, service::db, store::fmt_dt, store::now_dt,
        validation::JsonBody,
    },
    error::AppError,
};

use super::doc::{papers_coll, summaries_coll, SummaryDoc};
use super::pdf::parse_pdf_async;
use super::reader::{
    clear_qa, create_summary_for_user, delete_abstract_only_summaries, delete_summary_for_user,
    expire_stale_summaries_for_user, get_summary_for_user, retry_summary_for_user, CreateInput,
};
use super::summaries_apply::apply_to_plan_handler;
use super::summaries_ask::{ask_handler, ask_stream_handler};
use super::summaries_export::{
    citation_handler, export_markdown_handler, export_pdf_handler, export_translation_handler,
    source_pdf_handler,
};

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

pub(super) fn validation_detail(
    path: &str,
    message: impl Into<String>,
) -> crate::contract::ErrorDetail {
    crate::contract::ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

struct CreateFields {
    doi: Option<String>,
    url: Option<String>,
    text: Option<String>,
    title: Option<String>,
}

fn validate_create_fields(fields: CreateFields) -> Result<CreateInput, AppError> {
    let mut details: Vec<crate::contract::ErrorDetail> = Vec::new();
    let doi = fields.doi.filter(|s| !s.trim().is_empty());
    let url = fields.url.filter(|s| !s.trim().is_empty());
    let text = fields.text.filter(|s| !s.trim().is_empty());
    let title = fields.title.filter(|s| !s.trim().is_empty());
    if let Some(t) = &title {
        if t.trim().chars().count() > 300 {
            details.push(validation_detail("title", "title tối đa 300 ký tự"));
        }
    }
    if let Some(d) = &doi {
        if d.trim().chars().count() < 4 || d.trim().chars().count() > 300 {
            details.push(validation_detail("doi", "doi phải từ 4 đến 300 ký tự"));
        }
    }
    if let Some(u) = &url {
        match reqwest::Url::parse(u.trim()) {
            Ok(parsed) if parsed.scheme() == "http" || parsed.scheme() == "https" => {}
            _ => details.push(validation_detail("url", "URL không hợp lệ")),
        }
    }
    if let Some(t) = &text {
        let len = t.trim().chars().count();
        if len < 80 {
            details.push(validation_detail("text", "Văn bản tối thiểu 80 ký tự"));
        } else if len > 400000 {
            details.push(validation_detail("text", "Văn bản quá dài"));
        }
    }
    if doi.is_none() && url.is_none() && text.is_none() {
        details.push(validation_detail(
            "",
            "Cần nhập link, DOI hoặc văn bản bài báo",
        ));
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let title = title.map(|t| t.trim().to_string());
    if let Some(doi) = doi {
        return Ok(CreateInput::Doi {
            doi: doi.trim().to_string(),
            title,
        });
    }
    if let Some(url) = url {
        return Ok(CreateInput::Url {
            url: url.trim().to_string(),
            title,
        });
    }
    Ok(CreateInput::Text {
        text: text.unwrap_or_default(),
        title,
    })
}

pub async fn create_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    request: Request,
) -> Result<impl IntoResponse, AppError> {
    let content_type = request
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or("")
        .to_string();
    let user = get_user(&state, auth.user_id).await?;
    let input: CreateInput = if content_type.contains("multipart/form-data") {
        let mut multipart = Multipart::from_request(request, &state)
            .await
            .map_err(|e| {
                AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}"))
            })?;
        let mut file_bytes: Option<Vec<u8>> = None;
        let mut file_name = String::new();
        let mut fields = CreateFields {
            doi: None,
            url: None,
            text: None,
            title: None,
        };
        while let Some(field) = multipart
            .next_field()
            .await
            .map_err(|e| AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}")))?
        {
            let name = field.name().unwrap_or("").to_string();
            if field.file_name().is_some() {
                file_name = field.file_name().unwrap_or("").to_string();
                let bytes = field.bytes().await.map_err(|e| {
                    AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}"))
                })?;
                if name == "file" {
                    file_bytes = Some(bytes.to_vec());
                }
            } else {
                let text = field.text().await.unwrap_or_default();
                match name.as_str() {
                    "doi" => fields.doi = Some(text),
                    "url" => fields.url = Some(text),
                    "text" => fields.text = Some(text),
                    "title" => fields.title = Some(text),
                    _ => {}
                }
            }
        }
        match file_bytes {
            Some(bytes) => {
                let parsed = parse_pdf_async(&bytes, &file_name).await?;
                let title = fields
                    .title
                    .filter(|t| !t.trim().is_empty())
                    .map(|t| t.trim().chars().take(300).collect::<String>());
                CreateInput::Pdf {
                    title,
                    parsed,
                    bytes,
                }
            }
            None => validate_create_fields(fields)?,
        }
    } else {
        let bytes = axum::body::to_bytes(request.into_body(), usize::MAX)
            .await
            .map_err(|_| {
                AppError::validation(vec![validation_detail("body", "Body không hợp lệ")])
            })?;
        let value: Value = if bytes.is_empty() {
            json!({})
        } else {
            serde_json::from_slice(&bytes).map_err(|_| {
                AppError::validation(vec![validation_detail("body", "Body phải là JSON hợp lệ")])
            })?
        };
        let Some(obj) = value.as_object() else {
            return Err(AppError::validation(vec![validation_detail(
                "body",
                "Body phải là JSON object",
            )]));
        };
        let mut details: Vec<crate::contract::ErrorDetail> = Vec::new();
        for key in obj.keys() {
            if !["doi", "url", "text", "title"].contains(&key.as_str()) {
                details.push(validation_detail(key, format!("unknown field [{key}]")));
            }
        }
        let get_field =
            |key: &str, details: &mut Vec<crate::contract::ErrorDetail>| -> Option<String> {
                match obj.get(key) {
                    None | Some(Value::Null) => None,
                    Some(Value::String(s)) => Some(s.clone()),
                    Some(_) => {
                        details.push(validation_detail(key, format!("{key} phải là chuỗi")));
                        None
                    }
                }
            };
        let fields = CreateFields {
            doi: get_field("doi", &mut details),
            url: get_field("url", &mut details),
            text: get_field("text", &mut details),
            title: get_field("title", &mut details),
        };
        if !details.is_empty() {
            return Err(AppError::validation(details));
        }
        validate_create_fields(fields)?
    };
    let outcome = create_summary_for_user(&state, &user, input).await?;
    let status = if outcome.cached {
        StatusCode::OK
    } else {
        StatusCode::ACCEPTED
    };
    Ok((
        status,
        Json(json!({ "data": {
            "summary": outcome.summary.to_view_value(),
            "paper": outcome.paper.as_ref().map(|p| serde_json::to_value(p.to_dto()).unwrap_or(Value::Null)),
            "sourceText": outcome.source_text,
            "cached": outcome.cached,
            "processing": outcome.processing,
            "usage": Value::Null,
        }})),
    ))
}

struct ListParams {
    q: String,
    favorite_only: bool,
    tag: String,
    limit: i64,
    offset: i64,
}

fn parse_list_params(query: &HashMap<String, String>) -> Result<ListParams, AppError> {
    let mut details: Vec<crate::contract::ErrorDetail> = Vec::new();
    let q = query.get("q").cloned().unwrap_or_default();
    if q.trim().chars().count() > 100 {
        details.push(validation_detail("q", "q tối đa 100 ký tự"));
    }
    let favorite_raw = query.get("favorite").cloned().unwrap_or_default();
    if !favorite_raw.is_empty() && favorite_raw != "true" && favorite_raw != "false" {
        details.push(validation_detail(
            "favorite",
            "favorite phải là true hoặc false",
        ));
    }
    let tag = query.get("tag").cloned().unwrap_or_default();
    if tag.trim().chars().count() > 50 {
        details.push(validation_detail("tag", "tag tối đa 50 ký tự"));
    }
    let parse_int =
        |key: &str, default: i64, details: &mut Vec<crate::contract::ErrorDetail>| -> i64 {
            match query.get(key) {
                None => default,
                Some(raw) => match raw.parse::<i64>() {
                    Ok(v) => v,
                    Err(_) => {
                        details.push(validation_detail(key, format!("{key} phải là số nguyên")));
                        default
                    }
                },
            }
        };
    let limit = parse_int("limit", 100, &mut details).clamp(1, 100);
    let offset = parse_int("offset", 0, &mut details).max(0);
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    Ok(ListParams {
        q: q.trim().to_string(),
        favorite_only: favorite_raw == "true",
        tag: tag.trim().to_string(),
        limit,
        offset,
    })
}

pub async fn list_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let params = parse_list_params(&query)?;
    expire_stale_summaries_for_user(&state, auth.user_id).await?;
    let database = db(&state)?;
    let mut filter = doc! { "userId": auth.user_id };
    if params.favorite_only {
        filter.insert("isFavorite", true);
    }
    if !params.tag.is_empty() {
        filter.insert("tags", params.tag.clone());
    }
    if !params.q.is_empty() {
        let safe = escape_regex(&params.q);
        let regex_partition = |field: &str| -> bson::Document {
            let mut inner = doc! {};
            inner.insert("$regex", safe.clone());
            inner.insert("$options", "i");
            doc! { field: inner }
        };
        let mut paper_cursor = papers_coll(&database)
            .find(doc! {
                "userId": auth.user_id,
                "$or": [
                    regex_partition("title"),
                    regex_partition("doi"),
                ],
            })
            .limit(200)
            .await?;
        let mut paper_ids: Vec<ObjectId> = Vec::new();
        while let Some(item) = paper_cursor.next().await {
            paper_ids.push(item?.id);
        }
        let mut alternatives: Vec<bson::Document> = Vec::new();
        for field in ["tags", "content.tldr", "content.metadata.title"] {
            alternatives.push(regex_partition(field));
        }
        if !paper_ids.is_empty() {
            let mut with_papers: Vec<bson::Document> =
                vec![doc! { "paperId": { "$in": paper_ids } }];
            with_papers.extend(alternatives);
            filter.insert("$or", with_papers);
        } else {
            filter.insert("$or", alternatives);
        }
    }
    let coll = summaries_coll(&database);
    let mut cursor = coll
        .find(filter.clone())
        .sort(doc! { "createdAt": -1 })
        .skip(params.offset as u64)
        .limit(params.limit)
        .await?;
    let mut docs: Vec<SummaryDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        docs.push(item?);
    }
    let total = coll
        .count_documents(doc! { "userId": auth.user_id })
        .await?;
    let favorites = coll
        .count_documents(doc! { "userId": auth.user_id, "isFavorite": true })
        .await?;
    let filtered = coll.count_documents(filter.clone()).await?;
    let wanted_ids: Vec<ObjectId> = docs.iter().map(|d| d.paper_id).collect();
    let mut paper_map: std::collections::HashMap<ObjectId, super::doc::PaperDoc> =
        std::collections::HashMap::new();
    if !wanted_ids.is_empty() {
        let mut pcursor = papers_coll(&database)
            .find(doc! { "_id": { "$in": wanted_ids } })
            .await?;
        while let Some(item) = pcursor.next().await {
            let paper = item?;
            paper_map.insert(paper.id, paper);
        }
    }
    let items: Vec<Value> = docs
        .iter()
        .map(|s| {
            let paper_value = paper_map.get(&s.paper_id).map(|p| {
                json!({
                    "_id": p.id.to_hex(),
                    "title": p.title,
                    "authors": p.authors,
                    "year": p.year,
                    "journal": p.journal,
                    "doi": p.doi,
                    "evidenceLevel": p.evidence_level,
                    "isOpenAccess": p.is_open_access,
                })
            });
            json!({
                "id": s.id.to_hex(),
                "paper": paper_value.unwrap_or(Value::Null),
                "basedOn": s.based_on,
                "inputType": s.input_type,
                "tldr": s.content.get("tldr").and_then(|v| v.as_str()).unwrap_or(""),
                "evidenceAxes": s.content.get("evidenceAxes").cloned().unwrap_or(Value::Null),
                "tags": s.tags,
                "isFavorite": s.is_favorite,
                "isLegacy": s.is_legacy(),
                "needsReview": s.effective_needs_review(),
                "status": if s.status.is_empty() { "ready" } else { &s.status },
                "progress": s.progress,
                "createdAt": s.created_at.as_ref().map(fmt_dt),
            })
        })
        .collect();
    let has_more = (params.offset.max(0) as u64) + (docs.len() as u64) < filtered;
    Ok(Json(json!({ "data": {
        "summaries": items,
        "stats": { "total": total, "favorites": favorites, "filtered": filtered },
        "page": {
            "limit": params.limit,
            "offset": params.offset,
            "hasMore": has_more,
        },
        "usage": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SummaryMetaInput {
    #[serde(default)]
    pub tags: Option<Vec<String>>,
    #[serde(rename = "isFavorite", default)]
    pub is_favorite: Option<bool>,
}

pub async fn update_meta_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<SummaryMetaInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = payload.0?;
    let mut details: Vec<crate::contract::ErrorDetail> = Vec::new();
    if let Some(tags) = &data.tags {
        if tags.len() > 20 {
            details.push(validation_detail("tags", "Tối đa 20 thẻ"));
        }
        for (i, tag) in tags.iter().enumerate() {
            let len = tag.trim().chars().count();
            if len == 0 || len > 50 {
                details.push(validation_detail(
                    &format!("tags[{i}]"),
                    "Thẻ phải từ 1 đến 50 ký tự",
                ));
            }
        }
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let oid = super::doc::parse_summary_id(&id)?;
    let mut summary = summaries_coll(&db(&state)?)
        .find_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
    if let Some(tags) = data.tags {
        summary.tags = tags.iter().map(|t| t.trim().to_string()).collect();
    }
    if let Some(fav) = data.is_favorite {
        summary.is_favorite = fav;
    }
    summary.updated_at = Some(now_dt());
    summaries_coll(&db(&state)?)
        .replace_one(doc! { "_id": oid, "userId": auth.user_id }, &summary)
        .await?;
    Ok(Json(
        json!({ "data": { "summary": summary.to_view_value() } }),
    ))
}

pub async fn get_one_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    let source_text = summary.source_text.clone();
    Ok(Json(json!({ "data": {
        "summary": summary.to_view_value(),
        "paper": paper.as_ref().map(|p| serde_json::to_value(p.to_dto()).unwrap_or(Value::Null)),
        "sourceText": source_text,
        "usage": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

pub async fn remove_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_summary_for_user(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn remove_abstract_only_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let deleted = delete_abstract_only_summaries(&state, auth.user_id).await?;
    Ok(Json(json!({ "data": { "deleted": deleted } })))
}

pub async fn clear_chat_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    clear_qa(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn review_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = super::doc::parse_summary_id(&id)?;
    let mut summary = summaries_coll(&db(&state)?)
        .find_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản tóm tắt"))?;
    if summary.based_on != "fulltext" {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "FULLTEXT_REQUIRED",
            "Bản tóm tắt này chỉ dựa trên abstract. Hãy tạo bản mới từ toàn văn/PDF trước khi đối chiếu.",
        ));
    }
    summary.reviewed_at = Some(now_dt());
    summary.needs_review = false;
    summary.updated_at = Some(now_dt());
    summaries_coll(&db(&state)?)
        .replace_one(doc! { "_id": oid, "userId": auth.user_id }, &summary)
        .await?;
    Ok(Json(
        json!({ "data": { "summary": summary.to_view_value() } }),
    ))
}

pub async fn retry_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let summary = retry_summary_for_user(&state, auth.user_id, &id).await?;
    Ok((
        StatusCode::ACCEPTED,
        Json(json!({ "data": { "summary": summary.to_view_value() } })),
    ))
}

pub use super::summaries_translate::translate_handler;

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer = middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route(
            "/summaries",
            post(create_handler)
                .layer(ai_layer.clone())
                .get(list_handler),
        )
        .route("/summaries/{id}/export.md", get(export_markdown_handler))
        .route("/summaries/{id}/export.pdf", get(export_pdf_handler))
        .route(
            "/summaries/{id}/export-translation.txt",
            get(export_translation_handler),
        )
        .route("/summaries/{id}/citation", get(citation_handler))
        .route("/summaries/{id}/source.pdf", get(source_pdf_handler))
        .route(
            "/summaries/{id}/apply-to-plan",
            post(apply_to_plan_handler).layer(ai_layer.clone()),
        )
        .route("/summaries/{id}/review", post(review_handler))
        .route(
            "/summaries/{id}/retry",
            post(retry_handler).layer(ai_layer.clone()),
        )
        .route(
            "/summaries/{id}/translate",
            post(translate_handler).layer(ai_layer.clone()),
        )
        .route(
            "/summaries/abstract-only",
            delete(remove_abstract_only_handler),
        )
        .route("/summaries/{id}/chat", delete(clear_chat_handler))
        .route(
            "/summaries/{id}",
            axum::routing::patch(update_meta_handler)
                .get(get_one_handler)
                .delete(remove_handler),
        )
        .route(
            "/summaries/{id}/ask/stream",
            post(ask_stream_handler).layer(ai_layer.clone()),
        )
        .route("/summaries/{id}/ask", post(ask_handler).layer(ai_layer))
}

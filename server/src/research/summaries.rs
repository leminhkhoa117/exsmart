//! Handlers REST cho summaries (port summaryController.js cu).

use axum::{
    extract::{DefaultBodyLimit, FromRequest, Multipart, Path, Request, State},
    http::{header, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use bson::doc;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::quota,
    app::AppState,
    auth::{
        account::get_user, extract::AuthUser, service::db, store::now_dt, validation::JsonBody,
    },
    error::AppError,
};

use super::doc::summaries_coll;
use super::pdf::parse_pdf_async;
use super::reader::{
    clear_qa, create_summary_for_user, delete_abstract_only_summaries, delete_summary_for_user,
    get_summary_for_user, retry_summary_for_user, CreateInput,
};
use super::summaries_apply::apply_to_plan_handler;
use super::summaries_ask::{ask_handler, ask_stream_handler};
use super::summaries_export::{
    citation_handler, export_markdown_handler, export_pdf_handler, export_translation_handler,
    source_pdf_handler,
};

pub(super) fn escape_regex(input: &str) -> String {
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
                if bytes.len() > (state.config.pdf_max_mb as usize) * 1024 * 1024 {
                    return Err(AppError::bad_request(format!(
                        "File PDF quá lớn (tối đa {}MB)",
                        state.config.pdf_max_mb
                    )));
                }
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
        let bytes = axum::body::to_bytes(request.into_body(), 2 * 1024 * 1024)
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

pub use super::summaries_list::list_handler;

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
        .route("/summaries", get(list_handler))
        .merge(
            Router::new()
                .route("/summaries", post(create_handler))
                .layer(DefaultBodyLimit::max(
                    (state.config.pdf_max_mb as usize + 2) * 1024 * 1024,
                ))
                .layer(ai_layer.clone()),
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

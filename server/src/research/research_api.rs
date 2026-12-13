//! Handlers tim kiem/tong hop/citation-graph (port researchController.js cu).

use std::collections::HashMap;

use axum::{
    extract::{Query, State},
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::json;

use crate::{
    ai::quota,
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    contract::ErrorDetail,
    error::AppError,
};

use super::finder::{find_research, validate_search, SearchRequest};
use super::graph::get_graph;
use super::metadata::legal_fulltext_candidates;
use super::synthesize::synthesize_from_fulltext;

pub async fn search_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<SearchRequest>,
) -> Result<impl IntoResponse, AppError> {
    let input = validate_search(payload.0?)?;
    let mut result = find_research(&state, auth.user_id, input).await?;
    if let serde_json::Value::Object(obj) = &mut result {
        obj.insert(
            "quota".to_string(),
            quota::usage_value(&state, auth.user_id).await?,
        );
    }
    Ok(Json(json!({ "data": result })))
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SynthesizeInput {
    pub question: String,
    #[serde(rename = "summaryIds")]
    pub summary_ids: Vec<String>,
}

pub async fn synthesize_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<SynthesizeInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let mut details: Vec<ErrorDetail> = Vec::new();
    let question = input.question.trim().to_string();
    if question.chars().count() < 5 {
        details.push(ErrorDetail {
            path: "question".to_string(),
            message: "Câu hỏi quá ngắn".to_string(),
        });
    } else if question.chars().count() > 1000 {
        details.push(ErrorDetail {
            path: "question".to_string(),
            message: "Câu hỏi quá dài".to_string(),
        });
    }
    if input.summary_ids.is_empty() {
        details.push(ErrorDetail {
            path: "summaryIds".to_string(),
            message: "Cần ít nhất một bản tóm tắt".to_string(),
        });
    }
    if input.summary_ids.len() > 8 {
        details.push(ErrorDetail {
            path: "summaryIds".to_string(),
            message: "Tối đa 8 bản tóm tắt".to_string(),
        });
    }
    for (i, id) in input.summary_ids.iter().enumerate() {
        let valid = id.len() == 24 && id.chars().all(|c| c.is_ascii_hexdigit());
        if !valid {
            details.push(ErrorDetail {
                path: format!("summaryIds[{i}]"),
                message: "ID bản tóm tắt không hợp lệ".to_string(),
            });
        }
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let mut result =
        synthesize_from_fulltext(&state, auth.user_id, &question, &input.summary_ids).await?;
    if let serde_json::Value::Object(obj) = &mut result {
        obj.insert(
            "quota".to_string(),
            quota::usage_value(&state, auth.user_id).await?,
        );
    }
    Ok(Json(json!({ "data": result })))
}

pub async fn fulltext_handler(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let doi = query.get("doi").cloned().unwrap_or_default();
    let doi_trimmed = doi.trim();
    if doi_trimmed.len() < 3 || doi_trimmed.len() > 300 {
        return Err(AppError::validation(vec![ErrorDetail {
            path: "doi".to_string(),
            message: "doi phải từ 3 đến 300 ký tự".to_string(),
        }]));
    }
    let result = legal_fulltext_candidates(&state, doi_trimmed).await?;
    Ok(Json(json!({ "data": result })))
}

pub async fn graph_handler(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let mut details: Vec<ErrorDetail> = Vec::new();
    let doi = query.get("doi").cloned().unwrap_or_default();
    if doi.trim().len() < 3 || doi.trim().len() > 300 {
        details.push(ErrorDetail {
            path: "doi".to_string(),
            message: "doi phải từ 3 đến 300 ký tự".to_string(),
        });
    }
    let kind = query
        .get("kind")
        .cloned()
        .unwrap_or_else(|| "references".to_string());
    if !["references", "citations", "related"].contains(&kind.as_str()) {
        details.push(ErrorDetail {
            path: "kind".to_string(),
            message: "kind không hợp lệ".to_string(),
        });
    }
    let limit: usize = match query.get("limit") {
        None => 20,
        Some(raw) => match raw.parse::<i64>() {
            Ok(v) if (1..=50).contains(&v) => v as usize,
            _ => {
                details.push(ErrorDetail {
                    path: "limit".to_string(),
                    message: "limit phải là số nguyên từ 1 đến 50".to_string(),
                });
                20
            }
        },
    };
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let result = get_graph(&state, doi.trim(), &kind, limit).await?;
    Ok(Json(json!({ "data": result })))
}

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer = middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route(
            "/research/search",
            post(search_handler).layer(ai_layer.clone()),
        )
        .route(
            "/research/synthesize",
            post(synthesize_handler).layer(ai_layer.clone()),
        )
        .route(
            "/research/fulltext",
            get(fulltext_handler).layer(ai_layer.clone()),
        )
        .route("/research/graph", get(graph_handler).layer(ai_layer))
}

//! Dich ban tom tat sang tieng Viet (tach tu summaries.rs).

use std::collections::HashMap;

use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use bson::doc;
use serde::Deserialize;
use serde_json::json;

use crate::{
    ai::quota,
    app::AppState,
    auth::{extract::AuthUser, service::db, store::now_dt},
    error::AppError,
};

use super::ask::translate_source;
use super::doc::summaries_coll;
use super::reader::get_summary_for_user;

pub async fn translate_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let (summary, paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if !summary.status.is_empty() && summary.status != "ready" {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "SUMMARY_NOT_READY",
            "Bài chưa tóm tắt xong, chưa thể dịch.",
        ));
    }
    let force = query.get("force").map(|v| v == "1").unwrap_or(false);
    if !summary.translation.is_empty() && !force {
        return Ok(Json(json!({ "data": {
            "translation": summary.translation.to_value(),
            "cached": true,
        }})));
    }
    if summary.source_text.chars().count() < 80 {
        return Err(AppError::coded(
            StatusCode::UNPROCESSABLE_ENTITY,
            "EMPTY_SOURCE",
            "Bài này không có đủ nội dung để dịch.",
        ));
    }
    quota::assert_quota(&state, auth.user_id, "translate").await?;
    let title = paper
        .as_ref()
        .map(|p| p.title.clone())
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_else(|| {
            summary
                .content
                .pointer("/metadata/title")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string()
        });
    let result = translate_source(&state, &summary.source_text, &title).await?;
    let translation_doc = super::doc::TranslationDoc {
        text: result.text.clone(),
        model: result.model.clone(),
        chars: result.chars,
        truncated: result.truncated,
        created_at: Some(now_dt()),
    };
    let bson_translation = bson::to_bson(&translation_doc).unwrap_or(bson::Bson::Null);
    summaries_coll(&db(&state)?)
        .update_one(
            doc! { "_id": summary.id, "userId": auth.user_id },
            doc! { "$set": { "translation": bson_translation, "updatedAt": now_dt() } },
        )
        .await?;
    quota::record_call(&state, auth.user_id, "translate", &result.usage).await?;
    Ok(Json(json!({ "data": {
        "translation": translation_doc.to_value(),
        "cached": false,
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

#[derive(Debug, Deserialize)]
pub struct AskInput {
    pub question: String,
}

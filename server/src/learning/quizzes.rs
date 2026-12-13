//! Tao quiz AI tu ban tom tat khoa hoc (tach tu learning/mod.rs).

use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;

use crate::{
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use super::ai::{generate_quiz, validate_quiz_count, QuizAiInput};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuizRequestInput {
    #[serde(rename = "summaryId")]
    pub summary_id: String,
    #[serde(default)]
    pub count: Option<f64>,
}

pub async fn quizzes_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<QuizRequestInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let valid_id =
        input.summary_id.len() == 24 && input.summary_id.chars().all(|ch| ch.is_ascii_hexdigit());
    if !valid_id {
        return Err(AppError::validation(vec![crate::contract::ErrorDetail {
            path: "summaryId".to_string(),
            message: "ID không hợp lệ".to_string(),
        }]));
    }
    let count = validate_quiz_count(QuizAiInput { count: input.count }, 3, 10)?;
    let (summary, paper) =
        crate::research::reader::get_summary_for_user(&state, auth.user_id, &input.summary_id)
            .await?;
    if !summary.status.is_empty() && summary.status != "ready" {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "SUMMARY_NOT_READY",
            "Bài chưa tóm tắt xong, chưa thể tạo quiz.",
        ));
    }
    crate::ai::quota::assert_quota(&state, auth.user_id, "quiz").await?;
    let title = summary
        .content
        .pointer("/metadata/title")
        .and_then(|v| v.as_str())
        .filter(|t| !t.trim().is_empty())
        .map(|t| t.to_string())
        .or_else(|| paper.as_ref().map(|p| p.title.clone()))
        .unwrap_or_default();
    let (quiz, usage, _model) = generate_quiz(&state, &summary.content, count, &title).await?;
    crate::ai::quota::record_call(&state, auth.user_id, "quiz", &usage).await?;
    Ok(Json(json!({ "data": {
        "summaryId": input.summary_id,
        "paperTitle": title,
        "quiz": quiz,
        "quota": crate::ai::quota::usage_value(&state, auth.user_id).await?,
    }})))
}

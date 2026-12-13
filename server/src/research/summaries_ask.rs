//! Hoi dap theo bai da tom tat (handlers, tach tu summaries.rs).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use tokio::sync::{mpsc, oneshot};

use crate::{
    ai::quota,
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use super::ask::{ask_about_paper, ask_about_paper_stream, qa_verification};
use super::doc::SummaryDoc;
use super::reader::{append_qa, get_summary_for_user};
use super::summaries::validation_detail;
use super::summaries_translate::AskInput;

fn validate_question(input: AskInput) -> Result<String, AppError> {
    let question = input.question.trim().to_string();
    let len = question.chars().count();
    if len < 3 {
        return Err(AppError::validation(vec![validation_detail(
            "question",
            "Câu hỏi quá ngắn",
        )]));
    }
    if len > 2000 {
        return Err(AppError::validation(vec![validation_detail(
            "question",
            "Câu hỏi quá dài",
        )]));
    }
    Ok(question)
}

fn summary_not_ready_error(summary: &SummaryDoc) -> AppError {
    let message = if summary.status == "processing" {
        "Bài đang được tóm tắt, vui lòng chờ thêm.".to_string()
    } else {
        format!(
            "Bản tóm tắt lỗi: {}",
            if summary.error.is_empty() {
                "không rõ nguyên nhân"
            } else {
                &summary.error
            }
        )
    };
    AppError::coded(StatusCode::CONFLICT, "SUMMARY_NOT_READY", message)
}

pub async fn ask_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<AskInput>,
) -> Result<impl IntoResponse, AppError> {
    let question = validate_question(payload.0?)?;
    let (summary, _paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if !summary.status.is_empty() && summary.status != "ready" {
        return Err(summary_not_ready_error(&summary));
    }
    quota::assert_quota(&state, auth.user_id, "ask").await?;
    let outcome = ask_about_paper(
        &state,
        &summary.content,
        &summary.source_text,
        &question,
        &summary.qa,
    )
    .await?;
    append_qa(&state, auth.user_id, summary.id, &question, &outcome.answer).await?;
    quota::record_call(&state, auth.user_id, "ask", &outcome.usage).await?;
    Ok(Json(json!({ "data": {
        "answer": outcome.answer,
        "usage": outcome.usage.to_value(),
        "verification": outcome.verification,
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

pub async fn ask_stream_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<AskInput>,
) -> Result<impl IntoResponse, AppError> {
    let question = validate_question(payload.0?)?;
    let (summary, _paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if !summary.status.is_empty() && summary.status != "ready" {
        return Err(summary_not_ready_error(&summary));
    }
    quota::assert_quota(&state, auth.user_id, "ask").await?;
    let content = summary.content.clone();
    let source_text = summary.source_text.clone();
    let history = summary.qa.clone();
    let summary_id = summary.id;
    let user_id = auth.user_id;
    let (delta_tx, delta_rx) = mpsc::channel::<String>(64);
    let (done_tx, done_rx) =
        oneshot::channel::<Result<crate::ai::client::ChatResponse, AppError>>();
    let spawn_state = state.clone();
    let spawn_question = question.clone();
    tokio::spawn(async move {
        let result = ask_about_paper_stream(
            &spawn_state,
            &content,
            &source_text,
            &spawn_question,
            &history,
            delta_tx,
        )
        .await;
        let _ = done_tx.send(result);
    });
    let finalize_state = state.clone();
    let finalize_question = question.clone();
    let finalize_content = summary.content.clone();
    let finalize_source = summary.source_text.clone();
    let finalize: crate::ai::sse::Finalizer = Box::new(
        move |resp: crate::ai::client::ChatResponse| -> crate::ai::sse::FinalizeFuture {
            let state = finalize_state.clone();
            let question = finalize_question.clone();
            let content = finalize_content.clone();
            let source = finalize_source.clone();
            Box::pin(async move {
                let answer = resp.text.trim().to_string();
                append_qa(&state, user_id, summary_id, &question, &answer).await?;
                quota::record_call(&state, user_id, "ask", &resp.usage).await?;
                Ok(json!({
                    "answer": answer,
                    "usage": resp.usage.to_value(),
                    "model": resp.model,
                    "verification": qa_verification(&answer, &content, &source, 0),
                    "quota": quota::usage_value(&state, user_id).await?,
                }))
            })
        },
    );
    Ok(crate::ai::sse::build_sse_response(
        delta_rx, done_rx, finalize,
    ))
}

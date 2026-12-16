//! Chat AI theo ca cuon sach (module): gia su rieng cua tung cuon, doc toan bo
//! noi dung giao trinh cua cuon + bai nguoi doc dang mo. Tach khoi curriculum.rs
//! de giu file < 600 dong (cung ly do voi module_quiz.rs).

use axum::{
    extract::{Path, State},
    response::IntoResponse,
};
use serde_json::json;

use crate::{
    ai::{
        client::ChatOptions,
        quota,
        sse::{build_sse_response, spawn_chat_finalized},
    },
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    contract::ErrorDetail,
    error::AppError,
};

use super::{
    ai::{build_module_messages, validate_ask, ChatHistoryItem, LessonAskInput},
    curriculum::bundle_or_internal,
    data::{sorted_lessons, CURRICULUM_MODULES},
    module_quiz::validate_chapter_param,
};

#[derive(Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleAskInput {
    pub message: String,
    #[serde(default)]
    pub history: Option<Vec<ChatHistoryItem>>,
    #[serde(default)]
    pub chapter: Option<f64>,
    #[serde(default)]
    pub lesson: Option<String>,
}

fn validation(path: &str, message: impl Into<String>) -> AppError {
    AppError::validation(vec![ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }])
}

pub async fn module_ask_stream(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(key): Path<String>,
    payload: JsonBody<ModuleAskInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let chapter = validate_chapter_param(input.chapter)?;
    let lesson_slug = input
        .lesson
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let data = validate_ask(LessonAskInput {
        message: input.message,
        history: input.history,
    })?;
    let module_def = CURRICULUM_MODULES
        .iter()
        .find(|m| m.key == key)
        .ok_or_else(|| AppError::not_found("Không tìm thấy cuốn sách này"))?;
    let b = bundle_or_internal()?;
    let lessons: Vec<&super::data::Lesson> = sorted_lessons(b)
        .into_iter()
        .filter(|l| l.module_ == key)
        .collect();
    let focus = match &lesson_slug {
        Some(slug) => Some(
            *lessons
                .iter()
                .find(|l| &l.slug == slug)
                .ok_or_else(|| validation("lesson", "Bài học không thuộc cuốn sách này"))?,
        ),
        None => None,
    };
    if let Some(no) = chapter {
        if !lessons.iter().any(|l| l.chapter == no) {
            return Err(validation(
                "chapter",
                format!("Chương {no} không tồn tại trong cuốn này"),
            ));
        }
    }
    quota::assert_quota(&state, auth.user_id, "curriculum").await?;
    let messages = build_module_messages(module_def, &lessons, focus, &data.message, &data.history);
    let opts = ChatOptions {
        max_tokens: 4000,
        temperature: 0.35,
        reasoning_effort: Some("low".to_string()),
        ..Default::default()
    };
    let mut evidence_ids: Vec<String> = Vec::new();
    for lesson in &lessons {
        for id in &lesson.related.evidence {
            if !evidence_ids.contains(id) {
                evidence_ids.push(id.clone());
            }
        }
    }
    evidence_ids.truncate(20);
    let user_id = auth.user_id;
    let finalize_state = state.clone();
    let finalize: crate::ai::sse::Finalizer = Box::new(
        move |resp: crate::ai::client::ChatResponse| -> crate::ai::sse::FinalizeFuture {
            let state = finalize_state.clone();
            let evidence_ids = evidence_ids.clone();
            Box::pin(async move {
                quota::record_call(&state, user_id, "curriculum", &resp.usage).await?;
                Ok(json!({
                    "answer": resp.text.trim(),
                    "model": resp.model,
                    "usage": resp.usage.to_value(),
                    "evidence": crate::ai::prompts::evidence_refs_value(&evidence_ids),
                    "quota": quota::usage_value(&state, user_id).await?,
                }))
            })
        },
    );
    let (delta_rx, done_rx) = spawn_chat_finalized(state.clone(), messages, opts, finalize);
    Ok(build_sse_response(delta_rx, done_rx))
}

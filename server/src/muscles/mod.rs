//! Chat giai phau 3D (muscles/anatomy): server tu resolve cau truc tu du lieu nhung, khong tin client.

pub mod prompt;

use std::collections::HashMap;
use std::sync::OnceLock;

use axum::{
    extract::State, http::StatusCode, middleware, response::IntoResponse, routing::post, Json,
    Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, ChatOptions},
        quota,
        sse::{build_sse_response, spawn_chat_finalized},
    },
    app::AppState,
    auth::{account::get_user, extract::AuthUser, store::age_of, validation::JsonBody},
    contract::ErrorDetail,
    error::AppError,
};

#[derive(Debug, Clone, Deserialize)]
pub struct MuscleEntry {
    pub vi: String,
    pub en: String,
    pub group: String,
    #[serde(rename = "fn", default)]
    pub fn_: String,
    #[serde(default)]
    pub exercises: Vec<String>,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct GroupEntry {
    #[serde(default)]
    pub vi: String,
    #[serde(default)]
    pub en: String,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Deserialize)]
pub(super) struct MuscleData {
    muscles: HashMap<String, MuscleEntry>,
    groups: HashMap<String, GroupEntry>,
    #[serde(rename = "kindLabels", default)]
    kind_labels: HashMap<String, String>,
    bones: HashMap<String, Value>,
    connective: HashMap<String, Value>,
}

static DATA: OnceLock<MuscleData> = OnceLock::new();

pub fn init() -> Result<(), String> {
    let _ = data();
    Ok(())
}

pub(super) fn data() -> &'static MuscleData {
    DATA.get_or_init(|| {
        serde_json::from_str(include_str!("data.json")).expect("parse muscles/data.json")
    })
}

fn anatomy_entries() -> Vec<Value> {
    let d = data();
    let mut out: Vec<Value> = Vec::new();
    let mut bone_ids: Vec<&String> = d.bones.keys().collect();
    bone_ids.sort();
    for id in bone_ids {
        out.push(d.bones[id].clone());
    }
    let mut conn_ids: Vec<&String> = d.connective.keys().collect();
    conn_ids.sort();
    for id in conn_ids {
        out.push(d.connective[id].clone());
    }
    out
}

fn anatomy_for_muscle(slug: &str) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    for entry in anatomy_entries() {
        let attachments = entry
            .get("attachments")
            .and_then(|a| a.as_array())
            .cloned()
            .unwrap_or_default();
        if attachments.iter().any(|a| a.as_str() == Some(slug)) {
            let id = entry
                .get("id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if out
                .iter()
                .any(|x| x.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
            {
                continue;
            }
            out.push(json!({
                "id": id,
                "vi": entry.get("vi").and_then(|v| v.as_str()).unwrap_or(""),
                "en": entry.get("en").and_then(|v| v.as_str()).unwrap_or(""),
                "kind": entry.get("kind").and_then(|v| v.as_str()).unwrap_or(""),
                "type": entry.get("type").and_then(|v| v.as_str()).unwrap_or(""),
            }));
        }
    }
    out
}

pub fn muscle_structure(slug: &str) -> Option<Value> {
    let d = data();
    let muscle = d.muscles.get(slug)?;
    let group = d.groups.get(&muscle.group);
    let group_vi = group.map(|g| g.vi.clone()).unwrap_or_default();
    let group_en = group.map(|g| g.en.clone()).unwrap_or_default();
    let mut functions: Vec<Value> = vec![Value::String(muscle.fn_.clone())];
    if let Some(g) = group {
        if !g.description.is_empty() {
            functions.push(Value::String(g.description.clone()));
        }
    }
    Some(json!({
        "kind": "muscle",
        "slug": slug,
        "vi": muscle.vi,
        "en": muscle.en,
        "group": muscle.group,
        "groupVi": group_vi,
        "groupEn": group_en.clone(),
        "region": group_vi,
        "description": muscle.fn_,
        "functions": functions,
        "exercises": muscle.exercises,
        "note": muscle.note,
        "relatedBones": anatomy_for_muscle(slug),
    }))
}

fn anatomy_value(entry: &Value) -> Value {
    let s = |k: &str| {
        entry
            .get(k)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let arr = |k: &str| entry.get(k).cloned().unwrap_or_else(|| json!([]));
    json!({
        "kind": s("kind"),
        "id": s("id"),
        "vi": s("vi"),
        "en": s("en"),
        "group": s("group"),
        "groupVi": s("groupVi"),
        "region": s("region"),
        "type": s("type"),
        "description": s("description"),
        "functions": arr("functions"),
        "training": s("training"),
        "clinical": s("clinical"),
        "attachments": arr("attachments"),
        "source": entry.get("source").cloned().unwrap_or(json!({})),
    })
}

pub fn anatomy_structure(id: &str) -> Option<Value> {
    let d = data();
    let entry = d.bones.get(id).or_else(|| d.connective.get(id))?;
    Some(anatomy_value(entry))
}

pub fn find_anatomy_by_name(name: &str) -> Option<Value> {
    let normalized = name.trim().to_lowercase();
    if normalized.is_empty() {
        return None;
    }
    for entry in anatomy_entries() {
        let en = entry.get("en").and_then(|v| v.as_str()).unwrap_or("");
        let vi = entry.get("vi").and_then(|v| v.as_str()).unwrap_or("");
        if en.to_lowercase() == normalized || vi.to_lowercase() == normalized {
            return Some(anatomy_value(&entry));
        }
    }
    None
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoryItem {
    pub role: String,
    pub content: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MuscleChatInput {
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub slug: Option<String>,
    #[serde(default)]
    pub id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    pub message: String,
    #[serde(default)]
    pub history: Option<Vec<HistoryItem>>,
}

#[derive(Debug, Clone)]
pub struct ValidatedChat {
    pub kind: String,
    pub slug: Option<String>,
    pub id: Option<String>,
    pub name: Option<String>,
    pub message: String,
    pub history: Vec<HistoryItem>,
}

fn valid_slug(s: &str) -> bool {
    s.len() >= 2
        && s.len() <= 80
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}

fn valid_fma(s: &str) -> bool {
    s.strip_prefix("FMA")
        .map(|rest| rest.len() >= 2 && rest.len() <= 12 && rest.chars().all(|c| c.is_ascii_digit()))
        .unwrap_or(false)
}

pub fn validate_chat(input: MuscleChatInput) -> Result<ValidatedChat, AppError> {
    let mut details: Vec<ErrorDetail> = Vec::new();
    let mut push = |path: &str, message: &str| {
        details.push(ErrorDetail {
            path: path.to_string(),
            message: message.to_string(),
        });
    };
    let kind = input.kind.clone().unwrap_or_else(|| "muscle".to_string());
    if !["muscle", "bone", "connective"].contains(&kind.as_str()) {
        push("kind", "kind không hợp lệ");
    }
    if let Some(slug) = &input.slug {
        if !valid_slug(slug.trim()) {
            push("slug", "Mã cơ không hợp lệ");
        }
    }
    if let Some(id) = &input.id {
        if !valid_fma(id.trim()) {
            push("id", "Mã FMA không hợp lệ");
        }
    }
    if let Some(name) = &input.name {
        if name.trim().chars().count() > 160 {
            push("name", "name tối đa 160 ký tự");
        }
    }
    let message = input.message.trim().to_string();
    if message.chars().count() < 2 {
        push("message", "Câu hỏi quá ngắn");
    } else if message.chars().count() > 1500 {
        push("message", "Câu hỏi tối đa 1.500 ký tự");
    }
    let history = input.history.clone().unwrap_or_default();
    if history.len() > 10 {
        push("history", "Tối đa 10 tin nhắn lịch sử");
    }
    for (i, item) in history.iter().enumerate() {
        if !["user", "assistant"].contains(&item.role.as_str()) {
            push(&format!("history[{i}].role"), "role không hợp lệ");
        }
        if item.content.chars().count() > 3000 {
            push(
                &format!("history[{i}].content"),
                "content tối đa 3000 ký tự",
            );
        }
    }
    if kind == "muscle" && input.slug.is_none() {
        push("slug", "Thiếu mã cơ");
    }
    if kind != "muscle" && input.id.is_none() && input.name.is_none() {
        push("id", "Thiếu mã FMA hoặc tên cấu trúc");
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    Ok(ValidatedChat {
        kind,
        slug: input.slug,
        id: input.id,
        name: input.name,
        message,
        history,
    })
}

pub fn resolve_structure(data: &ValidatedChat) -> Result<Value, AppError> {
    if data.kind == "muscle" {
        let slug = data.slug.clone().unwrap_or_default();
        return muscle_structure(&slug)
            .ok_or_else(|| AppError::bad_request("Không tìm thấy cơ đã chọn"));
    }
    let by_id = data.id.as_ref().and_then(|id| anatomy_structure(id.trim()));
    let found = by_id.or_else(|| {
        data.name
            .as_ref()
            .and_then(|name| find_anatomy_by_name(name))
    });
    found.ok_or_else(|| AppError::bad_request("Không tìm thấy cấu trúc giải phẫu đã chọn"))
}

use prompt::{build_messages, evidence_refs_value};

fn profile_value(user: &crate::auth::store::UserDoc) -> Value {
    json!({
        "age": age_of(user),
        "sex": user.profile.sex,
        "heightCm": user.profile.height_cm,
        "weightKg": user.profile.weight_kg,
        "activityLevel": user.profile.activity_level,
        "goal": user.profile.goal,
        "experience": user.profile.experience,
        "healthConditions": user.profile.health_conditions,
        "conditionNotes": user.profile.condition_notes,
    })
}

async fn complete_with_retry(
    state: &AppState,
    messages: &Value,
) -> Result<crate::ai::client::ChatResponse, AppError> {
    let opts = ChatOptions {
        max_tokens: 5000,
        temperature: 0.35,
        reasoning_effort: Some("low".to_string()),
        ..Default::default()
    };
    let response = chat_completion(state, messages.clone(), &opts).await?;
    if response.finish_reason == "length" {
        let opts2 = ChatOptions {
            max_tokens: 8000,
            temperature: 0.35,
            ..Default::default()
        };
        let mut retried = chat_completion(state, messages.clone(), &opts2).await?;
        retried.usage.add(&response.usage);
        return Ok(retried);
    }
    Ok(response)
}

pub async fn chat_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<MuscleChatInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_chat(payload.0?)?;
    let structure = resolve_structure(&data)?;
    let user = get_user(&state, auth.user_id).await?;
    quota::assert_quota(&state, auth.user_id, "muscle").await?;
    let messages = build_messages(
        &structure,
        &data.message,
        &data.history,
        &profile_value(&user),
    );
    let result = complete_with_retry(&state, &messages).await?;
    quota::record_call(&state, auth.user_id, "muscle", &result.usage).await?;
    Ok(Json(json!({ "data": {
        "answer": result.text.trim(),
        "model": result.model,
        "usage": result.usage.to_value(),
        "evidence": evidence_refs_value(),
        "structure": structure,
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

pub async fn chat_stream_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<MuscleChatInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_chat(payload.0?)?;
    let structure = resolve_structure(&data)?;
    let user = get_user(&state, auth.user_id).await?;
    quota::assert_quota(&state, auth.user_id, "muscle").await?;
    let messages = build_messages(
        &structure,
        &data.message,
        &data.history,
        &profile_value(&user),
    );
    let opts = ChatOptions {
        max_tokens: 4000,
        temperature: 0.35,
        reasoning_effort: Some("low".to_string()),
        ..Default::default()
    };
    let user_id = auth.user_id;
    let finalize_state = state.clone();
    let finalize: crate::ai::sse::Finalizer = Box::new(
        move |resp: crate::ai::client::ChatResponse| -> crate::ai::sse::FinalizeFuture {
            let state = finalize_state.clone();
            let structure = structure.clone();
            Box::pin(async move {
                quota::record_call(&state, user_id, "muscle", &resp.usage).await?;
                Ok(json!({
                    "answer": resp.text.trim(),
                    "model": resp.model,
                    "usage": resp.usage.to_value(),
                    "evidence": evidence_refs_value(),
                    "structure": structure,
                    "quota": quota::usage_value(&state, user_id).await?,
                }))
            })
        },
    );
    let _ = StatusCode::OK;
    let (delta_rx, done_rx) = spawn_chat_finalized(state.clone(), messages, opts, finalize);
    Ok(build_sse_response(delta_rx, done_rx))
}

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer = middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route("/muscles/chat", post(chat_handler).layer(ai_layer.clone()))
        .route(
            "/muscles/chat/stream",
            post(chat_stream_handler).layer(ai_layer),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_muscle_and_anatomy() {
        init().expect("data hop le");
        let m = muscle_structure("pectoralis-major").expect("co ton tai");
        assert_eq!(m["kind"], "muscle");
        assert_eq!(m["vi"], "Cơ ngực lớn");
        let b = anatomy_structure("FMA24474").expect("xuong ton tai");
        assert_eq!(b["kind"], "bone");
        let by_name = find_anatomy_by_name("Femur").expect("tra theo ten");
        assert_eq!(by_name["id"], "FMA24474");
    }
}

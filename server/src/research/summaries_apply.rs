//! De xuat ap dung bai nghien cuu vao giao an (tach tu summaries.rs).

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use bson::oid::ObjectId;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, ChatOptions, Usage},
        jsonx, quota,
    },
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use super::reader::get_summary_for_user;
use super::summaries::validation_detail;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyPlanInput {
    #[serde(rename = "programId")]
    pub program_id: String,
}

const FIELD_LIMITS: [(&str, f64, f64); 4] = [
    ("sets", 1.0, 20.0),
    ("targetRir", 0.0, 5.0),
    ("repMin", 1.0, 30.0),
    ("repMax", 1.0, 30.0),
];

pub async fn propose_plan_changes(
    state: &AppState,
    content: &Value,
    program: &crate::training::doc::ProgramDoc,
) -> Result<(Value, Usage), AppError> {
    let program_payload: Vec<Value> = program
        .days
        .iter()
        .map(|day| {
            json!({
                "dayName": day.name,
                "exercises": day.exercises.iter().map(|e| json!({
                    "name": e.name,
                    "muscleGroup": e.muscle_group,
                    "sets": e.sets,
                    "repRange": e.rep_range,
                    "targetRir": e.target_rir,
                })).collect::<Vec<_>>(),
            })
        })
        .collect();
    let system = "Bạn là huấn luyện viên đọc nghiên cứu và đề xuất chỉnh giáo án một cách thận trọng.\n- Chỉ dùng kết luận trong bản tóm tắt được cung cấp. Không thêm kiến thức ngoài.\n- Chỉ đề xuất từ applicationSupported/practicalTakeaways; KHÔNG dùng applicationHypothesis (chưa được đo).\n- Chỉ đề xuất thay đổi cho ngày/bài CÓ THẬT trong giáo án (đúng tên).\n- Chỉ dùng 4 field: \"sets\", \"targetRir\", \"repMin\", \"repMax\".\n- Giới hạn: sets 1-20, targetRir 0-5, repMin/repMax 1-30.\n- Thay đổi nhỏ, bảo thủ (tối đa ±2 set, ±1 RIR, ±2 rep). Không thay đổi nếu bằng chứng yếu hoặc không liên quan.\n- Tối đa 5 thay đổi. Nếu không nên đổi, trả changes rỗng và noChangeReason.\n- Trả về CHỈ JSON:\n{\"rationale\":\"...\",\"changes\":[{\"dayName\":\"...\",\"exerciseName\":\"...\",\"field\":\"sets\",\"after\":4,\"reason\":\"...\"}],\"noChangeReason\":\"...\"}";
    let limitations_value: Vec<String> = {
        let plain = jsonx::str_array(content.get("limitations"));
        if !plain.is_empty() {
            plain
        } else {
            jsonx::str_array(content.pointer("/limitationsStructured/authors"))
                .into_iter()
                .chain(jsonx::str_array(
                    content.pointer("/limitationsStructured/ai"),
                ))
                .collect()
        }
    };
    let user_content = format!(
        "PLAN_ADVISOR\nBẢN TÓM TẮT NGHIÊN CỨU:\n{}\n\nGIÁO ÁN HIỆN TẠI:\n{}",
        json!({
            "tldr": content.get("tldr"),
            "practicalTakeaways": content.get("practicalTakeaways"),
            "applicationSupported": content.pointer("/application/supported"),
            "applicationHypothesis": content.pointer("/application/hypothesis"),
            "whoItDoesNotApplyTo": content.get("whoItDoesNotApplyTo"),
            "evidenceAxes": content.get("evidenceAxes"),
            "evidenceLevel": content.get("evidenceLevel"),
            "limitations": limitations_value,
        }),
        serde_json::to_value(&program_payload).unwrap_or(Value::Null)
    );
    let opts = ChatOptions {
        json: true,
        temperature: 0.1,
        max_tokens: 4000,
        reasoning_effort: Some("low".to_string()),
        ..Default::default()
    };
    let messages = json!([
        { "role": "system", "content": system },
        { "role": "user", "content": user_content },
    ]);
    let response = chat_completion(state, messages, &opts).await?;
    let parsed = jsonx::parse_json_loose(&response.text).map_err(|e| {
        AppError::coded(
            StatusCode::BAD_GATEWAY,
            "AI_INVALID_OUTPUT",
            format!("Đề xuất giáo án không hợp lệ: {e}"),
        )
    })?;
    let raw_changes = parsed
        .get("changes")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let mut changes: Vec<Value> = Vec::new();
    let mut skipped: Vec<Value> = Vec::new();
    for change in &raw_changes {
        let day_name = jsonx::get_str(change, "dayName").trim().to_string();
        let exercise_name = jsonx::get_str(change, "exerciseName").trim().to_string();
        let field = jsonx::get_str(change, "field").trim().to_string();
        let reason = jsonx::get_str(change, "reason").trim().to_string();
        let after_raw = match change.get("after") {
            Some(Value::Number(n)) => n.as_f64().unwrap_or(f64::NAN),
            Some(Value::String(s)) => s.trim().parse::<f64>().unwrap_or(f64::NAN),
            _ => f64::NAN,
        };
        let skip_entry = |skipped: &mut Vec<Value>, reason_text: &str| {
            let mut entry = change.clone();
            if let Value::Object(obj) = &mut entry {
                obj.insert("reason".to_string(), Value::String(reason_text.to_string()));
            }
            skipped.push(entry);
        };
        let Some(day) = program.days.iter().find(|d| d.name == day_name) else {
            skip_entry(&mut skipped, "Không tìm thấy ngày/bài trong giáo án");
            continue;
        };
        let Some(exercise) = day.exercises.iter().find(|e| e.name == exercise_name) else {
            skip_entry(&mut skipped, "Không tìm thấy ngày/bài trong giáo án");
            continue;
        };
        let Some((_, limit_min, limit_max)) =
            FIELD_LIMITS.iter().find(|(name, _, _)| *name == field)
        else {
            skip_entry(&mut skipped, "Giá trị ngoài giới hạn cho phép");
            continue;
        };
        if !after_raw.is_finite() || after_raw < *limit_min || after_raw > *limit_max {
            skip_entry(&mut skipped, "Giá trị ngoài giới hạn cho phép");
            continue;
        }
        let before: f64 = match field.as_str() {
            "repMin" => exercise.rep_range.min as f64,
            "repMax" => exercise.rep_range.max as f64,
            "targetRir" => exercise.target_rir,
            _ => exercise.sets as f64,
        };
        let after = after_raw.round();
        let mut next_min = exercise.rep_range.min as f64;
        let mut next_max = exercise.rep_range.max as f64;
        if field == "repMin" {
            next_min = after;
        }
        if field == "repMax" {
            next_max = after;
        }
        if next_min > next_max {
            skip_entry(&mut skipped, "repMin không được lớn hơn repMax");
            continue;
        }
        if before == after {
            skip_entry(&mut skipped, "Không thay đổi");
            continue;
        }
        changes.push(json!({
            "dayName": day.name,
            "exerciseName": exercise.name,
            "field": field,
            "before": if before.fract() == 0.0 { json!(before as i64) } else { json!(before) },
            "after": after as i64,
            "reason": reason,
        }));
    }
    changes.truncate(8);
    Ok((
        json!({
            "rationale": jsonx::get_str(&parsed, "rationale"),
            "noChangeReason": jsonx::get_str(&parsed, "noChangeReason"),
            "changes": changes,
            "skipped": skipped,
        }),
        response.usage,
    ))
}

pub async fn apply_to_plan_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<ApplyPlanInput>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    ObjectId::parse_str(input.program_id.trim()).map_err(|_| {
        AppError::validation(vec![validation_detail("programId", "ID không hợp lệ")])
    })?;
    let (summary, _paper) = get_summary_for_user(&state, auth.user_id, &id).await?;
    if !summary.status.is_empty() && summary.status != "ready" {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "SUMMARY_NOT_READY",
            "Bài chưa tóm tắt xong, không thể áp dụng vào giáo án.",
        ));
    }
    if summary.based_on != "fulltext" {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "FULLTEXT_REQUIRED",
            "Bản tóm tắt này chỉ dựa trên abstract nên không thể áp dụng vào giáo án. Hãy tạo bản mới từ toàn văn/PDF.",
        ));
    }
    if summary.effective_needs_review() {
        return Err(AppError::coded(
            StatusCode::CONFLICT,
            "SUMMARY_NEEDS_REVIEW",
            "Bản tóm tắt chưa qua kiểm tra tự động. Hãy tạo lại, hoặc bấm \"Đã đối chiếu PDF gốc\" trong trang đọc trước khi áp dụng vào giáo án.",
        ));
    }
    let program =
        crate::training::service::get_program(&state, auth.user_id, &input.program_id).await?;
    quota::assert_quota(&state, auth.user_id, "apply").await?;
    let (proposal, usage) = propose_plan_changes(&state, &summary.content, &program).await?;
    quota::record_call(&state, auth.user_id, "apply", &usage).await?;
    let program_dto = crate::training::doc::program_to_dto(&program);
    Ok(Json(json!({ "data": {
        "proposal": proposal,
        "program": {
            "_id": program_dto.id,
            "name": program_dto.name,
            "days": program_dto.days,
        },
        "quota": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

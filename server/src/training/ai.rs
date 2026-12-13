//! AI giao an: goi y AI (co fallback quy tac) + danh gia giao an (port planCoach.js cu).

use std::collections::HashMap;

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use bson::oid::ObjectId;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, ChatOptions, Usage},
        jsonx, quota,
    },
    app::AppState,
    auth::{account::get_user, extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use super::{
    doc::{evaluations_coll, PlanEvaluationDoc},
    health::{condition_label, is_exercise_avoided, CONDITIONS},
    metrics::{
        compute_program_metrics, grade_for_score, MetricsDay, MetricsExercise, MetricsProgram,
    },
    service::list_exercises,
    suggest::suggest_program,
    validation::{validate_suggest, SuggestInput, SuggestParams},
};

pub const PLAN_EVIDENCE_IDS: [&str; 6] = ["E1", "E2", "E4", "E5", "E6", "E8"];

fn evidence_ids_owned() -> Vec<String> {
    PLAN_EVIDENCE_IDS.iter().map(|s| s.to_string()).collect()
}

fn filter_evidence_ids(ids: &[Value]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for v in ids {
        if let Some(s) = v.as_str() {
            if PLAN_EVIDENCE_IDS.contains(&s) && !out.iter().any(|x| x == s) {
                out.push(s.to_string());
            }
        }
    }
    out
}

fn health_section(conditions: &[String], notes: &str) -> String {
    let picked: Vec<&crate::training::health::ConditionInfo> = conditions
        .iter()
        .filter_map(|key| CONDITIONS.iter().find(|c| c.key == key.as_str()))
        .collect();
    if picked.is_empty() && notes.trim().is_empty() {
        return String::new();
    }
    let mut lines: Vec<String> = vec![
        "TÌNH TRẠNG SỨC KHỎE CỦA NGƯỜI DÙNG (bắt buộc cá nhân hóa, ưu tiên hơn quy tắc volume):"
            .to_string(),
    ];
    for item in picked {
        lines.push(format!(
            "- {}: tránh các bài có trong danh sách chống chỉ định.",
            item.vi
        ));
    }
    if !notes.trim().is_empty() {
        lines.push(format!("- Ghi chú thêm: {notes}"));
    }
    lines.push("- Không chẩn đoán hay điều trị; không hứa hết đau. Nêu giới hạn và khuyên gặp bác sĩ/PT chuyên môn trước khi tập nặng.".to_string());
    lines.push(String::new());
    lines.join("\n")
}

fn with_safety_cautions(
    cautions: Vec<String>,
    conditions: &[String],
    removed: &[String],
) -> Vec<String> {
    let mut list = cautions;
    if !removed.is_empty() {
        let labels: Vec<&str> = conditions.iter().map(|c| condition_label(c)).collect();
        let mut unique_removed: Vec<String> = Vec::new();
        for r in removed {
            if !unique_removed.contains(r) {
                unique_removed.push(r.clone());
            }
        }
        list.push(format!(
            "Đã loại {} bài ({}) vì không phù hợp với {}.",
            removed.len(),
            unique_removed.join(", "),
            labels.join(", ")
        ));
    }
    if !conditions.is_empty() {
        list.push(
            "Giáo án cần bác sĩ/PT chuyên môn duyệt lại trước khi áp dụng vì có bệnh nền."
                .to_string(),
        );
    }
    dedupe_strings(list, 8)
}

fn dedupe_strings(items: Vec<String>, limit: usize) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for item in items {
        let item = item.trim().to_string();
        if !item.is_empty() && !out.contains(&item) {
            out.push(item);
        }
        if out.len() >= limit {
            break;
        }
    }
    out
}

fn clamp_f64(v: f64, min: f64, max: f64, fallback: f64) -> f64 {
    if !v.is_finite() {
        fallback
    } else {
        v.clamp(min, max)
    }
}

fn normalize_name(value: &str) -> String {
    value.trim().to_lowercase()
}

/// Sinh de xuat giao an bang AI; loi AI thi fallback quy tac nhu ban cu.
pub async fn generate_plan_proposal(
    state: &AppState,
    profile: &Value,
    params: &SuggestParams,
    conditions: &[String],
    condition_notes: &str,
) -> Result<Value, AppError> {
    let exercises = list_exercises(state, None, None, None).await?;
    let mut allowed: std::collections::HashSet<String> = params.equipment.iter().cloned().collect();
    allowed.insert("bodyweight".to_string());
    let usable: Vec<&crate::training::doc::ExerciseDoc> = if params.equipment.is_empty() {
        exercises.iter().collect()
    } else {
        exercises
            .iter()
            .filter(|e| e.equipment.iter().any(|eq| allowed.contains(eq)))
            .collect()
    };
    let exercise_list: Vec<Value> = usable
        .iter()
        .map(|e| {
            json!({
                "name": e.name_vi,
                "muscles": e.primary_muscles,
                "equipment": e.equipment,
                "compound": e.is_compound,
            })
        })
        .collect();
    let health = health_section(conditions, condition_notes);
    let evidence_text = crate::ai::prompts::format_evidence(&evidence_ids_owned());
    let prompt = format!(
        "Bạn là huấn luyện viên lập giáo án dựa trên bằng chứng. Nhiệm vụ GENERATE_PLAN.\nQUY TẮC:\n- Chỉ chọn bài tập trong DANH SÁCH BÀI TẬP cho sẵn, dùng đúng tên.\n- Volume mục tiêu 10-20 set/nhóm cơ/tuần; mỗi nhóm cơ chính 2 lần/tuần; compound ưu tiên đầu buổi.\n- RIR 1-3; rest 90-180 giây cho compound, 60-90 giây cho isolation.\n- Số ngày đúng yêu cầu; mỗi buổi tối đa 7 bài.\n- Phân bổ cân bằng push/pull và upper/lower; có deloadEveryWeeks 4-8.\n- Cá nhân hóa theo mục tiêu, trình độ, dụng cụ và thời gian.\n- Chỉ dùng bằng chứng dưới đây, trích ID [E1]... trong evidenceIds.\n\n{health}\n{evidence_text}\n\nHỒ SƠ: {profile}\nYÊU CẦU: {}\nDANH SÁCH BÀI TẬP: {}\n\nTrả CHỈ JSON:\n{{\"name\":\"...\",\"split\":\"full_body|upper_lower|ppl|custom\",\"days\":[{{\"name\":\"...\",\"exercises\":[{{\"name\":\"...\",\"sets\":3,\"repMin\":8,\"repMax\":12,\"targetRir\":2,\"restSec\":120}}]}}],\"rationale\":\"...\",\"evidenceIds\":[\"E1\"],\"cautions\":[\"...\"]}}",
json!({
            "name": params.name,
            "goal": params.goal,
            "experience": params.experience,
            "daysPerWeek": params.days_per_week,
            "equipment": params.equipment,
            "sessionMinutes": params.session_minutes,
            "healthConditions": conditions,
            "conditionNotes": condition_notes,
        }),
        serde_json::to_value(&exercise_list).unwrap_or(Value::Null),
    );
    let ai_attempt = async {
        let opts = ChatOptions {
            json: true,
            max_tokens: 12000,
            temperature: 0.2,
            reasoning_effort: Some("low".to_string()),
            timeout_ms: Some(240000),
            ..Default::default()
        };
        let messages = json!([
            { "role": "system", "content": "Bạn là huấn luyện viên thể hình lập giáo án có căn cứ. Trả JSON hợp lệ." },
            { "role": "user", "content": prompt },
        ]);
        let response = chat_completion(state, messages, &opts).await?;
        let parsed = jsonx::parse_json_loose(&response.text)
            .map_err(|e| AppError::coded(StatusCode::BAD_GATEWAY, "AI_INVALID_OUTPUT", e))?;
        let by_name: HashMap<String, &crate::training::doc::ExerciseDoc> = exercises
            .iter()
            .map(|e| (normalize_name(&e.name_vi), e))
            .collect();
        let mut removed: Vec<String> = Vec::new();
        let mut days: Vec<Value> = Vec::new();
        let raw_days = parsed
            .get("days")
            .and_then(|d| d.as_array())
            .cloned()
            .unwrap_or_default();
        for day in raw_days.iter().take(7) {
            let day_name: String = jsonx::get_str(day, "name")
                .trim()
                .chars()
                .take(80)
                .collect();
            let raw_exercises = day
                .get("exercises")
                .and_then(|x| x.as_array())
                .cloned()
                .unwrap_or_default();
            let mut day_exercises: Vec<Value> = Vec::new();
            for ex in raw_exercises.iter() {
                let Some(found) = by_name.get(&normalize_name(jsonx::get_str(ex, "name"))) else {
                    continue;
                };
                if is_exercise_avoided(&found.name_en, &found.name_vi, conditions) {
                    removed.push(found.name_vi.clone());
                    continue;
                }
                let rep_min_raw = jsonx::get_f64(ex, "repMin");
                let rep_max_raw = jsonx::get_f64(ex, "repMax");
                let rep_min = clamp_f64(rep_min_raw.min(rep_max_raw), 1.0, 30.0, 8.0) as i64;
                let rep_max = clamp_f64(rep_max_raw.max(rep_min_raw), 1.0, 30.0, 12.0)
                    .max(rep_min as f64) as i64;
                day_exercises.push(json!({
                    "exerciseId": found.id.to_hex(),
                    "name": found.name_vi,
                    "muscleGroup": found.primary_muscles.first().cloned().unwrap_or_default(),
                    "sets": clamp_f64(jsonx::get_f64(ex, "sets"), 1.0, 20.0, 3.0) as i64,
                    "repRange": { "min": rep_min, "max": rep_max },
                    "targetRir": clamp_f64(jsonx::get_f64(ex, "targetRir"), 0.0, 5.0, 2.0),
                    "restSec": clamp_f64(jsonx::get_f64(ex, "restSec"), 30.0, 300.0, 120.0) as i64,
                }));
                if day_exercises.len() >= 7 {
                    break;
                }
            }
            days.push(json!({ "name": day_name, "exercises": day_exercises }));
        }
        let total: usize = days
            .iter()
            .filter_map(|d| {
                d.get("exercises")
                    .and_then(|e| e.as_array())
                    .map(|a| a.len())
            })
            .sum();
        if days.is_empty() || total < 3 {
            return Err(AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_PLAN_EMPTY",
                "AI không trả về đủ bài tập hợp lệ",
            ));
        }
        let split_raw = jsonx::get_str(&parsed, "split");
        let split = if ["full_body", "upper_lower", "ppl", "custom"].contains(&split_raw) {
            split_raw.to_string()
        } else {
            "custom".to_string()
        };
        let evidence_ids = filter_evidence_ids(
            parsed
                .get("evidenceIds")
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default()
                .as_slice(),
        );
        let name = {
            let n = jsonx::get_str(&parsed, "name").trim();
            if n.is_empty() {
                "Giáo án AI đề xuất".to_string()
            } else {
                n.chars().take(160).collect()
            }
        };
        let result = json!({
            "source": "ai",
            "name": name,
            "split": split,
            "daysPerWeek": days.len(),
            "days": days,
            "rationale": jsonx::get_str(&parsed, "rationale"),
            "cautions": with_safety_cautions(
                jsonx::str_array(parsed.get("cautions")),
                conditions,
                &removed,
            ),
            "evidence": crate::ai::prompts::evidence_refs_value(&evidence_ids),
            "model": response.model.clone(),
            "usage": response.usage.to_value(),
        });
        Ok::<Value, AppError>(result)
    };
    match ai_attempt.await {
        Ok(result) => Ok(result),
        Err(error) => {
            let mut fb_params = params.clone();
            fb_params.health_conditions = conditions.to_vec();
            fb_params.condition_notes = condition_notes.to_string();
            let fallback = suggest_program(state, &fb_params).await?;
            let mut cautions: Vec<String> =
                vec![format!("AI plan không hợp lệ: {}", error.message())];
            if fallback.missing_slots > 0 {
                cautions.push(format!(
                    "Một số slot bị bỏ trống vì không có bài phù hợp dụng cụ đã chọn ({} slot).",
                    fallback.missing_slots
                ));
            }
            let days_value = serde_json::to_value(&fallback.days).unwrap_or(Value::Array(vec![]));
            Ok(json!({
                "source": "fallback",
                "name": params.name.clone().unwrap_or_else(|| fallback.split_label.clone()),
                "split": fallback.split,
                "daysPerWeek": fallback.days_per_week,
                "days": days_value,
                "rationale": "AI không trả về giáo án hợp lệ nên hệ thống dùng quy tắc nội bộ (volume 10-20 set, 2 lần/nhóm cơ, ưu tiên compound).",
                "cautions": with_safety_cautions(cautions, conditions, &[]),
                "evidence": crate::ai::prompts::evidence_refs_value(&["E1".into(), "E2".into(), "E6".into()]),
                "model": "rule-based",
                "usage": Value::Null,
            }))
        }
    }
}

fn usage_from_value(v: &Value) -> Usage {
    Usage {
        input: jsonx::get_i64(v, "input"),
        output: jsonx::get_i64(v, "output"),
        cost: jsonx::get_f64(v, "cost"),
    }
}

pub async fn ai_suggest_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<SuggestInput>,
) -> Result<impl IntoResponse, AppError> {
    let params = validate_suggest(payload.0?)?;
    let user = get_user(&state, auth.user_id).await?;
    let conditions: Vec<String> = if params.health_conditions.is_empty() {
        user.profile.health_conditions.clone()
    } else {
        params.health_conditions.clone()
    };
    let condition_notes: String = if params.condition_notes.trim().is_empty() {
        user.profile.condition_notes.clone()
    } else {
        params.condition_notes.clone()
    };
    quota::assert_quota(&state, auth.user_id, "apply").await?;
    let profile = json!({
        "sex": user.profile.sex,
        "heightCm": user.profile.height_cm,
        "weightKg": user.profile.weight_kg,
        "activityLevel": user.profile.activity_level,
        "goal": params.goal,
        "experience": params.experience,
        "healthConditions": conditions,
        "conditionNotes": condition_notes,
    });
    let mut result =
        generate_plan_proposal(&state, &profile, &params, &conditions, &condition_notes).await?;
    let usage = result
        .get("usage")
        .filter(|u| !u.is_null())
        .map(usage_from_value)
        .unwrap_or_default();
    quota::record_call(&state, auth.user_id, "apply", &usage).await?;
    if let Value::Object(obj) = &mut result {
        if let Some(name) = &params.name {
            obj.insert("name".to_string(), Value::String(name.clone()));
        }
        obj.insert("goal".to_string(), Value::String(params.goal.clone()));
        obj.insert(
            "experience".to_string(),
            Value::String(params.experience.clone()),
        );
        obj.insert(
            "equipment".to_string(),
            serde_json::to_value(&params.equipment).unwrap_or(json!([])),
        );
        obj.insert(
            "healthConditions".to_string(),
            serde_json::to_value(&conditions).unwrap_or(json!([])),
        );
        obj.insert(
            "conditionNotes".to_string(),
            Value::String(condition_notes.clone()),
        );
        let rationale = obj
            .get("rationale")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        obj.insert("notes".to_string(), Value::String(rationale));
    }
    let quota_value = quota::usage_value(&state, auth.user_id).await?;
    if let Value::Object(obj) = &mut result {
        obj.insert("quota".to_string(), quota_value);
    }
    Ok(Json(json!({ "data": result })))
}

/// Danh gia giao an bang AI (diem bang code, nhan xet tu AI).
pub async fn evaluate_program_ai(
    state: &AppState,
    program: &crate::training::doc::ProgramDoc,
    user: &crate::auth::store::UserDoc,
) -> Result<Value, AppError> {
    let exercises = list_exercises(state, None, None, None).await?;
    let exercise_map: HashMap<String, bool> = exercises
        .iter()
        .map(|e| (e.name_vi.clone(), e.is_compound))
        .collect();
    let metrics_program = MetricsProgram {
        days: program
            .days
            .iter()
            .map(|day| MetricsDay {
                exercises: day
                    .exercises
                    .iter()
                    .map(|e| MetricsExercise {
                        name: e.name.clone(),
                        muscle_group: e.muscle_group.clone(),
                        sets: e.sets as f64,
                        target_rir: Some(e.target_rir),
                        rep_range: Some((e.rep_range.min as f64, e.rep_range.max as f64)),
                    })
                    .collect(),
            })
            .collect(),
        days_per_week: Some(program.days.len() as f64),
        deload_every_weeks: program.deload_every_weeks.map(|v| v as f64),
    };
    let metrics = compute_program_metrics(&metrics_program, &exercise_map);
    let conditions = user.profile.health_conditions.clone();
    let health = health_section(&conditions, &user.profile.condition_notes);
    let program_value =
        serde_json::to_value(crate::training::doc::program_to_dto(program)).unwrap_or(Value::Null);
    let profile = json!({
        "sex": user.profile.sex,
        "age": crate::auth::store::age_of(user),
        "heightCm": user.profile.height_cm,
        "goal": program.goal,
        "experience": user.profile.experience,
        "healthConditions": conditions,
        "conditionNotes": user.profile.condition_notes,
    });
    let evidence_text = crate::ai::prompts::format_evidence(&evidence_ids_owned());
    let metrics_value = serde_json::to_value(&metrics).unwrap_or(Value::Null);
    let prompt = format!(
        "Bạn là chuyên gia đánh giá giáo án tập luyện dựa trên bằng chứng. Hãy đánh giá giáo án dưới đây, chỉ dùng các bằng chứng được cung cấp.\n- Không tự bịa số liệu; dùng đúng metrics.\n- Nêu điểm mạnh, vấn đề, đề xuất hành động cụ thể, ưu tiên.\n- Nếu người dùng có bệnh nền, kiểm tra rõ bài nào chống chỉ định và đề xuất bài thay thế.\n- Nếu đề xuất thay đổi, nêu rõ nên tăng/giảm set, tần suất, RIR, thời gian nghỉ.\n- Trích dẫn bằng ID [E1]... trong evidenceIds; chỉ dùng ID có trong danh sách.\n\n{health}\n{evidence_text}\n\nHỒ SƠ: {profile}\nGIÁO ÁN: {program_value}\nMETRICS: {metrics_value}\n\nTrả CHỈ JSON:\n{{\"headline\":\"...\",\"summary\":\"...\",\"strengths\":[\"...\"],\"issues\":[{{\"point\":\"...\",\"severity\":\"low|medium|high\",\"evidenceIds\":[\"E1\"]}}],\"recommendations\":[{{\"action\":\"...\",\"priority\":\"low|medium|high\",\"rationale\":\"...\",\"evidenceIds\":[\"E2\"]}}],\"caveats\":[\"...\"]}}"
    );
    let opts = ChatOptions {
        json: true,
        max_tokens: 9000,
        temperature: 0.2,
        reasoning_effort: Some("low".to_string()),
        timeout_ms: Some(240000),
        ..Default::default()
    };
    let messages = json!([
        { "role": "system", "content": "Bạn đánh giá giáo án thể hình dựa trên bằng chứng khoa học. Trả JSON hợp lệ." },
        { "role": "user", "content": prompt },
    ]);
    let response = chat_completion(state, messages, &opts).await?;
    let parsed = jsonx::parse_json_loose(&response.text).map_err(|e| {
        AppError::coded(
            StatusCode::BAD_GATEWAY,
            "AI_INVALID_OUTPUT",
            format!("Đánh giá giáo án không hợp lệ: {e}"),
        )
    })?;
    let clean_items = |items: Option<&Value>, text_key: &str, level_key: &str| -> Vec<Value> {
        let mut out: Vec<Value> = Vec::new();
        if let Some(arr) = items.and_then(|v| v.as_array()) {
            for item in arr {
                let level_raw = jsonx::get_str(item, level_key);
                let level = if ["low", "medium", "high"].contains(&level_raw) {
                    level_raw.to_string()
                } else {
                    "medium".to_string()
                };
                let ids = filter_evidence_ids(
                    item.get("evidenceIds")
                        .and_then(|v| v.as_array())
                        .cloned()
                        .unwrap_or_default()
                        .as_slice(),
                );
                let mut obj = json!({
                    text_key: jsonx::get_str(item, text_key),
                    level_key: level,
                    "evidenceIds": ids,
                });
                if text_key == "action" {
                    obj["rationale"] = Value::String(jsonx::get_str(item, "rationale").to_string());
                }
                out.push(obj);
            }
        }
        out
    };
    let issues = clean_items(parsed.get("issues"), "point", "severity");
    let recommendations = clean_items(parsed.get("recommendations"), "action", "priority");
    let mut used_ids: Vec<String> = Vec::new();
    for item in issues.iter().chain(recommendations.iter()) {
        if let Some(arr) = item.get("evidenceIds").and_then(|v| v.as_array()) {
            for id in filter_evidence_ids(arr) {
                if !used_ids.contains(&id) {
                    used_ids.push(id);
                }
            }
        }
    }
    let evidence_ids: Vec<String> = if used_ids.is_empty() {
        PLAN_EVIDENCE_IDS
            .iter()
            .take(4)
            .map(|s| s.to_string())
            .collect()
    } else {
        used_ids
    };
    let score = metrics.score;
    Ok(json!({
        "score": score,
        "grade": grade_for_score(score),
        "headline": jsonx::get_str(&parsed, "headline"),
        "summary": jsonx::get_str(&parsed, "summary"),
        "strengths": jsonx::str_array(parsed.get("strengths")),
        "issues": issues,
        "recommendations": recommendations,
        "caveats": jsonx::str_array(parsed.get("caveats")),
        "subscores": metrics.subscores,
        "metrics": metrics_value,
        "evidence": crate::ai::prompts::evidence_refs_value(&evidence_ids),
        "model": response.model.clone(),
        "usage": response.usage.to_value(),
    }))
}

pub async fn evaluate_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let program = crate::training::service::get_program(&state, auth.user_id, &id).await?;
    let user = get_user(&state, auth.user_id).await?;
    quota::assert_quota(&state, auth.user_id, "apply").await?;
    let result = evaluate_program_ai(&state, &program, &user).await?;
    let usage = result
        .get("usage")
        .map(usage_from_value)
        .unwrap_or_default();
    quota::record_call(&state, auth.user_id, "apply", &usage).await?;
    let now = crate::auth::store::now_dt();
    let saved = PlanEvaluationDoc {
        id: ObjectId::new(),
        user_id: auth.user_id,
        program_id: program.id,
        score: jsonx::get_f64(&result, "score"),
        grade: jsonx::get_str(&result, "grade").to_string(),
        content: result.clone(),
        model: jsonx::get_str(&result, "model").to_string(),
        created_at: Some(now),
        updated_at: Some(now),
    };
    evaluations_coll(&crate::auth::service::db(&state)?)
        .insert_one(&saved)
        .await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "evaluation": result, "id": saved.id.to_hex() } })),
    ))
}

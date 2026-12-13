//! Goi y giao an theo quy tac (khong AI) — tach tu service.rs.

use std::cmp::Reverse;
use std::collections::HashSet;

use serde::Serialize;

use crate::{app::AppState, error::AppError};

use super::{
    doc::{ExerciseDoc, RepRangeDoc},
    health::{condition_label, is_exercise_avoided},
    planner::{split_label, suggest_split},
    service::list_exercises,
    templates::{templates_for, Slot},
    validation::SuggestParams,
};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestExercise {
    pub exercise_id: Option<String>,
    pub name: String,
    pub muscle_group: String,
    pub sets: i64,
    pub rep_range: RepRangeDoc,
    pub target_rir: f64,
    pub rest_sec: i64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestDay {
    pub name: String,
    pub exercises: Vec<SuggestExercise>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SuggestResult {
    pub split: String,
    pub split_label: String,
    pub days_per_week: i64,
    pub days: Vec<SuggestDay>,
    pub equipment: Vec<String>,
    pub missing_slots: i64,
    pub notes: String,
}

fn pick_exercise(
    pool: &[ExerciseDoc],
    slot: &Slot,
    used: &HashSet<String>,
    allowed_equipment: &HashSet<String>,
) -> Option<ExerciseDoc> {
    let base: Vec<&ExerciseDoc> = pool
        .iter()
        .filter(|e| e.primary_muscles.iter().any(|m| m == slot.muscle))
        .collect();
    if base.is_empty() {
        return None;
    }
    let candidates: Vec<&ExerciseDoc> = match slot.category {
        Some(cat) => {
            let filtered: Vec<&ExerciseDoc> =
                base.iter().filter(|e| e.category == cat).copied().collect();
            if filtered.is_empty() {
                base.clone()
            } else {
                filtered
            }
        }
        None => base,
    };
    let with_equipment: Vec<&ExerciseDoc> = if !allowed_equipment.is_empty() {
        candidates
            .iter()
            .filter(|e| e.equipment.iter().any(|eq| allowed_equipment.contains(eq)))
            .copied()
            .collect()
    } else {
        candidates.clone()
    };
    if !allowed_equipment.is_empty() && with_equipment.is_empty() {
        return None;
    }
    let mut final_pool: Vec<&ExerciseDoc> = with_equipment
        .into_iter()
        .filter(|e| !used.contains(&e.slug))
        .collect();
    if final_pool.is_empty() {
        return None;
    }
    final_pool.sort_by_key(|e| Reverse(e.is_compound));
    Some(final_pool[0].clone())
}

fn prescription(exercise: &ExerciseDoc, goal: &str, experience: &str) -> SuggestExercise {
    let compound = exercise.is_compound;
    let sets = if compound {
        if experience == "beginner" {
            3
        } else {
            4
        }
    } else {
        3
    };
    let (rep_min, rep_max) = if compound {
        if goal == "cut" {
            (8, 12)
        } else {
            (6, 10)
        }
    } else if goal == "cut" {
        (12, 15)
    } else {
        (10, 15)
    };
    SuggestExercise {
        exercise_id: Some(exercise.id.to_hex()),
        name: exercise.name_vi.clone(),
        muscle_group: exercise
            .primary_muscles
            .first()
            .cloned()
            .unwrap_or_default(),
        sets,
        rep_range: RepRangeDoc {
            min: rep_min,
            max: rep_max,
        },
        target_rir: if experience == "beginner" { 3.0 } else { 2.0 },
        rest_sec: if compound { 120 } else { 90 },
    }
}

pub async fn suggest_program(
    state: &AppState,
    params: &SuggestParams,
) -> Result<SuggestResult, AppError> {
    let days = params.days_per_week;
    let split = suggest_split(days).to_string();
    let all = list_exercises(state, None, None, None).await?;
    let pool: Vec<ExerciseDoc> = if params.health_conditions.is_empty() {
        all
    } else {
        all.into_iter()
            .filter(|e| !is_exercise_avoided(&e.name_en, &e.name_vi, &params.health_conditions))
            .collect()
    };
    if pool.is_empty() {
        return Err(AppError::coded(
            axum::http::StatusCode::INTERNAL_SERVER_ERROR,
            "NO_EXERCISES",
            "Thư viện bài tập chưa được seed",
        ));
    }
    let mut allowed: HashSet<String> = if params.equipment.is_empty() {
        HashSet::new()
    } else {
        let mut s: HashSet<String> = params.equipment.iter().cloned().collect();
        s.insert("bodyweight".to_string());
        s
    };
    let max_exercises: usize = if params.session_minutes <= 45 {
        4
    } else if params.session_minutes <= 60 {
        5
    } else {
        6
    };
    let templates = templates_for(&split);
    let mut used: HashSet<String> = HashSet::new();
    let mut program_days: Vec<SuggestDay> = Vec::new();
    let mut missing_slots: i64 = 0;
    for index in 0..days as usize {
        let template = &templates[index % templates.len()];
        let mut exercises = Vec::new();
        for slot in template.slots.iter().take(max_exercises) {
            match pick_exercise(&pool, slot, &used, &allowed) {
                Some(exercise) => {
                    used.insert(exercise.slug.clone());
                    exercises.push(prescription(&exercise, &params.goal, &params.experience));
                }
                None => missing_slots += 1,
            }
        }
        let name = if index < templates.len() {
            template.label.to_string()
        } else {
            format!("{} {}", template.label, index + 1)
        };
        program_days.push(SuggestDay { name, exercises });
    }
    let mut notes = format!(
        "Gợi ý theo quy tắc: {days} buổi/tuần, {}, tối đa {max_exercises} bài/buổi. Mục tiêu volume 10-20 set/nhóm cơ/tuần.",
        split_label(&split)
    );
    if !params.health_conditions.is_empty() {
        let labels: Vec<&str> = params
            .health_conditions
            .iter()
            .map(|c| condition_label(c))
            .collect();
        notes.push_str(&format!(
            " Đã loại bài không phù hợp với: {}.",
            labels.join(", ")
        ));
    }
    if missing_slots > 0 {
        notes.push_str(&format!(
            " Có {missing_slots} slot bị bỏ trống vì không có bài phù hợp dụng cụ đã chọn; hãy thêm dụng cụ hoặc dùng \"Tự tạo giáo án\"."
        ));
    }
    let _ = &mut allowed;
    Ok(SuggestResult {
        split: split.clone(),
        split_label: split_label(&split).to_string(),
        days_per_week: days,
        days: program_days,
        equipment: params.equipment.clone(),
        missing_slots,
        notes,
    })
}

/* Program volume + apply changes */

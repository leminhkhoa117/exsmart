//! Validate workout/apply-changes (tach tu validation.rs de moi file duoi 600 dong).

use std::collections::HashMap;

use bson::oid::ObjectId;
use serde::Deserialize;

use crate::{contract::ErrorDetail, error::AppError};

use super::cardio::CARDIO_KEYS;
use super::validation::{
    check_enum, check_int, check_num, check_str, detail, parse_oid24, validation,
};

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkoutSetInput {
    pub exercise: String,
    #[serde(rename = "exerciseId", default)]
    pub exercise_id: Option<String>,
    #[serde(rename = "muscleGroup")]
    pub muscle_group: String,
    #[serde(rename = "weightKg")]
    pub weight_kg: f64,
    pub reps: f64,
    #[serde(default)]
    pub rir: Option<f64>,
    #[serde(default)]
    pub rpe: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkoutCreateInput {
    pub date: String,
    #[serde(rename = "programId", default)]
    pub program_id: Option<String>,
    #[serde(rename = "dayName", default)]
    pub day_name: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub activity: Option<String>,
    #[serde(rename = "distanceKm", default)]
    pub distance_km: Option<f64>,
    #[serde(default)]
    pub intensity: Option<String>,
    #[serde(rename = "caloriesBurned", default)]
    pub calories_burned: Option<f64>,
    #[serde(default)]
    pub sets: Option<Vec<WorkoutSetInput>>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(rename = "durationMin", default)]
    pub duration_min: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct VSet {
    pub exercise: String,
    pub exercise_id: Option<ObjectId>,
    pub muscle_group: String,
    pub weight_kg: f64,
    pub reps: i64,
    pub rir: Option<f64>,
    pub rpe: Option<f64>,
    pub notes: String,
}

fn validate_set(
    input: &WorkoutSetInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<VSet> {
    check_str(
        details,
        &format!("{path}.exercise"),
        &input.exercise,
        1,
        200,
    );
    check_str(
        details,
        &format!("{path}.muscleGroup"),
        &input.muscle_group,
        1,
        50,
    );
    let weight = check_num(
        details,
        &format!("{path}.weightKg"),
        input.weight_kg,
        0.0,
        1000.0,
    );
    let reps = check_int(details, &format!("{path}.reps"), input.reps, 0.0, 200.0);
    let rir = match input.rir {
        Some(v) => check_num(details, &format!("{path}.rir"), v, 0.0, 10.0),
        None => None,
    };
    let rpe = match input.rpe {
        Some(v) => check_num(details, &format!("{path}.rpe"), v, 1.0, 10.0),
        None => None,
    };
    let notes = input.notes.clone().unwrap_or_default();
    if notes.chars().count() > 300 {
        details.push(detail(&format!("{path}.notes"), "notes tối đa 300 ký tự"));
    }
    let exercise_id = match &input.exercise_id {
        Some(s) => parse_oid24(s, &format!("{path}.exerciseId"), details),
        None => None,
    };
    Some(VSet {
        exercise: input.exercise.trim().to_string(),
        exercise_id,
        muscle_group: input.muscle_group.trim().to_string(),
        weight_kg: weight?,
        reps: reps?,
        rir,
        rpe,
        notes,
    })
}

#[derive(Debug, Clone)]
pub struct ValidatedWorkout {
    pub date_key: String,
    pub date: bson::DateTime,
    pub program_id: Option<ObjectId>,
    pub day_name: String,
    pub kind: String,
    pub activity: Option<String>,
    pub distance_km: Option<f64>,
    pub intensity: String,
    pub calories_burned: Option<f64>,
    pub sets: Vec<VSet>,
    pub notes: String,
    pub duration_min: Option<i64>,
}

pub fn validate_workout_create(input: WorkoutCreateInput) -> Result<ValidatedWorkout, AppError> {
    let mut details = Vec::new();
    let date_parsed = crate::body::service::parse_date_key(&input.date);
    let date = match &date_parsed {
        Ok(d) => Some(*d),
        Err(e) => {
            details.push(detail("date", e.message()));
            None
        }
    };
    let kind = input.kind.clone().unwrap_or_else(|| "strength".to_string());
    check_enum(&mut details, "kind", &kind, &["strength", "cardio"]);
    if let Some(a) = &input.activity {
        check_enum(&mut details, "activity", a, CARDIO_KEYS);
    }
    if let Some(i) = &input.intensity {
        check_enum(
            &mut details,
            "intensity",
            i,
            &["light", "moderate", "vigorous"],
        );
    }
    let distance_km = match input.distance_km {
        Some(v) => check_num(&mut details, "distanceKm", v, 0.0, 1000.0),
        None => None,
    };
    let calories_burned = match input.calories_burned {
        Some(v) => check_num(&mut details, "caloriesBurned", v, 0.0, 20000.0),
        None => None,
    };
    let duration_min = match input.duration_min {
        Some(v) => check_int(&mut details, "durationMin", v, 0.0, 600.0),
        None => None,
    };
    if let Some(n) = &input.notes {
        if n.chars().count() > 2000 {
            details.push(detail("notes", "notes tối đa 2000 ký tự"));
        }
    }
    if let Some(dn) = &input.day_name {
        if dn.trim().chars().count() > 80 {
            details.push(detail("dayName", "dayName tối đa 80 ký tự"));
        }
    }
    let program_id = match &input.program_id {
        Some(s) => parse_oid24(s, "programId", &mut details),
        None => None,
    };
    let sets_in = input.sets.clone().unwrap_or_default();
    if sets_in.len() > 200 {
        details.push(detail("sets", "Tối đa 200 sets"));
    }
    let mut sets = Vec::new();
    for (i, st) in sets_in.iter().enumerate() {
        if let Some(v) = validate_set(st, &format!("sets[{i}]"), &mut details) {
            sets.push(v);
        }
    }
    if kind == "cardio" {
        if input.activity.is_none() {
            details.push(detail("activity", "Chọn loại vận động cho buổi cardio"));
        }
        if duration_min.is_none() && input.duration_min.is_none() {
            details.push(detail("durationMin", "Nhập thời gian vận động (phút)"));
        }
    } else if kind == "strength" && sets_in.is_empty() {
        details.push(detail("sets", "Cần ít nhất 1 set"));
    }

    match (details.is_empty(), date) {
        (true, Some(date_value)) => Ok(ValidatedWorkout {
            date_key: input.date.clone(),
            date: date_value,
            program_id,
            day_name: input
                .day_name
                .clone()
                .unwrap_or_default()
                .trim()
                .to_string(),
            kind,
            activity: input.activity.clone(),
            distance_km,
            intensity: input
                .intensity
                .clone()
                .unwrap_or_else(|| "moderate".to_string()),
            calories_burned,
            sets,
            notes: input.notes.clone().unwrap_or_default(),
            duration_min,
        }),
        _ => Err(validation(details)),
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkoutUpdateInput {
    #[serde(default)]
    pub sets: Option<Vec<WorkoutSetInput>>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(rename = "durationMin", default)]
    pub duration_min: Option<f64>,
    #[serde(rename = "dayName", default)]
    pub day_name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ValidatedWorkoutUpdate {
    pub sets: Option<Vec<VSet>>,
    pub notes: Option<String>,
    pub duration_min: Option<i64>,
    pub day_name: Option<String>,
}

pub fn validate_workout_update(
    input: WorkoutUpdateInput,
) -> Result<ValidatedWorkoutUpdate, AppError> {
    let mut details = Vec::new();
    let mut out = ValidatedWorkoutUpdate::default();
    if let Some(sets_in) = &input.sets {
        if sets_in.is_empty() || sets_in.len() > 200 {
            details.push(detail("sets", "sets phải từ 1 đến 200 phần tử"));
        }
        let mut sets = Vec::new();
        for (i, st) in sets_in.iter().enumerate() {
            if let Some(v) = validate_set(st, &format!("sets[{i}]"), &mut details) {
                sets.push(v);
            }
        }
        out.sets = Some(sets);
    }
    if let Some(notes) = &input.notes {
        if notes.chars().count() > 2000 {
            details.push(detail("notes", "notes tối đa 2000 ký tự"));
        }
        out.notes = Some(notes.clone());
    }
    if let Some(v) = input.duration_min {
        out.duration_min = check_int(&mut details, "durationMin", v, 0.0, 600.0);
    }
    if let Some(dn) = &input.day_name {
        if dn.trim().chars().count() > 80 {
            details.push(detail("dayName", "dayName tối đa 80 ký tự"));
        }
        out.day_name = Some(dn.trim().to_string());
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Clone, Default)]
pub struct WorkoutListFilter {
    pub from: Option<String>,
    pub to: Option<String>,
    pub program_id: Option<ObjectId>,
    pub kind: Option<String>,
    pub limit: Option<i64>,
}

pub fn parse_workout_list_query(
    query: &HashMap<String, String>,
) -> Result<WorkoutListFilter, AppError> {
    let mut details = Vec::new();
    let mut out = WorkoutListFilter::default();
    if let Some(v) = query.get("from") {
        match crate::body::service::parse_date_key(v) {
            Ok(_) => out.from = Some(v.clone()),
            Err(e) => details.push(detail("from", e.message())),
        }
    }
    if let Some(v) = query.get("to") {
        match crate::body::service::parse_date_key(v) {
            Ok(_) => out.to = Some(v.clone()),
            Err(e) => details.push(detail("to", e.message())),
        }
    }
    if let (Some(f), Some(t)) = (&out.from, &out.to) {
        if f > t {
            details.push(detail("", "from phải nhỏ hơn hoặc bằng to"));
        }
    }
    if let Some(v) = query.get("programId") {
        out.program_id = parse_oid24(v, "programId", &mut details);
    }
    if let Some(v) = query.get("kind") {
        check_enum(&mut details, "kind", v, &["strength", "cardio"]);
        out.kind = Some(v.clone());
    }
    if let Some(v) = query.get("limit") {
        match v.parse::<i64>() {
            Ok(n) if (1..=200).contains(&n) => out.limit = Some(n),
            _ => details.push(detail("limit", "limit phải là số nguyên từ 1 đến 200")),
        }
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangeInput {
    #[serde(rename = "dayName")]
    pub day_name: String,
    #[serde(rename = "exerciseName")]
    pub exercise_name: String,
    pub field: String,
    pub after: f64,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ApplyChangesInput {
    pub changes: Vec<ChangeInput>,
}

#[derive(Debug, Clone)]
pub struct ValidatedChange {
    pub day_name: String,
    pub exercise_name: String,
    pub field: String,
    pub after: f64,
    pub reason: String,
}

pub fn validate_apply_changes(input: ApplyChangesInput) -> Result<Vec<ValidatedChange>, AppError> {
    let mut details = Vec::new();
    if input.changes.is_empty() || input.changes.len() > 40 {
        details.push(detail("changes", "changes phải từ 1 đến 40 phần tử"));
    }
    let mut out = Vec::new();
    for (i, c) in input.changes.iter().enumerate() {
        let path = format!("changes[{i}]");
        check_str(
            &mut details,
            &format!("{path}.dayName"),
            &c.day_name,
            1,
            120,
        );
        check_str(
            &mut details,
            &format!("{path}.exerciseName"),
            &c.exercise_name,
            1,
            160,
        );
        check_enum(
            &mut details,
            &format!("{path}.field"),
            &c.field,
            &["sets", "targetRir", "repMin", "repMax"],
        );
        if !c.after.is_finite() {
            details.push(detail(&format!("{path}.after"), "after phải là số hữu hạn"));
        }
        let reason = c.reason.clone().unwrap_or_default();
        if reason.trim().chars().count() > 600 {
            details.push(detail(&format!("{path}.reason"), "reason tối đa 600 ký tự"));
        }
        out.push(ValidatedChange {
            day_name: c.day_name.trim().to_string(),
            exercise_name: c.exercise_name.trim().to_string(),
            field: c.field.clone(),
            after: c.after,
            reason: reason.trim().to_string(),
        });
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

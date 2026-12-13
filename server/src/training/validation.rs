use bson::oid::ObjectId;
use serde::Deserialize;

use crate::{contract::ErrorDetail, error::AppError};

use super::cardio::CARDIO_KEYS;
use super::health::CONDITIONS;

pub(crate) fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

pub(crate) fn validation(details: Vec<ErrorDetail>) -> AppError {
    AppError::validation(details)
}

pub fn parse_oid24(value: &str, path: &str, details: &mut Vec<ErrorDetail>) -> Option<ObjectId> {
    let valid = value.len() == 24 && value.chars().all(|c| c.is_ascii_hexdigit());
    if !valid {
        details.push(detail(path, "ID không hợp lệ"));
        return None;
    }
    ObjectId::parse_str(value).ok()
}

fn trim_len(s: &str) -> usize {
    s.trim().chars().count()
}

pub(crate) fn check_str(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    value: &str,
    min: usize,
    max: usize,
) {
    let n = trim_len(value);
    if n < min {
        details.push(detail(path, format!("{path} tối thiểu {min} ký tự")));
    } else if n > max {
        details.push(detail(path, format!("{path} tối đa {max} ký tự")));
    }
}

pub(crate) fn check_int(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    v: f64,
    min: f64,
    max: f64,
) -> Option<i64> {
    if !v.is_finite() || v.fract() != 0.0 || v < min || v > max {
        details.push(detail(
            path,
            format!("{path} phải là số nguyên từ {min} đến {max}"),
        ));
        None
    } else {
        Some(v as i64)
    }
}

pub(crate) fn check_num(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    v: f64,
    min: f64,
    max: f64,
) -> Option<f64> {
    if !v.is_finite() || v < min || v > max {
        details.push(detail(path, format!("{path} phải từ {min} đến {max}")));
        None
    } else {
        Some(v)
    }
}

pub(crate) fn check_enum(details: &mut Vec<ErrorDetail>, path: &str, v: &str, allowed: &[&str]) {
    if !allowed.contains(&v) {
        details.push(detail(path, format!("{path} không hợp lệ")));
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepRangeInput {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramExerciseInput {
    #[serde(rename = "exerciseId", default)]
    pub exercise_id: Option<String>,
    pub name: String,
    #[serde(rename = "muscleGroup")]
    pub muscle_group: String,
    pub sets: f64,
    #[serde(rename = "repRange", default)]
    pub rep_range: Option<RepRangeInput>,
    #[serde(rename = "targetRir", default)]
    pub target_rir: Option<f64>,
    #[serde(rename = "restSec", default)]
    pub rest_sec: Option<f64>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramCardioInput {
    pub activity: String,
    #[serde(rename = "durationMin")]
    pub duration_min: f64,
    #[serde(rename = "distanceKm", default)]
    pub distance_km: Option<f64>,
    #[serde(default)]
    pub intensity: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramDayInput {
    pub name: String,
    #[serde(default)]
    pub exercises: Option<Vec<ProgramExerciseInput>>,
    #[serde(default)]
    pub cardio: Option<Vec<ProgramCardioInput>>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgramInput {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(rename = "daysPerWeek", default)]
    pub days_per_week: Option<f64>,
    #[serde(default)]
    pub split: Option<String>,
    #[serde(default)]
    pub equipment: Option<Vec<String>>,
    #[serde(default)]
    pub days: Option<Vec<ProgramDayInput>>,
    #[serde(default)]
    pub status: Option<String>,
    #[serde(rename = "deloadEveryWeeks", default)]
    pub deload_every_weeks: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Clone)]
pub struct VExercise {
    pub exercise_id: Option<ObjectId>,
    pub name: String,
    pub muscle_group: String,
    pub sets: i64,
    pub rep_min: i64,
    pub rep_max: i64,
    pub target_rir: f64,
    pub rest_sec: i64,
}

#[derive(Debug, Clone)]
pub struct VCardio {
    pub activity: String,
    pub duration_min: i64,
    pub distance_km: Option<f64>,
    pub intensity: String,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct VDay {
    pub name: String,
    pub exercises: Vec<VExercise>,
    pub cardio: Vec<VCardio>,
}

#[derive(Debug, Clone, Default)]
pub struct ValidatedProgram {
    pub name: Option<String>,
    pub goal: Option<String>,
    pub days_per_week: Option<i64>,
    pub split: Option<String>,
    pub equipment: Option<Vec<String>>,
    pub days: Option<Vec<VDay>>,
    pub status: Option<String>,
    pub deload_every_weeks: Option<i64>,
    pub notes: Option<String>,
}

fn validate_exercise(
    input: &ProgramExerciseInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<VExercise> {
    check_str(details, &format!("{path}.name"), &input.name, 1, 200);
    check_str(
        details,
        &format!("{path}.muscleGroup"),
        &input.muscle_group,
        1,
        50,
    );
    let sets = check_int(details, &format!("{path}.sets"), input.sets, 1.0, 20.0);
    let (rep_min, rep_max) = match &input.rep_range {
        Some(rr) => (
            check_int(details, &format!("{path}.repRange.min"), rr.min, 1.0, 100.0),
            check_int(details, &format!("{path}.repRange.max"), rr.max, 1.0, 100.0),
        ),
        None => (Some(8), Some(12)),
    };
    let target_rir = match input.target_rir {
        Some(v) => check_num(details, &format!("{path}.targetRir"), v, 0.0, 5.0).unwrap_or(2.0),
        None => 2.0,
    };
    let rest_sec = match input.rest_sec {
        Some(v) => check_int(details, &format!("{path}.restSec"), v, 0.0, 900.0).unwrap_or(120),
        None => 120,
    };
    let exercise_id = match &input.exercise_id {
        Some(s) => parse_oid24(s, &format!("{path}.exerciseId"), details),
        None => None,
    };
    Some(VExercise {
        exercise_id,
        name: input.name.trim().to_string(),
        muscle_group: input.muscle_group.trim().to_string(),
        sets: sets?,
        rep_min: rep_min?,
        rep_max: rep_max?,
        target_rir,
        rest_sec,
    })
}

fn validate_cardio(
    input: &ProgramCardioInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<VCardio> {
    check_enum(
        details,
        &format!("{path}.activity"),
        &input.activity,
        CARDIO_KEYS,
    );
    let duration = check_int(
        details,
        &format!("{path}.durationMin"),
        input.duration_min,
        1.0,
        600.0,
    );
    let distance = match input.distance_km {
        Some(v) => check_num(details, &format!("{path}.distanceKm"), v, 0.0, 1000.0),
        None => None,
    };
    let intensity = match &input.intensity {
        Some(s) => {
            check_enum(
                details,
                &format!("{path}.intensity"),
                s,
                &["light", "moderate", "vigorous"],
            );
            s.clone()
        }
        None => "moderate".to_string(),
    };
    let notes = input.notes.clone().unwrap_or_default();
    if notes.trim().chars().count() > 500 {
        details.push(detail(&format!("{path}.notes"), "notes tối đa 500 ký tự"));
    }
    Some(VCardio {
        activity: input.activity.clone(),
        duration_min: duration?,
        distance_km: distance,
        intensity,
        notes: notes.trim().to_string(),
    })
}

fn validate_day(
    input: &ProgramDayInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<VDay> {
    check_str(details, &format!("{path}.name"), &input.name, 1, 80);
    let exercises_in = input.exercises.clone().unwrap_or_default();
    if exercises_in.len() > 20 {
        details.push(detail(
            &format!("{path}.exercises"),
            "Tối đa 20 bài tập mỗi ngày",
        ));
    }
    let cardio_in = input.cardio.clone().unwrap_or_default();
    if cardio_in.len() > 6 {
        details.push(detail(
            &format!("{path}.cardio"),
            "Tối đa 6 mục cardio mỗi ngày",
        ));
    }
    let mut exercises = Vec::new();
    for (i, ex) in exercises_in.iter().enumerate() {
        if let Some(v) = validate_exercise(ex, &format!("{path}.exercises[{i}]"), details) {
            exercises.push(v);
        }
    }
    let mut cardio = Vec::new();
    for (i, c) in cardio_in.iter().enumerate() {
        if let Some(v) = validate_cardio(c, &format!("{path}.cardio[{i}]"), details) {
            cardio.push(v);
        }
    }
    Some(VDay {
        name: input.name.trim().to_string(),
        exercises,
        cardio,
    })
}

fn validate_program_fields(
    input: &ProgramInput,
    partial: bool,
    details: &mut Vec<ErrorDetail>,
) -> ValidatedProgram {
    let mut out = ValidatedProgram::default();
    if let Some(name) = &input.name {
        check_str(details, "name", name, 2, 120);
        out.name = Some(name.trim().to_string());
    } else if !partial {
        details.push(detail("name", "Thiếu trường name"));
    }
    if let Some(goal) = &input.goal {
        check_enum(
            details,
            "goal",
            goal,
            &["cut", "maintain", "lean_bulk", "bulk"],
        );
        out.goal = Some(goal.clone());
    } else if !partial {
        out.goal = Some("maintain".to_string());
    }
    if let Some(days) = input.days_per_week {
        out.days_per_week = check_int(details, "daysPerWeek", days, 1.0, 7.0);
    } else if !partial {
        details.push(detail("daysPerWeek", "Thiếu trường daysPerWeek"));
    }
    if let Some(split) = &input.split {
        check_enum(
            details,
            "split",
            split,
            &["full_body", "upper_lower", "ppl", "custom"],
        );
        out.split = Some(split.clone());
    } else if !partial {
        out.split = Some("custom".to_string());
    }
    if let Some(eq) = &input.equipment {
        if eq.len() > 20 {
            details.push(detail("equipment", "Tối đa 20 dụng cụ"));
        }
        for (i, e) in eq.iter().enumerate() {
            if e.trim().chars().count() > 40 {
                details.push(detail(
                    &format!("equipment[{i}]"),
                    "Dụng cụ tối đa 40 ký tự",
                ));
            }
        }
        out.equipment = Some(eq.iter().map(|s| s.trim().to_string()).collect());
    } else if !partial {
        out.equipment = Some(Vec::new());
    }
    if let Some(days) = &input.days {
        if days.len() > 7 {
            details.push(detail("days", "Tối đa 7 ngày tập"));
        }
        let mut validated = Vec::new();
        for (i, d) in days.iter().enumerate() {
            if let Some(v) = validate_day(d, &format!("days[{i}]"), details) {
                validated.push(v);
            }
        }
        out.days = Some(validated);
    } else if !partial {
        out.days = Some(Vec::new());
    }
    if let Some(status) = &input.status {
        check_enum(details, "status", status, &["active", "archived"]);
        out.status = Some(status.clone());
    } else if !partial {
        out.status = Some("active".to_string());
    }
    if let Some(dlw) = input.deload_every_weeks {
        out.deload_every_weeks = check_int(details, "deloadEveryWeeks", dlw, 3.0, 12.0);
    } else if !partial {
        out.deload_every_weeks = Some(6);
    }
    if let Some(notes) = &input.notes {
        if notes.chars().count() > 2000 {
            details.push(detail("notes", "notes tối đa 2000 ký tự"));
        }
        out.notes = Some(notes.clone());
    } else if !partial {
        out.notes = Some(String::new());
    }
    out
}

pub fn validate_program_create(input: ProgramInput) -> Result<ValidatedProgram, AppError> {
    let mut details = Vec::new();
    let out = validate_program_fields(&input, false, &mut details);
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

pub fn validate_program_update(input: ProgramInput) -> Result<ValidatedProgram, AppError> {
    let mut details = Vec::new();
    let out = validate_program_fields(&input, true, &mut details);
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuggestInput {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(default)]
    pub experience: Option<String>,
    #[serde(rename = "daysPerWeek", default)]
    pub days_per_week: Option<f64>,
    #[serde(default)]
    pub equipment: Option<Vec<String>>,
    #[serde(rename = "sessionMinutes", default)]
    pub session_minutes: Option<f64>,
    #[serde(rename = "healthConditions", default)]
    pub health_conditions: Option<Vec<String>>,
    #[serde(rename = "conditionNotes", default)]
    pub condition_notes: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SuggestParams {
    pub name: Option<String>,
    pub goal: String,
    pub experience: String,
    pub days_per_week: i64,
    pub equipment: Vec<String>,
    pub session_minutes: i64,
    pub health_conditions: Vec<String>,
    pub condition_notes: String,
}

pub fn validate_suggest(input: SuggestInput) -> Result<SuggestParams, AppError> {
    let mut details = Vec::new();
    if let Some(name) = &input.name {
        if name.trim().chars().count() > 120 {
            details.push(detail("name", "name tối đa 120 ký tự"));
        }
    }
    let goal = input.goal.clone().unwrap_or_else(|| "maintain".to_string());
    check_enum(
        &mut details,
        "goal",
        &goal,
        &["cut", "maintain", "lean_bulk", "bulk"],
    );
    let experience = input
        .experience
        .clone()
        .unwrap_or_else(|| "intermediate".to_string());
    check_enum(
        &mut details,
        "experience",
        &experience,
        &["beginner", "intermediate", "advanced"],
    );
    let days_per_week = match input.days_per_week {
        Some(v) => check_int(&mut details, "daysPerWeek", v, 1.0, 7.0).unwrap_or(3),
        None => 3,
    };
    let equipment = input.equipment.clone().unwrap_or_default();
    if equipment.len() > 20 {
        details.push(detail("equipment", "Tối đa 20 dụng cụ"));
    }
    let session_minutes = match input.session_minutes {
        Some(v) => check_int(&mut details, "sessionMinutes", v, 20.0, 180.0).unwrap_or(60),
        None => 60,
    };
    let health_conditions = input.health_conditions.clone().unwrap_or_default();
    if health_conditions.len() > 10 {
        details.push(detail("healthConditions", "Tối đa 10 tình trạng sức khoẻ"));
    }
    let valid_keys: Vec<&str> = CONDITIONS.iter().map(|c| c.key).collect();
    for c in &health_conditions {
        if !valid_keys.contains(&c.as_str()) {
            details.push(detail(
                "healthConditions",
                format!("Tình trạng sức khoẻ không hợp lệ: {c}"),
            ));
        }
    }
    let condition_notes = input.condition_notes.clone().unwrap_or_default();
    if condition_notes.trim().chars().count() > 1000 {
        details.push(detail("conditionNotes", "conditionNotes tối đa 1000 ký tự"));
    }
    if details.is_empty() {
        Ok(SuggestParams {
            name: input
                .name
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty()),
            goal,
            experience,
            days_per_week,
            equipment: equipment.iter().map(|s| s.trim().to_string()).collect(),
            session_minutes,
            health_conditions,
            condition_notes: condition_notes.trim().to_string(),
        })
    } else {
        Err(validation(details))
    }
}

pub use super::validation_workout::{
    parse_workout_list_query, validate_apply_changes, validate_workout_create,
    validate_workout_update, ApplyChangesInput, ChangeInput, VSet, ValidatedChange,
    ValidatedWorkout, ValidatedWorkoutUpdate, WorkoutCreateInput, WorkoutListFilter,
    WorkoutSetInput, WorkoutUpdateInput,
};

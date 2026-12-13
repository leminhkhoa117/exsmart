use bson::{doc, oid::ObjectId, Document};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

use crate::{
    app::AppState,
    auth::{service::db, store::now_dt},
    calc::engine::{volume_status, MUSCLE_VOLUME_TARGET},
    contract::{ProgramVolumeDto, VolumeStatusDto, VolumeTargetDto},
    error::AppError,
};

use super::{
    doc::{
        exercises_coll, programs_coll, ExerciseDoc, ProgramCardioDoc, ProgramDayDoc, ProgramDoc,
        ProgramExerciseDoc, RepRangeDoc,
    },
    planner::{volume_from_days, VolumeDayLike, VolumeExerciseLike},
    validation::{VDay, ValidatedChange, ValidatedProgram},
};

const SEED_JSON: &str = include_str!("exercises_seed.json");

#[derive(Debug, Deserialize)]
struct SeedFile {
    exercises: Vec<SeedExercise>,
}

#[derive(Debug, Deserialize)]
struct SeedExercise {
    slug: String,
    #[serde(rename = "nameVi")]
    name_vi: String,
    #[serde(rename = "nameEn")]
    name_en: String,
    #[serde(rename = "primaryMuscles", default)]
    primary_muscles: Vec<String>,
    #[serde(rename = "secondaryMuscles", default)]
    secondary_muscles: Vec<String>,
    #[serde(default)]
    equipment: Vec<String>,
    #[serde(default)]
    category: String,
    #[serde(rename = "isCompound", default)]
    is_compound: bool,
    #[serde(default)]
    instructions: String,
}

/// Seed thu vien bai tap (idempotent theo slug), nhu exerciseService cu.
pub async fn ensure_exercises_seeded(state: &AppState) -> Result<(), AppError> {
    let database = db(state)?;
    let coll = exercises_coll(&database);
    let count = coll.estimated_document_count().await?;
    let parsed: SeedFile = serde_json::from_str(SEED_JSON).map_err(|e| {
        tracing::error!(error = %e, "Parse exercises seed that bai");
        AppError::internal()
    })?;
    if count >= parsed.exercises.len() as u64 {
        return Ok(());
    }
    let now = now_dt();
    for item in &parsed.exercises {
        let doc = ExerciseDoc {
            id: ObjectId::new(),
            slug: item.slug.clone(),
            name_vi: item.name_vi.clone(),
            name_en: item.name_en.clone(),
            primary_muscles: item.primary_muscles.clone(),
            secondary_muscles: item.secondary_muscles.clone(),
            equipment: item.equipment.clone(),
            category: item.category.clone(),
            is_compound: item.is_compound,
            instructions: item.instructions.clone(),
            created_at: Some(now),
            updated_at: Some(now),
        };
        let bson_doc = bson::to_document(&doc).map_err(|_| AppError::internal())?;
        coll.update_one(
            doc! { "slug": item.slug.clone() },
            doc! { "$set": bson_doc },
        )
        .upsert(true)
        .await?;
    }
    Ok(())
}

pub(crate) fn escape_regex(input: &str) -> String {
    let mut out = String::new();
    for c in input.chars() {
        if matches!(
            c,
            '.' | '*' | '+' | '?' | '^' | '$' | '{' | '}' | '(' | ')' | '|' | '[' | ']' | '\\'
        ) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

pub async fn list_exercises(
    state: &AppState,
    q: Option<String>,
    muscle: Option<String>,
    equipment: Option<String>,
) -> Result<Vec<ExerciseDoc>, AppError> {
    ensure_exercises_seeded(state).await?;
    let mut filter = Document::new();
    if let Some(m) = muscle.filter(|s| !s.is_empty()) {
        filter.insert("primaryMuscles", m);
    }
    if let Some(eq) = equipment.filter(|s| !s.is_empty()) {
        filter.insert("equipment", eq);
    }
    if let Some(raw_q) = q.filter(|s| !s.is_empty()) {
        let safe: String = raw_q.chars().take(80).collect();
        let pattern = escape_regex(&safe);
        filter.insert(
            "$or",
            bson::Bson::Array(vec![
                doc! { "nameVi": { "$regex": pattern.clone(), "$options": "i" } }.into(),
                doc! { "nameEn": { "$regex": pattern, "$options": "i" } }.into(),
            ]),
        );
    }
    let mut cursor = exercises_coll(&db(state)?)
        .find(filter)
        .sort(doc! { "isCompound": -1, "nameVi": 1 })
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

/* Suggest program (quy tac, khong AI) */

pub fn compute_volume(program: &ProgramDoc) -> ProgramVolumeDto {
    let days_like: Vec<VolumeDayLike> = program
        .days
        .iter()
        .map(|d| VolumeDayLike {
            exercises: d
                .exercises
                .iter()
                .map(|e| VolumeExerciseLike {
                    muscle_group: Some(e.muscle_group.clone()),
                    sets: e.sets as f64,
                })
                .collect(),
        })
        .collect();
    let volume = volume_from_days(&days_like);
    let total_sets: f64 = volume.values().filter_map(|v| v.as_f64()).sum();
    let status = volume_status(&volume, MUSCLE_VOLUME_TARGET.0, MUSCLE_VOLUME_TARGET.1)
        .into_iter()
        .map(|r| VolumeStatusDto {
            muscle: r.muscle,
            sets: r.sets,
            status: r.status,
        })
        .collect();
    ProgramVolumeDto {
        volume,
        status,
        target: VolumeTargetDto {
            min: MUSCLE_VOLUME_TARGET.0,
            max: MUSCLE_VOLUME_TARGET.1,
        },
        total_sets,
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppliedChange {
    pub day_name: String,
    pub exercise_name: String,
    pub field: String,
    pub before: Option<f64>,
    pub after: f64,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkippedChange {
    pub day_name: String,
    pub exercise_name: String,
    pub field: String,
    pub after: f64,
    pub reason: String,
}

pub fn apply_changes_to_days(
    days: &mut [ProgramDayDoc],
    changes: &[ValidatedChange],
) -> (Vec<AppliedChange>, Vec<SkippedChange>) {
    let mut applied = Vec::new();
    let mut skipped = Vec::new();
    for change in changes {
        let skip = |reason: &str, skipped: &mut Vec<SkippedChange>| {
            skipped.push(SkippedChange {
                day_name: change.day_name.clone(),
                exercise_name: change.exercise_name.clone(),
                field: change.field.clone(),
                after: change.after,
                reason: reason.to_string(),
            });
        };
        let Some(day) = days.iter_mut().find(|d| d.name == change.day_name) else {
            skip("Không tìm thấy ngày/bài", &mut skipped);
            continue;
        };
        let Some(exercise) = day
            .exercises
            .iter_mut()
            .find(|e| e.name == change.exercise_name)
        else {
            skip("Không tìm thấy ngày/bài", &mut skipped);
            continue;
        };
        let (min, max) = match change.field.as_str() {
            "sets" => (1.0, 20.0),
            "targetRir" => (0.0, 5.0),
            "repMin" | "repMax" => (1.0, 30.0),
            _ => {
                skip("Giá trị ngoài giới hạn", &mut skipped);
                continue;
            }
        };
        if !change.after.is_finite() || change.after < min || change.after > max {
            skip("Giá trị ngoài giới hạn", &mut skipped);
            continue;
        }
        let before = match change.field.as_str() {
            "repMin" => Some(exercise.rep_range.min as f64),
            "repMax" => Some(exercise.rep_range.max as f64),
            "sets" => Some(exercise.sets as f64),
            _ => Some(exercise.target_rir),
        };
        let after = change.after.round();
        let next_min = if change.field == "repMin" {
            after
        } else {
            exercise.rep_range.min as f64
        };
        let next_max = if change.field == "repMax" {
            after
        } else {
            exercise.rep_range.max as f64
        };
        if next_min > next_max {
            skip("repMin > repMax", &mut skipped);
            continue;
        }
        match change.field.as_str() {
            "repMin" => exercise.rep_range.min = after as i64,
            "repMax" => exercise.rep_range.max = after as i64,
            "sets" => exercise.sets = after as i64,
            _ => exercise.target_rir = after,
        }
        applied.push(AppliedChange {
            day_name: change.day_name.clone(),
            exercise_name: change.exercise_name.clone(),
            field: change.field.clone(),
            before,
            after,
        });
    }
    (applied, skipped)
}

/* Program CRUD */

fn vday_to_doc(day: &VDay) -> ProgramDayDoc {
    ProgramDayDoc {
        name: day.name.clone(),
        exercises: day
            .exercises
            .iter()
            .map(|e| ProgramExerciseDoc {
                exercise_id: e.exercise_id,
                name: e.name.clone(),
                muscle_group: e.muscle_group.clone(),
                sets: e.sets,
                rep_range: RepRangeDoc {
                    min: e.rep_min,
                    max: e.rep_max,
                },
                target_rir: e.target_rir,
                rest_sec: e.rest_sec,
            })
            .collect(),
        cardio: day
            .cardio
            .iter()
            .map(|c| ProgramCardioDoc {
                activity: c.activity.clone(),
                duration_min: c.duration_min,
                distance_km: c.distance_km,
                intensity: c.intensity.clone(),
                notes: c.notes.clone(),
            })
            .collect(),
    }
}

pub fn parse_program_id(id: &str) -> Result<ObjectId, AppError> {
    ObjectId::parse_str(id).map_err(|_| {
        AppError::coded(
            axum::http::StatusCode::BAD_REQUEST,
            "INVALID_ID",
            "ID không hợp lệ",
        )
    })
}

pub async fn create_program(
    state: &AppState,
    user_id: ObjectId,
    data: &ValidatedProgram,
) -> Result<ProgramDoc, AppError> {
    let now = now_dt();
    let doc = ProgramDoc {
        id: ObjectId::new(),
        user_id,
        name: data.name.clone().unwrap_or_default(),
        goal: data.goal.clone().unwrap_or_else(|| "maintain".to_string()),
        days_per_week: data.days_per_week.unwrap_or(0),
        split: data.split.clone().unwrap_or_else(|| "custom".to_string()),
        equipment: data.equipment.clone().unwrap_or_default(),
        days: data
            .days
            .clone()
            .unwrap_or_default()
            .iter()
            .map(vday_to_doc)
            .collect(),
        status: data.status.clone().unwrap_or_else(|| "active".to_string()),
        deload_every_weeks: data.deload_every_weeks,
        notes: data.notes.clone().unwrap_or_default(),
        created_at: Some(now),
        updated_at: Some(now),
    };
    programs_coll(&db(state)?).insert_one(&doc).await?;
    Ok(doc)
}

pub async fn list_programs(
    state: &AppState,
    user_id: ObjectId,
) -> Result<Vec<ProgramDoc>, AppError> {
    let mut cursor = programs_coll(&db(state)?)
        .find(doc! { "userId": user_id })
        .sort(doc! { "status": 1, "createdAt": -1 })
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn get_program(
    state: &AppState,
    user_id: ObjectId,
    id: &str,
) -> Result<ProgramDoc, AppError> {
    let oid = parse_program_id(id)?;
    programs_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy giáo án"))
}

pub async fn update_program(
    state: &AppState,
    user_id: ObjectId,
    id: &str,
    data: &ValidatedProgram,
) -> Result<ProgramDoc, AppError> {
    let mut doc = get_program(state, user_id, id).await?;
    if let Some(v) = &data.name {
        doc.name = v.clone();
    }
    if let Some(v) = &data.goal {
        doc.goal = v.clone();
    }
    if let Some(v) = data.days_per_week {
        doc.days_per_week = v;
    }
    if let Some(v) = &data.split {
        doc.split = v.clone();
    }
    if let Some(v) = &data.equipment {
        doc.equipment = v.clone();
    }
    if let Some(v) = &data.days {
        doc.days = v.iter().map(vday_to_doc).collect();
    }
    if let Some(v) = &data.status {
        doc.status = v.clone();
    }
    if let Some(v) = data.deload_every_weeks {
        doc.deload_every_weeks = Some(v);
    }
    if let Some(v) = &data.notes {
        doc.notes = v.clone();
    }
    doc.updated_at = Some(now_dt());
    programs_coll(&db(state)?)
        .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
        .await?;
    Ok(doc)
}

pub async fn delete_program(state: &AppState, user_id: ObjectId, id: &str) -> Result<(), AppError> {
    let oid = parse_program_id(id)?;
    let res = programs_coll(&db(state)?)
        .delete_one(doc! { "_id": oid, "userId": user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy giáo án"));
    }
    Ok(())
}

pub use super::workouts::{
    compute_session, create_workout, delete_workout, get_workout, list_evaluations, list_workouts,
    progression_for_exercise, suggestions_for_program_day, update_workout,
};

pub use super::suggest::suggest_program;

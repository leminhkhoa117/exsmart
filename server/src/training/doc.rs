use bson::{DateTime, Document};
use mongodb::bson::{self, oid::ObjectId};
use serde::{Deserialize, Deserializer, Serialize};

use crate::contract::{
    ComputedSessionDto, ExerciseDto, PlanEvaluationDto, ProgramCardioDto, ProgramDayDto,
    ProgramDto, ProgramExerciseDto, RepRangeDto, WorkoutDto, WorkoutSetDto,
};

fn de_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<bson::Bson>::deserialize(deserializer)?;
    Ok(v.and_then(|b| crate::db::bson_to_f64(&b)))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExerciseDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub slug: String,
    #[serde(rename = "nameVi")]
    pub name_vi: String,
    #[serde(rename = "nameEn")]
    pub name_en: String,
    #[serde(rename = "primaryMuscles", default)]
    pub primary_muscles: Vec<String>,
    #[serde(rename = "secondaryMuscles", default)]
    pub secondary_muscles: Vec<String>,
    #[serde(default)]
    pub equipment: Vec<String>,
    #[serde(default)]
    pub category: String,
    #[serde(rename = "isCompound", default)]
    pub is_compound: bool,
    #[serde(default)]
    pub instructions: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RepRangeDoc {
    pub min: i64,
    pub max: i64,
}

impl Default for RepRangeDoc {
    fn default() -> Self {
        RepRangeDoc { min: 8, max: 12 }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramExerciseDoc {
    #[serde(
        rename = "exerciseId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub exercise_id: Option<ObjectId>,
    pub name: String,
    #[serde(rename = "muscleGroup")]
    pub muscle_group: String,
    pub sets: i64,
    #[serde(rename = "repRange", default)]
    pub rep_range: RepRangeDoc,
    #[serde(rename = "targetRir", default = "default_rir")]
    pub target_rir: f64,
    #[serde(rename = "restSec", default = "default_rest")]
    pub rest_sec: i64,
}

fn default_rir() -> f64 {
    2.0
}
fn default_rest() -> i64 {
    120
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramCardioDoc {
    pub activity: String,
    #[serde(rename = "durationMin")]
    pub duration_min: i64,
    #[serde(
        rename = "distanceKm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub distance_km: Option<f64>,
    #[serde(default = "default_intensity")]
    pub intensity: String,
    #[serde(default)]
    pub notes: String,
}

fn default_intensity() -> String {
    "moderate".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramDayDoc {
    pub name: String,
    #[serde(default)]
    pub exercises: Vec<ProgramExerciseDoc>,
    #[serde(default)]
    pub cardio: Vec<ProgramCardioDoc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProgramDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    pub name: String,
    #[serde(default = "default_goal")]
    pub goal: String,
    #[serde(rename = "daysPerWeek", default)]
    pub days_per_week: i64,
    #[serde(default = "default_split")]
    pub split: String,
    #[serde(default)]
    pub equipment: Vec<String>,
    #[serde(default)]
    pub days: Vec<ProgramDayDoc>,
    #[serde(default = "default_status")]
    pub status: String,
    #[serde(
        rename = "deloadEveryWeeks",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub deload_every_weeks: Option<i64>,
    #[serde(default)]
    pub notes: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_goal() -> String {
    "maintain".to_string()
}
fn default_split() -> String {
    "custom".to_string()
}
fn default_status() -> String {
    "active".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkoutSetDoc {
    pub exercise: String,
    #[serde(
        rename = "exerciseId",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub exercise_id: Option<ObjectId>,
    #[serde(rename = "muscleGroup")]
    pub muscle_group: String,
    #[serde(rename = "weightKg", deserialize_with = "de_opt_f64_required")]
    pub weight_kg: f64,
    pub reps: i64,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub rir: Option<f64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub rpe: Option<f64>,
    #[serde(default)]
    pub notes: String,
}

fn de_opt_f64_required<'de, D>(deserializer: D) -> Result<f64, D::Error>
where
    D: Deserializer<'de>,
{
    let v = bson::Bson::deserialize(deserializer)?;
    crate::db::bson_to_f64(&v)
        .ok_or_else(|| serde::de::Error::custom("weightKg phai la so"))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ComputedSessionDoc {
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub tonnage: Option<f64>,
    #[serde(rename = "setsByMuscle", default)]
    pub sets_by_muscle: serde_json::Map<String, serde_json::Value>,
    #[serde(rename = "estimated1RMs", default)]
    pub estimated_1rms: serde_json::Map<String, serde_json::Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calories: Option<i64>,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub met: Option<f64>,
    #[serde(
        rename = "paceMinPerKm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub pace_min_per_km: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkoutDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    pub date: DateTime,
    #[serde(rename = "dateKey")]
    pub date_key: String,
    #[serde(rename = "programId", default, skip_serializing_if = "Option::is_none")]
    pub program_id: Option<ObjectId>,
    #[serde(rename = "dayName", default)]
    pub day_name: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<String>,
    #[serde(
        rename = "distanceKm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub distance_km: Option<f64>,
    #[serde(default = "default_intensity")]
    pub intensity: String,
    #[serde(rename = "caloriesBurned", default)]
    pub calories_burned: i64,
    #[serde(rename = "caloriesSource", default)]
    pub calories_source: String,
    #[serde(default)]
    pub sets: Vec<WorkoutSetDoc>,
    #[serde(default)]
    pub computed: ComputedSessionDoc,
    #[serde(default)]
    pub notes: String,
    #[serde(
        rename = "durationMin",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub duration_min: Option<i64>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_kind() -> String {
    "strength".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlanEvaluationDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "programId")]
    pub program_id: ObjectId,
    pub score: f64,
    #[serde(default)]
    pub grade: String,
    pub content: serde_json::Value,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

pub fn exercise_to_dto(doc: &ExerciseDoc) -> ExerciseDto {
    ExerciseDto {
        id: doc.id.to_hex(),
        slug: doc.slug.clone(),
        name_vi: doc.name_vi.clone(),
        name_en: doc.name_en.clone(),
        primary_muscles: doc.primary_muscles.clone(),
        secondary_muscles: doc.secondary_muscles.clone(),
        equipment: doc.equipment.clone(),
        category: doc.category.clone(),
        is_compound: doc.is_compound,
        instructions: doc.instructions.clone(),
    }
}

pub fn program_exercise_to_dto(doc: &ProgramExerciseDoc) -> ProgramExerciseDto {
    ProgramExerciseDto {
        exercise_id: doc.exercise_id.map(|id| id.to_hex()),
        name: doc.name.clone(),
        muscle_group: doc.muscle_group.clone(),
        sets: doc.sets,
        rep_range: RepRangeDto {
            min: doc.rep_range.min,
            max: doc.rep_range.max,
        },
        target_rir: doc.target_rir,
        rest_sec: doc.rest_sec,
    }
}

pub fn program_to_dto(doc: &ProgramDoc) -> ProgramDto {
    ProgramDto {
        id: doc.id.to_hex(),
        user_id: doc.user_id.to_hex(),
        name: doc.name.clone(),
        goal: doc.goal.clone(),
        days_per_week: doc.days_per_week,
        split: doc.split.clone(),
        equipment: doc.equipment.clone(),
        days: doc
            .days
            .iter()
            .map(|d| ProgramDayDto {
                name: d.name.clone(),
                exercises: d.exercises.iter().map(program_exercise_to_dto).collect(),
                cardio: d
                    .cardio
                    .iter()
                    .map(|c| ProgramCardioDto {
                        activity: c.activity.clone(),
                        duration_min: c.duration_min,
                        distance_km: c.distance_km,
                        intensity: c.intensity.clone(),
                        notes: c.notes.clone(),
                    })
                    .collect(),
            })
            .collect(),
        status: doc.status.clone(),
        deload_every_weeks: doc.deload_every_weeks,
        notes: doc.notes.clone(),
        created_at: doc.created_at.as_ref().map(crate::auth::store::fmt_dt),
        updated_at: doc.updated_at.as_ref().map(crate::auth::store::fmt_dt),
    }
}

pub fn workout_set_to_dto(doc: &WorkoutSetDoc) -> WorkoutSetDto {
    WorkoutSetDto {
        exercise: doc.exercise.clone(),
        exercise_id: doc.exercise_id.map(|id| id.to_hex()),
        muscle_group: doc.muscle_group.clone(),
        weight_kg: doc.weight_kg,
        reps: doc.reps,
        rir: doc.rir,
        rpe: doc.rpe,
        notes: doc.notes.clone(),
    }
}

pub fn workout_to_dto(doc: &WorkoutDoc) -> WorkoutDto {
    WorkoutDto {
        id: doc.id.to_hex(),
        user_id: doc.user_id.to_hex(),
        date: crate::auth::store::fmt_dt(&doc.date),
        date_key: doc.date_key.clone(),
        program_id: doc.program_id.map(|id| id.to_hex()),
        day_name: doc.day_name.clone(),
        kind: doc.kind.clone(),
        activity: doc.activity.clone(),
        distance_km: doc.distance_km,
        intensity: doc.intensity.clone(),
        calories_burned: doc.calories_burned,
        calories_source: doc.calories_source.clone(),
        sets: doc.sets.iter().map(workout_set_to_dto).collect(),
        computed: ComputedSessionDto {
            tonnage: doc.computed.tonnage.unwrap_or(0.0),
            sets_by_muscle: doc.computed.sets_by_muscle.clone(),
            estimated_1rms: doc.computed.estimated_1rms.clone(),
            calories: doc.computed.calories.unwrap_or(0),
            met: doc.computed.met.unwrap_or(0.0),
            pace_min_per_km: doc.computed.pace_min_per_km.unwrap_or(0.0),
        },
        notes: doc.notes.clone(),
        duration_min: doc.duration_min,
        created_at: doc.created_at.as_ref().map(crate::auth::store::fmt_dt),
        updated_at: doc.updated_at.as_ref().map(crate::auth::store::fmt_dt),
    }
}

pub fn evaluation_to_dto(doc: &PlanEvaluationDoc) -> PlanEvaluationDto {
    PlanEvaluationDto {
        id: doc.id.to_hex(),
        user_id: doc.user_id.to_hex(),
        program_id: doc.program_id.to_hex(),
        score: doc.score,
        grade: doc.grade.clone(),
        content: doc.content.clone(),
        model: doc.model.clone(),
        created_at: doc.created_at.as_ref().map(crate::auth::store::fmt_dt),
        updated_at: doc.updated_at.as_ref().map(crate::auth::store::fmt_dt),
    }
}

pub fn exercises_coll(db: &mongodb::Database) -> mongodb::Collection<ExerciseDoc> {
    db.collection::<ExerciseDoc>("exercises")
}

pub fn programs_coll(db: &mongodb::Database) -> mongodb::Collection<ProgramDoc> {
    db.collection::<ProgramDoc>("programs")
}

pub fn workouts_coll(db: &mongodb::Database) -> mongodb::Collection<WorkoutDoc> {
    db.collection::<WorkoutDoc>("workoutsessions")
}

pub fn evaluations_coll(db: &mongodb::Database) -> mongodb::Collection<PlanEvaluationDoc> {
    db.collection::<PlanEvaluationDoc>("planevaluations")
}

pub fn doc_coll(db: &mongodb::Database, name: &str) -> mongodb::Collection<Document> {
    db.collection::<Document>(name)
}

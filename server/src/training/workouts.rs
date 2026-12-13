//! Workout CRUD + progression + suggestions (tach tu service.rs).

use std::collections::HashMap;

use bson::{doc, oid::ObjectId, Document};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{account::get_user, service::db, store::now_dt},
    calc::engine::{estimate_one_rep_max, tonnage, SetAmount},
    contract::ProgressionPointDto,
    error::AppError,
};

use super::{
    cardio::estimate_cardio_calories,
    doc::{
        evaluations_coll, exercises_coll, program_exercise_to_dto, workout_set_to_dto,
        workouts_coll, ComputedSessionDoc, ProgramDoc, WorkoutDoc, WorkoutSetDoc,
    },
    planner::{build_progression_suggestion, deload_status, DeloadStatus, ProgressionSet},
    service::parse_program_id,
    validation::{VSet, ValidatedWorkout, ValidatedWorkoutUpdate, WorkoutListFilter},
};

/* Workout */

pub fn compute_session(sets: &[VSet]) -> ComputedSessionDoc {
    let mut estimated: serde_json::Map<String, Value> = serde_json::Map::new();
    for set in sets {
        if set.exercise.is_empty() || set.weight_kg == 0.0 || set.reps == 0 {
            continue;
        }
        if let Ok(est) = estimate_one_rep_max(set.weight_kg, set.reps as f64) {
            let cur = estimated
                .get(&set.exercise)
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            if est.average > cur {
                estimated.insert(set.exercise.clone(), json!(est.average));
            }
        }
    }
    let amounts: Vec<SetAmount> = sets
        .iter()
        .map(|s| SetAmount {
            weight_kg: s.weight_kg,
            reps: s.reps as f64,
            muscle_group: Some(s.muscle_group.clone()),
        })
        .collect();
    ComputedSessionDoc {
        tonnage: Some(tonnage(&amounts).unwrap_or(0.0)),
        sets_by_muscle: crate::calc::engine::sets_by_muscle(&amounts),
        estimated_1rms: estimated,
        calories: Some(0),
        met: Some(0.0),
        pace_min_per_km: Some(0.0),
    }
}

fn vset_to_doc(s: &VSet) -> WorkoutSetDoc {
    WorkoutSetDoc {
        exercise: s.exercise.clone(),
        exercise_id: s.exercise_id,
        muscle_group: s.muscle_group.clone(),
        weight_kg: s.weight_kg,
        reps: s.reps,
        rir: s.rir,
        rpe: s.rpe,
        notes: s.notes.clone(),
    }
}

async fn cardio_weight_for_user(state: &AppState, user_id: ObjectId) -> Option<f64> {
    let user = get_user(state, user_id).await.ok()?;
    let latest = crate::body::doc::logs_coll(&db(state).ok()?)
        .find_one(doc! { "userId": user_id })
        .sort(doc! { "dateKey": -1 })
        .await
        .ok()?;
    let w = latest
        .map(|l| l.weight_kg)
        .filter(|v| *v > 0.0)
        .or(user.profile.weight_kg);
    w.filter(|v| *v > 0.0)
}

pub async fn create_workout(
    state: &AppState,
    user_id: ObjectId,
    data: &ValidatedWorkout,
) -> Result<WorkoutDoc, AppError> {
    let now = now_dt();
    let mut doc = WorkoutDoc {
        id: ObjectId::new(),
        user_id,
        date: data.date,
        date_key: data.date_key.clone(),
        program_id: data.program_id,
        day_name: data.day_name.clone(),
        kind: data.kind.clone(),
        activity: data.activity.clone(),
        distance_km: data.distance_km,
        intensity: data.intensity.clone(),
        calories_burned: 0,
        calories_source: String::new(),
        sets: Vec::new(),
        computed: ComputedSessionDoc::default(),
        notes: data.notes.clone(),
        duration_min: data.duration_min,
        created_at: Some(now),
        updated_at: Some(now),
    };
    if data.kind == "cardio" {
        let manual = data.calories_burned.is_some();
        let (calories, met, pace) = if manual {
            (data.calories_burned.unwrap_or(0.0), 0.0, 0.0)
        } else {
            let weight = cardio_weight_for_user(state, user_id).await.ok_or_else(|| {
                AppError::coded(
                    axum::http::StatusCode::UNPROCESSABLE_ENTITY,
                    "CARDIO_WEIGHT_REQUIRED",
                    "Cần cân nặng trong hồ sơ hoặc BodyLog để ước tính calo. Bạn có thể nhập calo thủ công.",
                )
            })?;
            let est = estimate_cardio_calories(
                data.activity.as_deref().unwrap_or(""),
                data.duration_min.unwrap_or(0) as f64,
                data.distance_km,
                weight,
                &data.intensity,
            )
            .map_err(AppError::bad_request)?;
            (
                est.calories as f64,
                est.met,
                est.pace_min_per_km.unwrap_or(0.0),
            )
        };
        doc.calories_burned = calories.round() as i64;
        doc.calories_source = if manual { "manual" } else { "estimated" }.to_string();
        doc.computed = ComputedSessionDoc {
            tonnage: Some(0.0),
            sets_by_muscle: serde_json::Map::new(),
            estimated_1rms: serde_json::Map::new(),
            calories: Some(doc.calories_burned),
            met: Some(met),
            pace_min_per_km: Some(pace),
        };
    } else {
        doc.sets = data.sets.iter().map(vset_to_doc).collect();
        doc.computed = compute_session(&data.sets);
        doc.calories_source = "estimated".to_string();
    }
    workouts_coll(&db(state)?).insert_one(&doc).await?;
    Ok(doc)
}

pub async fn list_workouts(
    state: &AppState,
    user_id: ObjectId,
    filter: &WorkoutListFilter,
) -> Result<Vec<WorkoutDoc>, AppError> {
    let mut doc_filter = doc! { "userId": user_id };
    let mut date_filter = Document::new();
    if let Some(f) = &filter.from {
        date_filter.insert("$gte", f.clone());
    }
    if let Some(t) = &filter.to {
        date_filter.insert("$lte", t.clone());
    }
    if !date_filter.is_empty() {
        doc_filter.insert("dateKey", date_filter);
    }
    if let Some(pid) = filter.program_id {
        doc_filter.insert("programId", pid);
    }
    if let Some(kind) = &filter.kind {
        doc_filter.insert("kind", kind.clone());
    }
    let limit = filter.limit.unwrap_or(50).min(200);
    let mut cursor = workouts_coll(&db(state)?)
        .find(doc_filter)
        .sort(doc! { "dateKey": -1 })
        .limit(limit)
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn get_workout(
    state: &AppState,
    user_id: ObjectId,
    id: &str,
) -> Result<WorkoutDoc, AppError> {
    let oid = parse_program_id(id)?;
    workouts_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy buổi tập"))
}

pub async fn update_workout(
    state: &AppState,
    user_id: ObjectId,
    id: &str,
    data: &ValidatedWorkoutUpdate,
) -> Result<WorkoutDoc, AppError> {
    let mut doc = get_workout(state, user_id, id).await?;
    if let Some(sets) = &data.sets {
        doc.sets = sets.iter().map(vset_to_doc).collect();
        doc.computed = compute_session(sets);
    }
    if let Some(n) = &data.notes {
        doc.notes = n.clone();
    }
    if let Some(d) = data.duration_min {
        doc.duration_min = Some(d);
    }
    if let Some(dn) = &data.day_name {
        doc.day_name = dn.clone();
    }
    doc.updated_at = Some(now_dt());
    workouts_coll(&db(state)?)
        .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
        .await?;
    Ok(doc)
}

pub async fn delete_workout(state: &AppState, user_id: ObjectId, id: &str) -> Result<(), AppError> {
    let oid = parse_program_id(id)?;
    let res = workouts_coll(&db(state)?)
        .delete_one(doc! { "_id": oid, "userId": user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy buổi tập"));
    }
    Ok(())
}

pub async fn progression_for_exercise(
    state: &AppState,
    user_id: ObjectId,
    exercise: &str,
) -> Result<Vec<ProgressionPointDto>, AppError> {
    let mut cursor = workouts_coll(&db(state)?)
        .find(doc! { "userId": user_id, "sets.exercise": exercise })
        .sort(doc! { "dateKey": -1, "createdAt": -1 })
        .limit(200)
        .await?;
    let mut sessions: Vec<WorkoutDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        sessions.push(item?);
    }
    sessions.reverse();
    let mut points = Vec::new();
    for session in &sessions {
        let sets: Vec<&WorkoutSetDoc> = session
            .sets
            .iter()
            .filter(|s| s.exercise == exercise)
            .collect();
        if sets.is_empty() {
            continue;
        }
        let mut best = 0.0f64;
        let mut best_set: Option<&WorkoutSetDoc> = None;
        for set in &sets {
            if let Ok(est) = estimate_one_rep_max(set.weight_kg, set.reps as f64) {
                if est.average > best {
                    best = est.average;
                    best_set = Some(set);
                }
            }
        }
        points.push(ProgressionPointDto {
            date_key: session.date_key.clone(),
            estimated_1rm: (best * 10.0).round() / 10.0,
            best_weight_kg: best_set.map(|s| s.weight_kg),
            best_reps: best_set.map(|s| s.reps as f64),
            tonnage: session.computed.tonnage.unwrap_or(0.0),
        });
    }
    Ok(points)
}

pub async fn suggestions_for_program_day(
    state: &AppState,
    user_id: ObjectId,
    program: &ProgramDoc,
    day_name_query: &str,
) -> Result<Value, AppError> {
    let day = program
        .days
        .iter()
        .find(|d| d.name == day_name_query)
        .or_else(|| program.days.first())
        .ok_or_else(|| AppError::bad_request("Giáo án chưa có ngày tập nào"))?;

    let names: Vec<String> = day.exercises.iter().map(|e| e.name.clone()).collect();
    let mut recent: Vec<WorkoutDoc> = Vec::new();
    if !names.is_empty() {
        let mut cursor = workouts_coll(&db(state)?)
            .find(doc! { "userId": user_id, "sets.exercise": { "$in": names.clone() } })
            .sort(doc! { "dateKey": -1 })
            .limit(60)
            .await?;
        while let Some(item) = cursor.next().await {
            recent.push(item?);
        }
    }

    let exercise_ids: Vec<ObjectId> = day.exercises.iter().filter_map(|e| e.exercise_id).collect();
    let mut equipment_by_id: HashMap<String, Vec<String>> = HashMap::new();
    if !exercise_ids.is_empty() {
        let mut cursor = exercises_coll(&db(state)?)
            .find(doc! { "_id": { "$in": exercise_ids } })
            .await?;
        while let Some(item) = cursor.next().await {
            let ex = item?;
            equipment_by_id.insert(ex.id.to_hex(), ex.equipment.clone());
        }
    }

    let first_session = workouts_coll(&db(state)?)
        .find_one(doc! { "userId": user_id, "programId": program.id })
        .sort(doc! { "dateKey": 1 })
        .await?;

    let mut suggestions: Vec<Value> = Vec::new();
    for exercise in &day.exercises {
        let session = recent
            .iter()
            .find(|s| s.sets.iter().any(|set| set.exercise == exercise.name));
        let last_sets: Vec<&WorkoutSetDoc> = session
            .map(|s| {
                s.sets
                    .iter()
                    .filter(|set| set.exercise == exercise.name)
                    .collect()
            })
            .unwrap_or_default();
        let progression_sets: Vec<ProgressionSet> = last_sets
            .iter()
            .map(|s| ProgressionSet {
                weight_kg: s.weight_kg,
                reps: s.reps as f64,
                rir: s.rir,
            })
            .collect();
        let suggestion = build_progression_suggestion(
            &progression_sets,
            exercise.rep_range.min,
            exercise.rep_range.max,
            exercise.target_rir,
        );
        let mut item = serde_json::to_value(program_exercise_to_dto(exercise))
            .map_err(|_| AppError::internal())?;
        if let Value::Object(ref mut obj) = item {
            obj.insert(
                "equipment".to_string(),
                json!(exercise
                    .exercise_id
                    .and_then(|id| equipment_by_id.get(&id.to_hex()))
                    .cloned()
                    .unwrap_or_default()),
            );
            obj.insert(
                "lastDate".to_string(),
                json!(session.map(|s| s.date_key.clone())),
            );
            obj.insert(
                "lastSets".to_string(),
                json!(last_sets
                    .iter()
                    .map(|s| workout_set_to_dto(s))
                    .collect::<Vec<_>>()),
            );
            obj.insert(
                "suggestion".to_string(),
                serde_json::to_value(&suggestion).map_err(|_| AppError::internal())?,
            );
        }
        suggestions.push(item);
    }

    let deload: Option<DeloadStatus> = deload_status(
        first_session.as_ref().map(|s| s.date.timestamp_millis()),
        program.deload_every_weeks,
        now_dt().timestamp_millis(),
    );

    Ok(json!({
        "dayName": day.name,
        "suggestions": suggestions,
        "cardio": serde_json::to_value(
            day.cardio
                .iter()
                .map(|c| crate::contract::ProgramCardioDto {
                    activity: c.activity.clone(),
                    duration_min: c.duration_min,
                    distance_km: c.distance_km,
                    intensity: c.intensity.clone(),
                    notes: c.notes.clone(),
                })
                .collect::<Vec<_>>()
        )
        .map_err(|_| AppError::internal())?,
        "deload": serde_json::to_value(&deload).map_err(|_| AppError::internal())?,
    }))
}

pub async fn list_evaluations(
    state: &AppState,
    user_id: ObjectId,
    program_id_str: &str,
) -> Result<Vec<crate::contract::PlanEvaluationDto>, AppError> {
    let oid = parse_program_id(program_id_str)?;
    let mut cursor = evaluations_coll(&db(state)?)
        .find(doc! { "userId": user_id, "programId": oid })
        .sort(doc! { "createdAt": -1 })
        .limit(20)
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        let doc = item?;
        out.push(crate::training::doc::evaluation_to_dto(&doc));
    }
    Ok(out)
}

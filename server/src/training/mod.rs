pub mod cardio;
pub mod doc;
pub mod health;
pub mod metrics;
pub mod planner;
pub mod service;
pub mod suggest;
pub mod templates;
pub mod validation;
pub mod validation_workout;
pub mod workouts;

use std::collections::HashMap;

use axum::{
    extract::{Json, Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::{get, post},
    Router,
};
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    error::AppError,
};

use doc::{exercise_to_dto, program_to_dto, workout_to_dto};
use service::{
    apply_changes_to_days, compute_volume, create_program, create_workout, delete_program,
    delete_workout, get_program, get_workout, list_evaluations, list_exercises, list_programs,
    list_workouts, progression_for_exercise, suggest_program, suggestions_for_program_day,
    update_program, update_workout,
};
use validation::{
    parse_workout_list_query, validate_apply_changes, validate_program_create,
    validate_program_update, validate_suggest, validate_workout_create, validate_workout_update,
    ApplyChangesInput, ProgramInput, SuggestInput, WorkoutCreateInput, WorkoutUpdateInput,
};

fn ai_not_implemented() -> AppError {
    AppError::coded(
        StatusCode::NOT_IMPLEMENTED,
        "NOT_IMPLEMENTED",
        "Tính năng AI đang được chuyển sang bản Rust ở giai đoạn S6",
    )
}

pub async fn list_exercises_handler(
    State(state): State<AppState>,
    _auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let exercises = list_exercises(
        &state,
        query.get("q").cloned(),
        query.get("muscle").cloned(),
        query.get("equipment").cloned(),
    )
    .await?;
    let dtos: Vec<_> = exercises.iter().map(exercise_to_dto).collect();
    Ok(Json(json!({ "data": { "exercises": dtos } })))
}

pub async fn suggest(
    State(state): State<AppState>,
    _auth: AuthUser,
    payload: JsonBody<SuggestInput>,
) -> Result<impl IntoResponse, AppError> {
    let params = validate_suggest(payload.0?)?;
    let result = suggest_program(&state, &params).await?;
    let mut data = serde_json::to_value(&result).map_err(|_| AppError::internal())?;
    if let Value::Object(ref mut obj) = data {
        let split_label = result.split_label.clone();
        let name = params.name.clone().unwrap_or_else(|| {
            format!(
                "Giáo án {} buổi/tuần · {}",
                result.days_per_week, split_label
            )
        });
        obj.insert("name".to_string(), Value::String(name));
        obj.insert("goal".to_string(), Value::String(params.goal.clone()));
        obj.insert(
            "experience".to_string(),
            Value::String(params.experience.clone()),
        );
    }
    Ok(Json(json!({ "data": data })))
}

pub async fn ai_suggest_deferred() -> Response {
    ai_not_implemented().into_response()
}

pub async fn create(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<ProgramInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_program_create(payload.0?)?;
    let program = create_program(&state, auth.user_id, &data).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "program": program_to_dto(&program) } })),
    ))
}

pub async fn list(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let programs = list_programs(&state, auth.user_id).await?;
    let dtos: Vec<_> = programs.iter().map(program_to_dto).collect();
    Ok(Json(json!({ "data": { "programs": dtos } })))
}

pub async fn get_one(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let program = get_program(&state, auth.user_id, &id).await?;
    let volume = compute_volume(&program);
    Ok(Json(
        json!({ "data": { "program": program_to_dto(&program), "volume": volume } }),
    ))
}

pub async fn update(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<ProgramInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_program_update(payload.0?)?;
    let program = update_program(&state, auth.user_id, &id, &data).await?;
    let volume = compute_volume(&program);
    Ok(Json(
        json!({ "data": { "program": program_to_dto(&program), "volume": volume } }),
    ))
}

pub async fn remove(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_program(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn volume(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let program = get_program(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": compute_volume(&program) })))
}

pub async fn suggestions(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let program = get_program(&state, auth.user_id, &id).await?;
    let day_name: String = query
        .get("dayName")
        .map(|s| s.chars().take(80).collect())
        .unwrap_or_default();
    let result = suggestions_for_program_day(&state, auth.user_id, &program, &day_name).await?;
    Ok(Json(json!({ "data": result })))
}

pub async fn apply_changes(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<ApplyChangesInput>,
) -> Result<Response, AppError> {
    let changes = validate_apply_changes(payload.0?)?;
    let mut program = get_program(&state, auth.user_id, &id).await?;
    let (applied, skipped) = apply_changes_to_days(&mut program.days, &changes);
    if applied.is_empty() {
        let skipped_value = serde_json::to_value(&skipped).unwrap_or(Value::Null);
        return Ok((
            StatusCode::BAD_REQUEST,
            Json(json!({ "error": {
                "code": "NO_CHANGES_APPLIED",
                "message": "Không có thay đổi nào hợp lệ để áp dụng",
                "details": skipped_value,
            }})),
        )
            .into_response());
    }
    program.updated_at = Some(crate::auth::store::now_dt());
    crate::training::doc::programs_coll(&crate::auth::service::db(&state)?)
        .replace_one(
            bson::doc! { "_id": program.id, "userId": auth.user_id },
            &program,
        )
        .await?;
    let volume = compute_volume(&program);
    Ok(Json(json!({ "data": {
        "program": program_to_dto(&program),
        "volume": volume,
        "applied": applied,
        "skipped": skipped,
    }}))
    .into_response())
}

pub async fn evaluate_deferred(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<Response, AppError> {
    let _program = get_program(&state, auth.user_id, &id).await?;
    Ok(ai_not_implemented().into_response())
}

pub async fn evaluations(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let items = list_evaluations(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "evaluations": items } })))
}

pub async fn create_workout_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<WorkoutCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_workout_create(payload.0?)?;
    let workout = create_workout(&state, auth.user_id, &data).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "workout": workout_to_dto(&workout) } })),
    ))
}

pub async fn list_workouts_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let filter = parse_workout_list_query(&query)?;
    let workouts = list_workouts(&state, auth.user_id, &filter).await?;
    let dtos: Vec<_> = workouts.iter().map(workout_to_dto).collect();
    Ok(Json(json!({ "data": { "workouts": dtos } })))
}

pub async fn get_workout_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let workout = get_workout(&state, auth.user_id, &id).await?;
    Ok(Json(
        json!({ "data": { "workout": workout_to_dto(&workout) } }),
    ))
}

pub async fn update_workout_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<WorkoutUpdateInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_workout_update(payload.0?)?;
    let workout = update_workout(&state, auth.user_id, &id, &data).await?;
    Ok(Json(
        json!({ "data": { "workout": workout_to_dto(&workout) } }),
    ))
}

pub async fn delete_workout_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_workout(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn progression(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(exercise): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let exercise: String = exercise.chars().take(200).collect();
    let points = progression_for_exercise(&state, auth.user_id, &exercise).await?;
    Ok(Json(
        json!({ "data": { "exercise": exercise, "points": points } }),
    ))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/exercises", get(list_exercises_handler))
        .route("/programs/suggest", post(suggest))
        .route("/programs/suggest-ai", post(ai_suggest_deferred))
        .route("/programs", get(list).post(create))
        .route("/programs/{id}", get(get_one).patch(update).delete(remove))
        .route("/programs/{id}/volume", get(volume))
        .route("/programs/{id}/suggestions", get(suggestions))
        .route("/programs/{id}/apply-changes", post(apply_changes))
        .route("/programs/{id}/evaluate", post(evaluate_deferred))
        .route("/programs/{id}/evaluations", get(evaluations))
        .route("/workouts/progression/{exercise}", get(progression))
        .route(
            "/workouts",
            get(list_workouts_handler).post(create_workout_handler),
        )
        .route(
            "/workouts/{id}",
            get(get_workout_handler)
                .patch(update_workout_handler)
                .delete(delete_workout_handler),
        )
}

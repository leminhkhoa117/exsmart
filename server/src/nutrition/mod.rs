pub mod doc;
pub mod foods;
pub mod gtin;
pub mod plan_adherence;
pub mod plan_logic;
pub mod plans;
pub mod service;
pub mod validation;
pub mod validation_plans;

use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{Json, Path, Query, State},
    http::{HeaderValue, StatusCode},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
    Router,
};
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{account::today_key_vn, extract::AuthUser, validation::JsonBody},
    contract::TotalsDto,
    error::AppError,
};

use plan_logic::Totals;
use service::{
    activate_meal_plan, adherence_for_plan, create_favorite, create_manual_meal, create_meal_plan,
    delete_favorite, delete_meal, delete_meal_plan, find_week, get_barcode_product, get_meal,
    get_meal_plan, list_favorites, list_meal_plans, list_meals, list_plan_reviews, meal_summary,
    plan_to_dto, serve_meal_photo, update_meal, update_meal_plan, use_favorite,
};
use validation::{
    parse_meal_list_query, validate_favorite_create, validate_manual_meal,
    validate_manual_meal_update, validate_meal_plan_create, validate_meal_plan_suggest,
    FavoriteCreateInput, ManualMealInput, ManualMealUpdateInput, MealPlanCreateInput,
    MealPlanSuggestInput,
};

fn totals_dto(t: Totals) -> TotalsDto {
    t
}

fn ai_not_implemented() -> AppError {
    AppError::coded(
        StatusCode::NOT_IMPLEMENTED,
        "NOT_IMPLEMENTED",
        "Tính năng AI đang được chuyển sang bản Rust ở giai đoạn S6",
    )
}

/* Meals */

pub async fn list_meals_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let parsed = parse_meal_list_query(&query)?;
    let meals = list_meals(&state, auth.user_id, parsed.date, parsed.from, parsed.to).await?;
    let dtos: Vec<_> = meals.iter().map(|m| m.to_dto()).collect();
    Ok(Json(json!({ "data": { "meals": dtos } })))
}

pub async fn summary_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let parsed = parse_meal_list_query(&query)?;
    let date_key = parsed.date.unwrap_or_else(today_key_vn);
    let (count, totals) = meal_summary(&state, auth.user_id, &date_key).await?;
    Ok(Json(
        json!({ "data": { "dateKey": date_key, "meals": count, "totals": totals_dto(totals) } }),
    ))
}

pub async fn create_manual_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<ManualMealInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_manual_meal(payload.0?)?;
    let meal = create_manual_meal(&state, auth.user_id, data).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "meal": meal.to_dto() } })),
    ))
}

pub async fn update_meal_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<ManualMealUpdateInput>,
) -> Result<impl IntoResponse, AppError> {
    let _meal = get_meal(&state, auth.user_id, &id).await?;
    let data = validate_manual_meal_update(payload.0?)?;
    let meal = update_meal(&state, auth.user_id, &id, data).await?;
    Ok(Json(json!({ "data": { "meal": meal.to_dto() } })))
}

pub async fn delete_meal_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_meal(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn serve_photo_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let (bytes, mime) = serve_meal_photo(&state, auth.user_id, &id).await?;
    Ok((
        [
            (
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_str(&mime)
                    .unwrap_or(HeaderValue::from_static("application/octet-stream")),
            ),
            (
                axum::http::header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=3600"),
            ),
        ],
        Bytes::from(bytes),
    ))
}

pub async fn create_photo_meal_deferred() -> Response {
    ai_not_implemented().into_response()
}

pub async fn estimate_deferred() -> Response {
    ai_not_implemented().into_response()
}

/* Meal plans */

pub async fn list_plans_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let plans = list_meal_plans(&state, auth.user_id).await?;
    let dtos: Vec<_> = plans.iter().map(plan_to_dto).collect();
    Ok(Json(
        json!({ "data": { "plans": dtos, "todayKey": today_key_vn() } }),
    ))
}

pub async fn create_plan_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<MealPlanCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_meal_plan_create(payload.0?)?;
    let plan = create_meal_plan(&state, auth.user_id, data).await?;
    Ok((
        StatusCode::CREATED,
        Json(json!({ "data": { "plan": plan_to_dto(&plan) } })),
    ))
}

pub async fn update_plan_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<MealPlanCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_meal_plan_create(payload.0?)?;
    let plan = update_meal_plan(&state, auth.user_id, &id, data).await?;
    let dto = plan_to_dto(&plan);
    Ok(Json(json!({ "data": { "plan": dto } })))
}

pub async fn activate_plan_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let plan = activate_meal_plan(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "plan": plan_to_dto(&plan) } })))
}

pub async fn delete_plan_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_meal_plan(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub async fn suggest_ai_deferred(
    State(state): State<AppState>,
    _auth: AuthUser,
    payload: JsonBody<MealPlanSuggestInput>,
) -> Result<Response, AppError> {
    let _ = &state;
    let (start_date, end_date) = validate_meal_plan_suggest(payload.0?)?;
    let _range = plan_logic::validate_meal_plan_range(&start_date, &end_date)
        .map_err(AppError::bad_request)?;
    if start_date < today_key_vn() {
        return Err(AppError::bad_request(
            "Ngày bắt đầu không được trước hôm nay",
        ));
    }
    Ok(ai_not_implemented().into_response())
}

pub async fn adherence_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let plan = get_meal_plan(&state, auth.user_id, &id).await?;
    let week = find_week(&plan, query.get("weekStart").map(|s| s.as_str()))?;
    let stats = adherence_for_plan(&state, &plan, &week).await?;
    let review = crate::nutrition::doc::meal_plan_reviews_coll(&crate::auth::service::db(&state)?)
        .find_one(bson::doc! { "userId": auth.user_id, "planId": plan.id, "weekStart": week.start.clone() })
        .await?;
    Ok(Json(json!({ "data": {
        "week": week,
        "adherence": stats,
        "todayKey": today_key_vn(),
        "review": review.map(|r| r.to_dto()),
    }})))
}

pub async fn reviews_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let plan = get_meal_plan(&state, auth.user_id, &id).await?;
    let weeks = plan_logic::meal_plan_week_windows(&plan.start_date, &plan.end_date)
        .map_err(AppError::bad_request)?;
    let items = list_plan_reviews(&state, auth.user_id, &plan).await?;
    let today = today_key_vn();
    let week_dtos: Vec<Value> = weeks
        .iter()
        .map(|w| {
            let review = items.iter().find(|r| r.week_start == w.start);
            json!({
                "weekIndex": w.week_index,
                "label": w.label,
                "start": w.start,
                "end": w.end,
                "days": w.days,
                "isPast": w.end <= today,
                "hasReview": review.is_some(),
                "score": review.map(|r| r.score),
                "grade": review.map(|r| r.grade.clone()).unwrap_or_default(),
                "reviewId": review.map(|r| r.id.to_hex()),
            })
        })
        .collect();
    let review_dtos: Vec<_> = items.iter().map(|r| r.to_dto()).collect();
    Ok(Json(json!({ "data": {
        "weeks": week_dtos,
        "reviews": review_dtos,
        "todayKey": today,
    }})))
}

pub async fn evaluate_week_deferred(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
    payload: JsonBody<Value>,
) -> Result<Response, AppError> {
    let plan = get_meal_plan(&state, auth.user_id, &id).await?;
    let week_start = payload
        .0
        .as_ref()
        .ok()
        .and_then(|v| v.get("weekStart"))
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let week = find_week(&plan, Some(&week_start))?;
    let _stats = adherence_for_plan(&state, &plan, &week).await?;
    Ok(ai_not_implemented().into_response())
}

/* Foods */

pub async fn barcode_handler(
    State(state): State<AppState>,
    _auth: AuthUser,
    Path(code): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let validation = gtin::validate_gtin(&code);
    if !validation.ok {
        return Err(AppError::bad_request(validation.message));
    }
    let product = get_barcode_product(&state, &validation.code).await?;
    Ok(Json(json!({ "data": product })))
}

pub async fn list_favorites_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let favorites = list_favorites(&state, auth.user_id).await?;
    let dtos: Vec<_> = favorites.iter().map(|f| f.to_dto()).collect();
    Ok(Json(json!({ "data": { "favorites": dtos } })))
}

pub async fn create_favorite_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<FavoriteCreateInput>,
) -> Result<impl IntoResponse, AppError> {
    let data = validate_favorite_create(payload.0?)?;
    let (favorite, created) = create_favorite(&state, auth.user_id, data).await?;
    let status = if created {
        StatusCode::CREATED
    } else {
        StatusCode::OK
    };
    Ok((
        status,
        Json(json!({ "data": { "favorite": favorite.to_dto() } })),
    ))
}

pub async fn use_favorite_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let favorite = use_favorite(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "favorite": favorite.to_dto() } })))
}

pub async fn delete_favorite_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    delete_favorite(&state, auth.user_id, &id).await?;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router(state: AppState) -> Router<AppState> {
    Router::new()
        .route("/meals", post(create_photo_meal_deferred))
        .route("/meals/manual", post(create_manual_handler))
        .route("/meals/estimate", post(estimate_deferred))
        .route("/meals/summary", get(summary_handler))
        .route("/meals", get(list_meals_handler))
        .route("/meals/{id}/photo", get(serve_photo_handler))
        .route(
            "/meals/{id}",
            axum::routing::patch(update_meal_handler).delete(delete_meal_handler),
        )
        .route("/meal-plans/suggest-ai", post(suggest_ai_deferred))
        .route(
            "/meal-plans",
            get(list_plans_handler).post(create_plan_handler),
        )
        .route(
            "/meal-plans/{id}",
            axum::routing::put(update_plan_handler).delete(delete_plan_handler),
        )
        .route("/meal-plans/{id}/activate", post(activate_plan_handler))
        .route("/meal-plans/{id}/adherence", get(adherence_handler))
        .route(
            "/meal-plans/{id}/reviews",
            get(reviews_handler).post(evaluate_week_deferred),
        )
        .route(
            "/foods/barcode/{code}",
            get(barcode_handler).layer(axum::middleware::from_fn_with_state(
                state.clone(),
                crate::auth::rate::barcode_limiter_mw,
            )),
        )
        .route(
            "/foods/favorites",
            get(list_favorites_handler).post(create_favorite_handler),
        )
        .route("/foods/favorites/{id}/use", post(use_favorite_handler))
        .route("/foods/favorites/{id}", delete(delete_favorite_handler))
}

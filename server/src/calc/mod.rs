pub mod engine;
pub mod registry;
pub mod trend;

use std::collections::HashMap;

use axum::{
    extract::{Json, Path, Query, State},
    routing::{delete, get, post},
    Router,
};
use bson::{doc, oid::ObjectId, DateTime};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{extract::AuthUser, validation::JsonBody},
    contract::CalcHistoryItem,
    error::AppError,
};

use registry::run_calculator;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct CalcHistoryDoc {
    #[serde(rename = "_id")]
    id: ObjectId,
    #[serde(rename = "userId")]
    user_id: ObjectId,
    #[serde(rename = "type")]
    typ: String,
    inputs: Value,
    outputs: Value,
    date: DateTime,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    updated_at: Option<DateTime>,
}

fn histories_coll(state: &AppState) -> Result<mongodb::Collection<CalcHistoryDoc>, AppError> {
    let database = crate::auth::service::db(state)?;
    Ok(database.collection::<CalcHistoryDoc>("calchistories"))
}

fn to_item(doc: &CalcHistoryDoc) -> CalcHistoryItem {
    CalcHistoryItem {
        id: doc.id.to_hex(),
        user_id: doc.user_id.to_hex(),
        typ: doc.typ.clone(),
        inputs: doc.inputs.clone(),
        outputs: doc.outputs.clone(),
        date: crate::auth::store::fmt_dt(&doc.date),
        created_at: doc.created_at.as_ref().map(crate::auth::store::fmt_dt),
        updated_at: doc.updated_at.as_ref().map(crate::auth::store::fmt_dt),
    }
}

pub async fn calculate(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(typ): Path<String>,
    Query(query): Query<HashMap<String, String>>,
    payload: JsonBody<Value>,
) -> Result<Json<Value>, AppError> {
    let input = payload.0?;
    let output = run_calculator(&typ, &input)?;
    if query.get("save").map(|s| s.as_str()) == Some("true") {
        let now = crate::auth::store::now_dt();
        let doc = CalcHistoryDoc {
            id: ObjectId::new(),
            user_id: auth.user_id,
            typ: typ.clone(),
            inputs: input.clone(),
            outputs: output.clone(),
            date: now,
            created_at: Some(now),
            updated_at: Some(now),
        };
        histories_coll(&state)?.insert_one(&doc).await?;
    }
    Ok(Json(
        json!({ "data": { "type": typ, "inputs": input, "output": output } }),
    ))
}

pub async fn list_history(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Value>, AppError> {
    let mut cursor = histories_coll(&state)?
        .find(doc! { "userId": auth.user_id })
        .sort(doc! { "date": -1 })
        .limit(50)
        .await?;
    let mut items = Vec::new();
    while let Some(doc) = cursor.next().await {
        items.push(to_item(&doc?));
    }
    Ok(Json(json!({ "data": { "history": items } })))
}

pub async fn clear_history(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<Json<Value>, AppError> {
    let res = histories_coll(&state)?
        .delete_many(doc! { "userId": auth.user_id })
        .await?;
    Ok(Json(
        json!({ "data": { "ok": true, "deleted": res.deleted_count } }),
    ))
}

pub async fn delete_history_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<Json<Value>, AppError> {
    let oid = ObjectId::parse_str(&id).map_err(|_| {
        AppError::coded(
            axum::http::StatusCode::BAD_REQUEST,
            "INVALID_ID",
            "ID lịch sử không hợp lệ",
        )
    })?;
    let res = histories_coll(&state)?
        .delete_one(doc! { "_id": oid, "userId": auth.user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy lịch sử tính toán"));
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/history", get(list_history).delete(clear_history))
        .route("/history/{id}", delete(delete_history_item))
        .route("/{type}", post(calculate))
}

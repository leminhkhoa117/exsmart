//! Barcode (cache + upstream Open Food Facts) va mon yeu thich (tach tu service.rs).

use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{service::db, store::now_dt},
    error::AppError,
};

use super::{
    doc::{food_caches_coll, food_favorites_coll, FoodFavoriteDoc},
    gtin::{normalize_open_food_facts_product, NormalizedProduct},
    plan_logic::{sum_totals_raw, Totals},
    validation::ValidatedFavorite,
};

/* Foods: barcode + favorites */

const FOUND_TTL_MS: i64 = 30 * 24 * 60 * 60 * 1000;
const MISSING_TTL_MS: i64 = 7 * 24 * 60 * 60 * 1000;

fn off_user_agent(state: &AppState) -> String {
    let configured = state.config.openfoodfacts_user_agent.trim();
    if !configured.is_empty() {
        return configured.to_string();
    }
    format!("PTBrain/1.0 ({})", state.config.contact_email.trim())
}

async fn fetch_open_food_facts(state: &AppState, gtin: &str) -> Result<Option<Value>, AppError> {
    let base = if state.config.openfoodfacts_base_url.trim().is_empty() {
        "https://world.openfoodfacts.org".to_string()
    } else {
        state
            .config
            .openfoodfacts_base_url
            .trim()
            .trim_end_matches('/')
            .to_string()
    };
    let url = format!("{base}/api/v3/product/{gtin}.json");
    let upstream_err = || {
        AppError::coded(
            axum::http::StatusCode::BAD_GATEWAY,
            "UPSTREAM_UNAVAILABLE",
            "Chưa tra cứu được mã vạch lúc này. Thử lại sau ít phút.",
        )
    };
    for attempt in 0..=1 {
        let send_result = state
            .http_client
            .get(&url)
            .header("User-Agent", off_user_agent(state))
            .header("Accept", "application/json")
            .timeout(std::time::Duration::from_secs(10))
            .send()
            .await;
        match send_result {
            Ok(resp) => {
                let status = resp.status();
                if status.as_u16() == 404 {
                    return Ok(None);
                }
                if status.as_u16() == 503 && attempt == 0 {
                    continue;
                }
                if !status.is_success() {
                    return Err(upstream_err());
                }
                match resp.json::<Value>().await {
                    Ok(v) => return Ok(Some(v)),
                    Err(_) => {
                        if attempt == 0 {
                            continue;
                        }
                        return Err(upstream_err());
                    }
                }
            }
            Err(_) => {
                if attempt == 0 {
                    continue;
                }
                return Err(upstream_err());
            }
        }
    }
    Err(upstream_err())
}

pub async fn get_barcode_product(state: &AppState, gtin: &str) -> Result<Value, AppError> {
    let database = db(state)?;
    if let Some(cached) = food_caches_coll(&database)
        .find_one(doc! { "gtin": gtin })
        .await?
    {
        let age = now_dt().timestamp_millis()
            - cached.updated_at.map(|t| t.timestamp_millis()).unwrap_or(0);
        let ttl = if cached.found {
            FOUND_TTL_MS
        } else {
            MISSING_TTL_MS
        };
        if age < ttl {
            return Ok(cached.payload);
        }
    }
    let raw = fetch_open_food_facts(state, gtin).await?;
    let normalized: Option<NormalizedProduct> = raw
        .as_ref()
        .and_then(|v| v.get("product"))
        .and_then(|p| normalize_open_food_facts_product(p, gtin));
    let payload: Value = match &normalized {
        Some(n) => serde_json::to_value(n).map_err(|_| AppError::internal())?,
        None => json!({ "found": false, "gtin": gtin }),
    };
    let now = now_dt();
    food_caches_coll(&database)
        .update_one(
            doc! { "gtin": gtin },
            doc! {
                "$set": {
                    "found": normalized.is_some(),
                    "source": normalized.as_ref().map(|n| n.source.clone()).unwrap_or_default(),
                    "payload": bson::to_bson(&payload).map_err(|_| AppError::internal())?,
                    "updatedAt": now,
                },
                "$setOnInsert": { "gtin": gtin, "createdAt": now }
            },
        )
        .upsert(true)
        .await?;
    Ok(payload)
}

pub async fn list_favorites(
    state: &AppState,
    user_id: ObjectId,
) -> Result<Vec<FoodFavoriteDoc>, AppError> {
    let mut cursor = food_favorites_coll(&db(state)?)
        .find(doc! { "userId": user_id })
        .sort(doc! { "lastUsedAt": -1, "useCount": -1 })
        .limit(50)
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn create_favorite(
    state: &AppState,
    user_id: ObjectId,
    data: ValidatedFavorite,
) -> Result<(FoodFavoriteDoc, bool), AppError> {
    let mut calories = data.calories;
    let mut protein_g = data.protein_g;
    let mut carbs_g = data.carbs_g;
    let mut fat_g = data.fat_g;
    if data.kind == "meal" {
        let raw = sum_totals_raw(
            &data
                .items
                .iter()
                .map(|i| Totals {
                    calories: i.calories,
                    protein_g: i.protein_g,
                    carbs_g: i.carbs_g,
                    fat_g: i.fat_g,
                })
                .collect::<Vec<_>>(),
        );
        calories = raw.calories;
        protein_g = raw.protein_g;
        carbs_g = raw.carbs_g;
        fat_g = raw.fat_g;
    }
    let items = data
        .items
        .iter()
        .map(|i| super::doc::FavoriteItemDoc {
            name: i.name.clone(),
            portion: i.portion.clone(),
            grams: i.grams,
            calories: Some(i.calories),
            protein_g: Some(i.protein_g),
            carbs_g: Some(i.carbs_g),
            fat_g: Some(i.fat_g),
        })
        .collect::<Vec<_>>();
    let database = db(state)?;
    let existing = food_favorites_coll(&database)
        .find_one(
            doc! { "userId": user_id, "name": data.name.clone(), "portion": data.portion.clone() },
        )
        .await?;
    let now = now_dt();
    if let Some(mut doc) = existing {
        doc.kind = data.kind.clone();
        doc.items = items;
        doc.grams = data.grams;
        doc.calories = Some(calories);
        doc.protein_g = Some(protein_g);
        doc.carbs_g = Some(carbs_g);
        doc.fat_g = Some(fat_g);
        doc.source = data.source.clone();
        doc.last_used_at = Some(now);
        doc.updated_at = Some(now);
        food_favorites_coll(&database)
            .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
            .await?;
        return Ok((doc, false));
    }
    let doc = FoodFavoriteDoc {
        id: ObjectId::new(),
        user_id,
        kind: data.kind.clone(),
        items,
        name: data.name.clone(),
        portion: data.portion.clone(),
        grams: data.grams,
        calories: Some(calories),
        protein_g: Some(protein_g),
        carbs_g: Some(carbs_g),
        fat_g: Some(fat_g),
        source: data.source.clone(),
        use_count: 0,
        last_used_at: Some(now),
        created_at: Some(now),
        updated_at: Some(now),
    };
    food_favorites_coll(&database).insert_one(&doc).await?;
    Ok((doc, true))
}

pub async fn use_favorite(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<FoodFavoriteDoc, AppError> {
    let oid = crate::training::service::parse_program_id(id_str)?;
    let database = db(state)?;
    food_favorites_coll(&database)
        .update_one(
            doc! { "_id": oid, "userId": user_id },
            doc! { "$inc": { "useCount": 1 }, "$set": { "lastUsedAt": now_dt(), "updatedAt": now_dt() } },
        )
        .await?;
    food_favorites_coll(&database)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy món thường dùng"))
}

pub async fn delete_favorite(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(), AppError> {
    let oid = crate::training::service::parse_program_id(id_str)?;
    let res = food_favorites_coll(&db(state)?)
        .delete_one(doc! { "_id": oid, "userId": user_id })
        .await?;
    if res.deleted_count == 0 {
        return Err(AppError::not_found("Không tìm thấy món thường dùng"));
    }
    Ok(())
}

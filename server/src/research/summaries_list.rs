//! Danh sach tom tat kem locate/tim kiem (tach tu summaries.rs).

use std::collections::HashMap;

use axum::{
    extract::{Query, State},
    response::IntoResponse,
    Json,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    ai::quota,
    app::AppState,
    auth::{extract::AuthUser, service::db, store::fmt_dt},
    error::AppError,
};

use super::doc::{papers_coll, summaries_coll, SummaryDoc};
use super::reader::expire_stale_summaries_for_user;
use super::summaries::{escape_regex, validation_detail};

struct ListParams {
    q: String,
    favorite_only: bool,
    tag: String,
    limit: i64,
    offset: i64,
}

fn parse_list_params(query: &HashMap<String, String>) -> Result<ListParams, AppError> {
    let mut details: Vec<crate::contract::ErrorDetail> = Vec::new();
    let q = query.get("q").cloned().unwrap_or_default();
    if q.trim().chars().count() > 100 {
        details.push(validation_detail("q", "q tối đa 100 ký tự"));
    }
    let favorite_raw = query.get("favorite").cloned().unwrap_or_default();
    if !favorite_raw.is_empty() && favorite_raw != "true" && favorite_raw != "false" {
        details.push(validation_detail(
            "favorite",
            "favorite phải là true hoặc false",
        ));
    }
    let tag = query.get("tag").cloned().unwrap_or_default();
    if tag.trim().chars().count() > 50 {
        details.push(validation_detail("tag", "tag tối đa 50 ký tự"));
    }
    let parse_int =
        |key: &str, default: i64, details: &mut Vec<crate::contract::ErrorDetail>| -> i64 {
            match query.get(key) {
                None => default,
                Some(raw) => match raw.parse::<i64>() {
                    Ok(v) => v,
                    Err(_) => {
                        details.push(validation_detail(key, format!("{key} phải là số nguyên")));
                        default
                    }
                },
            }
        };
    let limit = parse_int("limit", 100, &mut details).clamp(1, 100);
    let offset = parse_int("offset", 0, &mut details).max(0);
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    Ok(ListParams {
        q: q.trim().to_string(),
        favorite_only: favorite_raw == "true",
        tag: tag.trim().to_string(),
        limit,
        offset,
    })
}

pub async fn list_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let params = parse_list_params(&query)?;
    expire_stale_summaries_for_user(&state, auth.user_id).await?;
    let database = db(&state)?;
    let mut filter = doc! { "userId": auth.user_id };
    if params.favorite_only {
        filter.insert("isFavorite", true);
    }
    if !params.tag.is_empty() {
        filter.insert("tags", params.tag.clone());
    }
    if !params.q.is_empty() {
        let safe = escape_regex(&params.q);
        let regex_partition = |field: &str| -> bson::Document {
            let mut inner = doc! {};
            inner.insert("$regex", safe.clone());
            inner.insert("$options", "i");
            doc! { field: inner }
        };
        let mut paper_cursor = papers_coll(&database)
            .find(doc! {
                "userId": auth.user_id,
                "$or": [
                    regex_partition("title"),
                    regex_partition("doi"),
                ],
            })
            .limit(200)
            .await?;
        let mut paper_ids: Vec<ObjectId> = Vec::new();
        while let Some(item) = paper_cursor.next().await {
            paper_ids.push(item?.id);
        }
        let mut alternatives: Vec<bson::Document> = Vec::new();
        for field in ["tags", "content.tldr", "content.metadata.title"] {
            alternatives.push(regex_partition(field));
        }
        if !paper_ids.is_empty() {
            let mut with_papers: Vec<bson::Document> =
                vec![doc! { "paperId": { "$in": paper_ids } }];
            with_papers.extend(alternatives);
            filter.insert("$or", with_papers);
        } else {
            filter.insert("$or", alternatives);
        }
    }
    let coll = summaries_coll(&database);
    let mut cursor = coll
        .find(filter.clone())
        .sort(doc! { "createdAt": -1 })
        .skip(params.offset as u64)
        .limit(params.limit)
        .await?;
    let mut docs: Vec<SummaryDoc> = Vec::new();
    while let Some(item) = cursor.next().await {
        docs.push(item?);
    }
    let total = coll
        .count_documents(doc! { "userId": auth.user_id })
        .await?;
    let favorites = coll
        .count_documents(doc! { "userId": auth.user_id, "isFavorite": true })
        .await?;
    let filtered = coll.count_documents(filter.clone()).await?;
    let wanted_ids: Vec<ObjectId> = docs.iter().map(|d| d.paper_id).collect();
    let mut paper_map: std::collections::HashMap<ObjectId, super::doc::PaperDoc> =
        std::collections::HashMap::new();
    if !wanted_ids.is_empty() {
        let mut pcursor = papers_coll(&database)
            .find(doc! { "_id": { "$in": wanted_ids } })
            .await?;
        while let Some(item) = pcursor.next().await {
            let paper = item?;
            paper_map.insert(paper.id, paper);
        }
    }
    let items: Vec<Value> = docs
        .iter()
        .map(|s| {
            let paper_value = paper_map.get(&s.paper_id).map(|p| {
                json!({
                    "_id": p.id.to_hex(),
                    "title": p.title,
                    "authors": p.authors,
                    "year": p.year,
                    "journal": p.journal,
                    "doi": p.doi,
                    "evidenceLevel": p.evidence_level,
                    "isOpenAccess": p.is_open_access,
                })
            });
            json!({
                "id": s.id.to_hex(),
                "paper": paper_value.unwrap_or(Value::Null),
                "basedOn": s.based_on,
                "inputType": s.input_type,
                "tldr": s.content.get("tldr").and_then(|v| v.as_str()).unwrap_or(""),
                "evidenceAxes": s.content.get("evidenceAxes").cloned().unwrap_or(Value::Null),
                "tags": s.tags,
                "isFavorite": s.is_favorite,
                "isLegacy": s.is_legacy(),
                "needsReview": s.effective_needs_review(),
                "status": if s.status.is_empty() { "ready" } else { &s.status },
                "progress": s.progress,
                "createdAt": s.created_at.as_ref().map(fmt_dt),
            })
        })
        .collect();
    let has_more = (params.offset.max(0) as u64) + (docs.len() as u64) < filtered;
    Ok(Json(json!({ "data": {
        "summaries": items,
        "stats": { "total": total, "favorites": favorites, "filtered": filtered },
        "page": {
            "limit": params.limit,
            "offset": params.offset,
            "hasMore": has_more,
        },
        "usage": quota::usage_value(&state, auth.user_id).await?,
    }})))
}

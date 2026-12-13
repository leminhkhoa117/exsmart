//! Quota AI theo ngay (port quota.js cu, nang cap len reservation nguyen tu):
//! assert_quota dat truoc 1 luot (findOneAndUpdate co dieu kien kind < limit),
//! record_call chi cong token/chi phi sau khi goi AI (du thanh cong hay that bai o lop tren).

use bson::{doc, oid::ObjectId};
use mongodb::options::ReturnDocument;
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{account::today_key_vn, service::db, store::now_dt},
    error::AppError,
};

use super::client::Usage;

pub const KIND_LABELS: &[(&str, &str)] = &[
    ("summarize", "tóm tắt"),
    ("translate", "dịch bài"),
    ("ask", "hỏi đáp"),
    ("search", "tìm kiếm"),
    ("synthesize", "tổng hợp toàn văn"),
    ("apply", "AI plan"),
    ("quiz", "quiz"),
    ("vision", "phân tích ảnh"),
    ("mealplan", "plan ăn uống"),
    ("muscle", "hỏi về giải phẫu 3D"),
    ("curriculum", "hỏi bài học"),
];

pub fn kind_label(kind: &str) -> &'static str {
    KIND_LABELS
        .iter()
        .find(|(k, _)| *k == kind)
        .map(|(_, label)| *label)
        .unwrap_or("AI")
}

fn quota_exceeded_error(used: i64, limit: i64, kind: &str) -> AppError {
    AppError::coded(
        axum::http::StatusCode::TOO_MANY_REQUESTS,
        "AI_QUOTA_EXCEEDED",
        format!(
            "Bạn đã dùng {used}/{limit} lượt {} hôm nay. Thử lại vào ngày mai.",
            kind_label(kind)
        ),
    )
}

fn kind_value(document: &bson::Document, kind: &str) -> i64 {
    document
        .get(kind)
        .and_then(|v| v.as_i64().or_else(|| v.as_i32().map(|x| x as i64)))
        .unwrap_or(0)
}

/// Dat truoc 1 luot quota nguyen tu; tra ve (da dung truoc reservation, gioi han, dateKey).
/// Reservation da tinh vao quota du AI loi hay thanh cong (tran chi phi dung that).
pub async fn assert_quota(
    state: &AppState,
    user_id: ObjectId,
    kind: &str,
) -> Result<(i64, i64, String), AppError> {
    let date_key = today_key_vn();
    let limit = state.config.ai_daily_limit_per_user as i64;
    let coll = db(state)?.collection::<bson::Document>("aiusages");
    let now = now_dt();
    for _attempt in 0..3 {
        let filter = doc! {
            "userId": user_id,
            "dateKey": date_key.clone(),
            "$or": [
                { kind: { "$lt": limit } },
                { kind: { "$exists": false } },
            ],
        };
        let update = doc! {
            "$inc": { kind: 1 },
            "$setOnInsert": { "createdAt": now },
            "$set": { "updatedAt": now },
        };
        match coll
            .find_one_and_update(filter, update)
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await
        {
            Ok(Some(document_after)) => {
                let after = kind_value(&document_after, kind);
                return Ok((after - 1, limit, date_key));
            }
            Ok(None) => {
                // Doc da ton tai nhung khong khop dieu kien (da cham tran) hoac vua bi xoa.
                if let Some(existing) = coll
                    .find_one(doc! { "userId": user_id, "dateKey": date_key.clone() })
                    .await?
                {
                    let used = kind_value(&existing, kind);
                    if used >= limit {
                        return Err(quota_exceeded_error(used, limit, kind));
                    }
                }
                // Race voi request khac vua tao doc: thu lai reservation.
                continue;
            }
            Err(error) => {
                if format!("{error}").contains("E11000") {
                    continue;
                }
                return Err(error.into());
            }
        }
    }
    let used = coll
        .find_one(doc! { "userId": user_id, "dateKey": date_key.clone() })
        .await?
        .map(|document| kind_value(&document, kind))
        .unwrap_or(limit);
    Err(quota_exceeded_error(used, limit, kind))
}

/// Ghi token/chi phi cua mot lan goi AI (kind da duoc reservation o assert_quota).
pub async fn record_call(
    state: &AppState,
    user_id: ObjectId,
    kind: &str,
    usage: &Usage,
) -> Result<(), AppError> {
    let _ = kind;
    record_usage(state, user_id, usage).await
}

pub async fn record_usage(
    state: &AppState,
    user_id: ObjectId,
    usage: &Usage,
) -> Result<(), AppError> {
    let date_key = today_key_vn();
    let now = now_dt();
    db(state)?
        .collection::<bson::Document>("aiusages")
        .update_one(
            doc! { "userId": user_id, "dateKey": date_key.clone() },
            doc! {
                "$inc": {
                    "tokensIn": usage.input,
                    "tokensOut": usage.output,
                    "costUsd": usage.cost,
                },
                "$setOnInsert": { "createdAt": now },
                "$set": { "updatedAt": now },
            },
        )
        .upsert(true)
        .await?;
    Ok(())
}

/// Dinh dang usage giong getAiUsage cu de nhung vao response {"quota": ...}.
pub async fn usage_value(state: &AppState, user_id: ObjectId) -> Result<Value, AppError> {
    let usage = crate::auth::account::get_ai_usage(state, user_id).await?;
    Ok(serde_json::to_value(&usage).unwrap_or_else(|_| json!({})))
}

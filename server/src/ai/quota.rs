//! Quota AI theo ngay (port quota.js cu): kiem tra truoc khi goi, ghi lai sau khi thanh cong.

use bson::{doc, oid::ObjectId};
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

/// Kiem tra quota truoc khi goi AI (khong tang neu request that bai). Tra ve (da dung, gioi han, dateKey).
pub async fn assert_quota(
    state: &AppState,
    user_id: ObjectId,
    kind: &str,
) -> Result<(i64, i64, String), AppError> {
    let date_key = today_key_vn();
    let limit = state.config.ai_daily_limit_per_user as i64;
    let usage: Option<bson::Document> = db(state)?
        .collection::<bson::Document>("aiusages")
        .find_one(doc! { "userId": user_id, "dateKey": date_key.clone() })
        .await?;
    let used = usage
        .and_then(|d| {
            d.get(kind)
                .and_then(|v| v.as_i64().or_else(|| v.as_i32().map(|x| x as i64)))
        })
        .unwrap_or(0);
    if used >= limit {
        return Err(AppError::coded(
            axum::http::StatusCode::TOO_MANY_REQUESTS,
            "AI_QUOTA_EXCEEDED",
            format!(
                "Bạn đã dùng {used}/{limit} lượt {} hôm nay. Thử lại vào ngày mai.",
                kind_label(kind)
            ),
        ));
    }
    Ok((used, limit, date_key))
}

/// Ghi mot luot goi AI thanh cong: $inc nguyen tu theo (userId, dateKey).
pub async fn record_call(
    state: &AppState,
    user_id: ObjectId,
    kind: &str,
    usage: &Usage,
) -> Result<(), AppError> {
    record_call_delta(state, user_id, kind, usage, 1).await
}

pub async fn record_call_delta(
    state: &AppState,
    user_id: ObjectId,
    kind: &str,
    usage: &Usage,
    delta: i64,
) -> Result<(), AppError> {
    let date_key = today_key_vn();
    let now = now_dt();
    db(state)?
        .collection::<bson::Document>("aiusages")
        .update_one(
            doc! { "userId": user_id, "dateKey": date_key.clone() },
            doc! {
                "$inc": {
                    kind: delta,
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

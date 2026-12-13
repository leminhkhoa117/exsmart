pub mod doc;
pub mod parse;
pub mod service;
pub mod warnings;

use std::collections::HashMap;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Multipart, Path, Query, State},
    http::{HeaderValue, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
    Json, Router,
};
use bson::doc;
use serde_json::{json, Value};

use crate::{
    app::AppState,
    auth::{account::get_user, extract::AuthUser, store::now_dt, validation::JsonBody},
    error::AppError,
    files,
};

use doc::{logs_coll, PhotoDoc};
use service::{
    export_csv, get_body_log, get_summary, list_body_logs, parse_body_log, parse_date_key,
    parse_metrics_range, upsert_body_log,
};

pub async fn list_metrics(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let range = parse_metrics_range(&query)?;
    let logs = list_body_logs(&state, auth.user_id, &range).await?;
    let dtos: Vec<_> = logs.iter().map(doc::to_dto).collect();
    Ok(Json(json!({ "data": { "logs": dtos } })))
}

pub async fn summary(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<HashMap<String, String>>,
) -> Result<impl IntoResponse, AppError> {
    let range = parse_metrics_range(&query)?;
    let data = get_summary(&state, auth.user_id, range.days).await?;
    Ok(Json(json!({ "data": data })))
}

pub async fn get_metric(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(date): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let log = get_body_log(&state, auth.user_id, &date).await?;
    Ok(Json(json!({ "data": { "log": doc::to_dto(&log) } })))
}

pub async fn put_metric(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(date): Path<String>,
    payload: JsonBody<Value>,
) -> Result<impl IntoResponse, AppError> {
    let input = payload.0?;
    let parsed = parse_body_log(&input)?;
    let user = crate::auth::account::get_user(&state, auth.user_id).await?;
    let log = upsert_body_log(&state, &user, &date, parsed).await?;
    Ok(Json(json!({ "data": { "log": doc::to_dto(&log) } })))
}

pub async fn download_csv(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let csv = export_csv(&state, auth.user_id).await?;
    let body = format!("\u{feff}{csv}");
    Ok((
        [
            (
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("text/csv; charset=utf-8"),
            ),
            (
                axum::http::header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"pt-brain-bodylog.csv\""),
            ),
        ],
        body,
    ))
}

fn fmt_num(value: f64) -> String {
    if value.fract() == 0.0 {
        format!("{}", value as i64)
    } else {
        format!("{value}")
    }
}

/// Xuat bao cao Body Log dang PDF (font Noto tieng Viet, dung chung voi Research).
pub async fn download_pdf(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let user = get_user(&state, auth.user_id).await?;
    let range = service::ParsedRange {
        from: None,
        to: None,
        days: None,
    };
    let logs = list_body_logs(&state, auth.user_id, &range).await?;
    let mut lines: Vec<crate::research::export::PdfLine> = vec![
        crate::research::export::PdfLine::Title("Báo cáo Body Log — PT Brain".to_string()),
        crate::research::export::PdfLine::Body(format!(
            "Người dùng: {} <{}>",
            user.name, user.email
        )),
        crate::research::export::PdfLine::Blank,
        crate::research::export::PdfLine::Heading("Lịch sử chỉ số".to_string()),
    ];
    if logs.is_empty() {
        lines.push(crate::research::export::PdfLine::Body(
            "Chưa có bản ghi nào.".to_string(),
        ));
    }
    for log in &logs {
        let mut parts: Vec<String> = vec![format!(
            "{}: nặng {} kg",
            log.date_key,
            fmt_num(log.weight_kg)
        )];
        let measurements = serde_json::to_value(&log.measurements).unwrap_or(Value::Null);
        if let Some(obj) = measurements.as_object() {
            for (key, value) in obj {
                if let Some(num) = value.as_f64() {
                    if num > 0.0 {
                        parts.push(format!("{key} {} cm", fmt_num(num)));
                    }
                }
            }
        }
        if let Some(pct) = log.body_fat_pct {
            parts.push(format!("mỡ cơ thể {}%", fmt_num(pct)));
        }
        if let Some(hr) = log.resting_hr {
            parts.push(format!("nhịp tim nghỉ {} bpm", fmt_num(hr)));
        }
        if let Some(sleep) = log.sleep_hours {
            parts.push(format!("ngủ {} h", fmt_num(sleep)));
        }
        if let Some(steps) = log.steps {
            parts.push(format!("{steps} bước"));
        }
        if let Some(cal) = log.calories {
            parts.push(format!("{} kcal", fmt_num(cal)));
        }
        if let Some(protein) = log.protein_g {
            parts.push(format!("đạm {} g", fmt_num(protein)));
        }
        lines.push(crate::research::export::PdfLine::Body(parts.join(" · ")));
    }
    let pdf = crate::research::export::pdf_bytes_from_lines(&lines)?;
    Ok((
        [
            (
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static("application/pdf"),
            ),
            (
                axum::http::header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"pt-brain-bodylog.pdf\""),
            ),
        ],
        Bytes::from(pdf),
    ))
}

pub async fn upload_photo(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(date): Path<String>,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let _parsed_date = parse_date_key(&date)?;
    let mut photo_bytes: Option<Vec<u8>> = None;
    let mut note = String::new();
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if name == "photo" {
            if let Some(ct) = field.content_type() {
                if !["image/jpeg", "image/png", "image/webp"].contains(&ct) {
                    return Err(AppError::coded(
                        StatusCode::BAD_REQUEST,
                        "INVALID_FILE",
                        "Chỉ nhận ảnh JPEG, PNG hoặc WebP",
                    ));
                }
            }
            let bytes = field.bytes().await.map_err(|e| {
                AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}"))
            })?;
            if bytes.len() > 8 * 1024 * 1024 {
                return Err(AppError::coded(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "UPLOAD_ERROR",
                    "File vượt quá dung lượng cho phép",
                ));
            }
            photo_bytes = Some(bytes.to_vec());
        } else if name == "note" {
            let text = field.text().await.unwrap_or_default();
            note = text.chars().take(300).collect();
        } else {
            let _ = field.bytes().await;
        }
    }
    let bytes = photo_bytes
        .filter(|b| !b.is_empty())
        .ok_or_else(|| AppError::bad_request("Chưa chọn ảnh"))?;
    if files::detect_image_ext(&bytes).is_none() {
        return Err(AppError::bad_request(
            "File không phải ảnh JPEG/PNG/WebP hợp lệ",
        ));
    }
    let database = crate::auth::service::db(&state)?;
    let existing = logs_coll(&database)
        .find_one(doc! { "userId": auth.user_id, "dateKey": date.clone() })
        .await?
        .ok_or_else(|| {
            AppError::not_found("Hãy lưu cân nặng của ngày này trước khi thêm ảnh tiến độ")
        })?;
    let filename = files::save_image(
        &state,
        &bytes,
        "photos",
        &format!("{}-{}", auth.user_id.to_hex(), date),
    )
    .await?;
    let mut log = existing;
    log.photos.push(PhotoDoc {
        filename,
        note,
        uploaded_at: Some(now_dt()),
    });
    log.updated_at = Some(now_dt());
    logs_coll(&database)
        .replace_one(doc! { "_id": log.id, "userId": auth.user_id }, &log)
        .await?;
    let photo = log.photos.last().cloned();
    Ok((
        StatusCode::CREATED,
        Json(
            json!({ "data": { "log": doc::to_dto(&log), "photo": photo.map(|p| json!({
            "filename": p.filename,
            "note": p.note,
            "uploadedAt": p.uploaded_at.as_ref().map(crate::auth::store::fmt_dt),
        })) } }),
        ),
    ))
}

fn valid_photo_filename(filename: &str) -> bool {
    let Some((name, ext)) = filename.rsplit_once('.') else {
        return false;
    };
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && ["jpg", "jpeg", "png", "webp"].contains(&ext.to_lowercase().as_str())
}

pub async fn serve_photo(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(filename): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    if !valid_photo_filename(&filename) {
        return Err(AppError::bad_request("Tên file ảnh không hợp lệ"));
    }
    let database = crate::auth::service::db(&state)?;
    let exists = logs_coll(&database)
        .find_one(doc! { "userId": auth.user_id, "photos.filename": filename.clone() })
        .await?
        .is_some();
    if !exists {
        return Err(AppError::not_found("Không tìm thấy ảnh"));
    }
    let bytes = files::read_image(&state, "photos", &filename).await?;
    let mime = files::mime_for_filename(&filename);
    Ok((
        [
            (
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_static(mime),
            ),
            (
                axum::http::header::CACHE_CONTROL,
                HeaderValue::from_static("private, max-age=3600"),
            ),
        ],
        Bytes::from(bytes),
    ))
}

pub async fn delete_photo(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((date, filename)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    let database = crate::auth::service::db(&state)?;
    let mut log = logs_coll(&database)
        .find_one(doc! { "userId": auth.user_id, "dateKey": date })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bản ghi ngày này"))?;
    let Some(index) = log.photos.iter().position(|p| p.filename == filename) else {
        return Err(AppError::not_found("Không tìm thấy ảnh"));
    };
    log.photos.remove(index);
    log.updated_at = Some(now_dt());
    logs_coll(&database)
        .replace_one(doc! { "_id": log.id, "userId": auth.user_id }, &log)
        .await?;
    files::remove_image(&state, "photos", &filename).await;
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_metrics))
        .route("/summary", get(summary))
        .route("/export.csv", get(download_csv))
        .route("/export.pdf", get(download_pdf))
        .route("/photos/{filename}", get(serve_photo))
        .route(
            "/{date}/photos",
            post(upload_photo).layer(DefaultBodyLimit::max(9 * 1024 * 1024)),
        )
        .route("/{date}/photos/{filename}", delete(delete_photo))
        .route("/{date}", get(get_metric).put(put_metric))
}

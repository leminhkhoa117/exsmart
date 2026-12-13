//! Danh gia anh co the bang vision AI (port bodyAssessmentController cu).

pub mod doc;

use axum::{
    body::Bytes,
    extract::{DefaultBodyLimit, Multipart, Path, State},
    http::{HeaderValue, StatusCode},
    middleware,
    response::IntoResponse,
    routing::{get, post},
    Json, Router,
};
use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;
use serde_json::{json, Value};

use crate::{
    ai::{client::vision_completion, jsonx, quota},
    app::AppState,
    auth::{
        account::get_user, account::today_key_vn, extract::AuthUser, service::db, store::age_of,
        store::now_dt,
    },
    error::AppError,
    files,
};

use doc::{assessments_coll, find_for_user, parse_id, AssessmentImageDoc, BodyAssessmentDoc};

const VIEWS: [&str; 4] = ["front", "side", "back", "detail"];
const GOALS: [&str; 4] = ["cut", "maintain", "lean_bulk", "bulk"];

fn system_prompt(goal: &str) -> String {
    let evidence = crate::ai::prompts::format_evidence(&[
        "E10".to_string(),
        "E6".to_string(),
        "E7".to_string(),
    ]);
    format!(
        "Bạn là huấn luyện viên thể hình giàu kinh nghiệm, phân tích ảnh cơ thể để đưa ra phản hồi thực tế cho người tập. Bạn KHÔNG phải bác sĩ.\n\nQUY TẮC:\n- Chỉ mô tả điều quan sát được từ ảnh và số liệu được cung cấp. Không nhận diện danh tính, không đoán tuổi/giới ngoài hồ sơ.\n- KHÔNG chẩn đoán bệnh, không nói về rối loạn ăn uống, không đưa lời khuyên y tế.\n- KHÔNG đưa ra % mỡ cơ thể chính xác. Chỉ đưa KHOẢNG (rangeMin-rangeMax) kèm confidence low/medium/high và caveat.\n- Nêu rõ ảnh hưởng của ánh sáng, tư thế, quần áo, góc chụp.\n- Đánh giá phải gắn với mục tiêu hiện tại của người dùng ({goal}).\n- Ưu tiên hành vi cụ thể: volume, tần suất, bài tập, dinh dưỡng, theo dõi tiến độ. Không hứa hẹn kết quả.\n- Không bịa số đo không có trong ảnh/số liệu.\n\nBẰNG CHỨNG THAM KHẢO (chỉ dùng để định hướng, không trích dẫn ngoài danh sách):\n{evidence}\n\nTrả về CHỈ JSON đúng dạng:\n{{\"overall\":\"nhận xét tổng quan 3-5 câu\",\"estimatedBodyFat\":{{\"rangeMin\":0,\"rangeMax\":0,\"confidence\":\"low|medium|high\",\"caveat\":\"...\"}},\"physique\":{{\"summary\":\"...\",\"muscleBalance\":[\"...\"]}},\"posture\":[{{\"observation\":\"...\",\"implication\":\"...\",\"confidence\":\"low|medium|high\"}}],\"goalFit\":{{\"assessment\":\"...\",\"gaps\":[\"...\"]}},\"priorities\":[\"...\"],\"trainingAdjustments\":[\"...\"],\"nutritionAdjustments\":[\"...\"],\"progressTracking\":[\"...\"],\"limitations\":[\"...\"],\"disclaimer\":\"Chỉ là ước lượng từ ảnh, không thay thế đánh giá y tế.\"}}"
    )
}

/// Chuan hoa JSON phan tich cua AI ve dung cac truong client can (thieu thi dien mac dinh).
pub fn normalize_analysis(v: &Value) -> Result<Value, String> {
    let overall = jsonx::get_str(v, "overall").trim();
    if overall.is_empty() {
        return Err("AI không trả về nhận xét tổng quan".to_string());
    }
    let estimated_body_fat = match v.get("estimatedBodyFat") {
        Some(Value::Object(obj)) => {
            let num_or_null = |k: &str| match obj.get(k) {
                Some(Value::Number(n)) => Value::Number(n.clone()),
                _ => Value::Null,
            };
            let confidence_raw = obj.get("confidence").and_then(|x| x.as_str()).unwrap_or("");
            json!({
                "rangeMin": num_or_null("rangeMin"),
                "rangeMax": num_or_null("rangeMax"),
                "confidence": match confidence_raw {
                    "low" | "medium" | "high" => confidence_raw,
                    _ => "low",
                },
                "caveat": obj.get("caveat").and_then(|x| x.as_str()).unwrap_or(""),
            })
        }
        _ => {
            json!({ "rangeMin": Value::Null, "rangeMax": Value::Null, "confidence": "low", "caveat": "" })
        }
    };
    let physique = match v.get("physique") {
        Some(Value::Object(obj)) => json!({
            "summary": obj.get("summary").and_then(|x| x.as_str()).unwrap_or(""),
            "muscleBalance": jsonx::str_array(obj.get("muscleBalance")),
        }),
        _ => json!({ "summary": "", "muscleBalance": [] }),
    };
    let posture: Vec<Value> = v
        .get("posture")
        .and_then(|x| x.as_array())
        .map(|arr| {
            arr.iter()
                .filter(|item| item.is_object())
                .map(|item| {
                    let confidence_raw = jsonx::get_str(item, "confidence");
                    json!({
                        "observation": jsonx::get_str(item, "observation"),
                        "implication": jsonx::get_str(item, "implication"),
                        "confidence": match confidence_raw {
                            "low" | "medium" | "high" => confidence_raw,
                            _ => "low",
                        },
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    let goal_fit = match v.get("goalFit") {
        Some(Value::Object(obj)) => json!({
            "assessment": obj.get("assessment").and_then(|x| x.as_str()).unwrap_or(""),
            "gaps": jsonx::str_array(obj.get("gaps")),
        }),
        _ => json!({ "assessment": "", "gaps": [] }),
    };
    let disclaimer_raw = jsonx::get_str(v, "disclaimer").trim();
    Ok(json!({
        "overall": overall,
        "estimatedBodyFat": estimated_body_fat,
        "physique": physique,
        "posture": posture,
        "goalFit": goal_fit,
        "priorities": jsonx::str_array(v.get("priorities")),
        "trainingAdjustments": jsonx::str_array(v.get("trainingAdjustments")),
        "nutritionAdjustments": jsonx::str_array(v.get("nutritionAdjustments")),
        "progressTracking": jsonx::str_array(v.get("progressTracking")),
        "limitations": jsonx::str_array(v.get("limitations")),
        "disclaimer": if disclaimer_raw.is_empty() {
            "Chỉ là ước lượng từ ảnh, không thay thế đánh giá y tế."
        } else {
            disclaimer_raw
        },
    }))
}

struct UploadedPhoto {
    bytes: Vec<u8>,
    mime: String,
}

pub async fn create_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut photos: Vec<UploadedPhoto> = Vec::new();
    let mut goal_raw: Option<String> = None;
    let mut notes = String::new();
    let mut views_raw: Option<String> = None;
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|e| AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}")))?
    {
        let name = field.name().unwrap_or("").to_string();
        if field.file_name().is_some() {
            let mime = field.content_type().unwrap_or("").to_string();
            let bytes = field.bytes().await.map_err(|e| {
                AppError::coded(StatusCode::BAD_REQUEST, "UPLOAD_ERROR", format!("{e}"))
            })?;
            if name == "photos" {
                photos.push(UploadedPhoto {
                    bytes: bytes.to_vec(),
                    mime,
                });
            }
        } else {
            let text = field.text().await.unwrap_or_default();
            match name.as_str() {
                "goal" => goal_raw = Some(text),
                "notes" => notes = text,
                "views" => views_raw = Some(text),
                _ => {}
            }
        }
    }
    if notes.chars().count() > 2000 {
        return Err(AppError::bad_request("notes tối đa 2000 ký tự"));
    }
    if photos.is_empty() {
        return Err(AppError::bad_request("Cần ít nhất 1 ảnh cơ thể"));
    }
    if photos.len() > 4 {
        return Err(AppError::bad_request("Tối đa 4 ảnh"));
    }
    let user = get_user(&state, auth.user_id).await?;
    let goal = goal_raw
        .clone()
        .filter(|g| GOALS.contains(&g.trim()))
        .map(|g| g.trim().to_string())
        .or_else(|| {
            user.profile
                .goal
                .clone()
                .filter(|g| GOALS.contains(&g.as_str()))
        })
        .unwrap_or_else(|| "maintain".to_string());
    let latest = crate::body::doc::logs_coll(&db(&state)?)
        .find_one(doc! { "userId": auth.user_id })
        .sort(doc! { "dateKey": -1 })
        .await?;
    let metrics = json!({
        "weightKg": latest.as_ref().map(|l| l.weight_kg),
        "heightCm": user.profile.height_cm,
        "bodyFatPct": latest
            .as_ref()
            .and_then(|l| l.computed.body_fat_navy.or(l.body_fat_pct)),
    });
    let views: Vec<String> = views_raw
        .as_ref()
        .and_then(|raw| serde_json::from_str::<Vec<String>>(raw).ok())
        .unwrap_or_default();
    let mut saved_filenames: Vec<String> = Vec::new();
    let mut images_meta: Vec<AssessmentImageDoc> = Vec::new();
    let mut vision_images: Vec<(Vec<u8>, String)> = Vec::new();
    for (index, photo) in photos.iter().enumerate() {
        let ext = files::detect_image_ext(&photo.bytes)
            .ok_or_else(|| AppError::bad_request("File không phải ảnh JPEG/PNG/WebP hợp lệ"))?;
        let mime = if ["image/jpeg", "image/png", "image/webp"].contains(&photo.mime.as_str()) {
            photo.mime.clone()
        } else {
            match ext {
                "png" => "image/png".to_string(),
                "webp" => "image/webp".to_string(),
                _ => "image/jpeg".to_string(),
            }
        };
        let filename = files::save_image(
            &state,
            &photo.bytes,
            "assessments",
            &format!("{}-{}-{}", auth.user_id, now_dt().timestamp_millis(), index),
        )
        .await?;
        saved_filenames.push(filename.clone());
        let view = views
            .get(index)
            .cloned()
            .filter(|v| !v.trim().is_empty())
            .map(|v| v.chars().take(20).collect::<String>())
            .or_else(|| VIEWS.get(index).map(|v| v.to_string()))
            .unwrap_or_else(|| format!("view-{}", index + 1));
        images_meta.push(AssessmentImageDoc { filename, view });
        vision_images.push((photo.bytes.clone(), mime));
    }
    let process = async {
        quota::assert_quota(&state, auth.user_id, "vision").await?;
        let user_text = format!(
            "HỒ SƠ: giới tính {}, tuổi {}, chiều cao {} cm, kinh nghiệm {}.\nMỤC TIÊU: {goal}.\nSỐ LIỆU GẦN NHẤT: {}.\nGHI CHÚ: {}.\nẢNH: {}.",
            user.profile.sex.clone().unwrap_or_else(|| "không rõ".to_string()),
            age_of(&user).map(|a| a.to_string()).unwrap_or_else(|| "không rõ".to_string()),
            user.profile.height_cm.map(|h| h.to_string()).unwrap_or_else(|| "không rõ".to_string()),
            user.profile.experience.clone().unwrap_or_else(|| "không rõ".to_string()),
            metrics,
            if notes.trim().is_empty() { "không có" } else { notes.trim() },
            images_meta.iter().map(|i| i.view.clone()).collect::<Vec<_>>().join(", "),
        );
        let mut last_error = String::new();
        let mut done: Option<(Value, crate::ai::client::ChatResponse)> = None;
        let mut total_usage = crate::ai::client::Usage::default();
        for _attempt in 0..=1 {
            let opts = crate::ai::client::ChatOptions {
                json: true,
                max_tokens: 5000,
                session_id: Some(uuid::Uuid::new_v4().to_string()),
                ..Default::default()
            };
            let text = if _attempt == 0 {
                user_text.clone()
            } else {
                format!("{user_text}\n\nLần trước JSON lỗi: {last_error}. Trả lại CHỈ JSON đúng schema, không thêm chữ.")
            };
            let response =
                vision_completion(&state, &system_prompt(&goal), &text, &vision_images, &opts)
                    .await?;
            total_usage.add(&response.usage);
            match jsonx::parse_json_loose(&response.text).and_then(|v| normalize_analysis(&v)) {
                Ok(analysis) => {
                    done = Some((analysis, response));
                    break;
                }
                Err(error) => last_error = error,
            }
        }
        let Some((analysis, response)) = done else {
            return Err(AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_INVALID_OUTPUT",
                format!("AI trả về đánh giá không hợp lệ: {last_error}"),
            ));
        };
        quota::record_call(&state, auth.user_id, "vision", &total_usage).await?;
        let now = now_dt();
        let new_doc = BodyAssessmentDoc {
            id: ObjectId::new(),
            user_id: auth.user_id,
            date_key: today_key_vn(),
            goal: goal.clone(),
            notes: notes.clone(),
            images: images_meta.clone(),
            metrics: metrics.clone(),
            analysis,
            model: response.model.clone(),
            created_at: Some(now),
            updated_at: Some(now),
        };
        assessments_coll(&db(&state)?).insert_one(&new_doc).await?;
        Ok::<BodyAssessmentDoc, AppError>(new_doc)
    };
    match process.await {
        Ok(new_doc) => Ok((
            StatusCode::CREATED,
            Json(json!({ "data": {
                "assessment": new_doc.to_dto(),
                "evidence": crate::ai::prompts::evidence_refs_value(&[
                    "E10".to_string(),
                    "E6".to_string(),
                    "E7".to_string(),
                ]),
            }})),
        )),
        Err(error) => {
            for filename in &saved_filenames {
                files::remove_image(&state, "assessments", filename).await;
            }
            Err(error)
        }
    }
}

pub async fn list_handler(
    State(state): State<AppState>,
    auth: AuthUser,
) -> Result<impl IntoResponse, AppError> {
    let mut cursor = assessments_coll(&db(&state)?)
        .find(doc! { "userId": auth.user_id })
        .sort(doc! { "createdAt": -1 })
        .limit(30)
        .await?;
    let mut dtos = Vec::new();
    while let Some(item) = cursor.next().await {
        dtos.push(item?.to_dto());
    }
    Ok(Json(json!({ "data": { "assessments": dtos } })))
}

pub async fn evidence_handler(_auth: AuthUser) -> Result<impl IntoResponse, AppError> {
    let bundle = crate::learning::data::bundle().map_err(|_| AppError::internal())?;
    let items: Vec<Value> = bundle
        .evidence
        .iter()
        .filter(|e| ["body_photo", "prescription", "fat_loss"].contains(&e.topic.as_str()))
        .map(|e| {
            json!({
                "id": e.id,
                "topic": e.topic,
                "strength": e.strength,
                "level": e.level,
                "claim": e.claim,
                "practicalRange": e.practical_range,
            "citation": {
                    "title": e.citation.title,
                    "authors": e.citation.authors,
                    "journal": e.citation.journal,
                    "year": e.citation.year,
                    "doi": e.citation.doi,
                    "pmid": e.citation.pmid,
                },
            })
        })
        .collect();
    Ok(Json(json!({ "data": { "evidence": items } })))
}

pub async fn get_one_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_id(&id)?;
    let found = find_for_user(&db(&state)?, auth.user_id, oid).await?;
    Ok(Json(json!({ "data": { "assessment": found.to_dto() } })))
}

fn valid_photo_filename(filename: &str) -> bool {
    let Some((stem, ext)) = filename.rsplit_once('.') else {
        return false;
    };
    !stem.is_empty()
        && stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        && ["jpg", "jpeg", "png", "webp"].contains(&ext.to_lowercase().as_str())
}

pub async fn serve_photo_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((id, filename)): Path<(String, String)>,
) -> Result<impl IntoResponse, AppError> {
    if !valid_photo_filename(&filename) {
        return Err(AppError::bad_request("Tên file ảnh không hợp lệ"));
    }
    let oid = parse_id(&id)?;
    let found = assessments_coll(&db(&state)?)
        .find_one(doc! {
            "_id": oid,
            "userId": auth.user_id,
            "images.filename": filename.clone(),
        })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy ảnh"))?;
    let _ = found;
    let mime = files::mime_for_filename(&filename);
    let bytes = files::read_image(&state, "assessments", &filename).await?;
    Ok((
        [
            (
                axum::http::header::CONTENT_TYPE,
                HeaderValue::from_str(mime)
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

pub async fn remove_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, AppError> {
    let oid = parse_id(&id)?;
    let deleted = assessments_coll(&db(&state)?)
        .find_one_and_delete(doc! { "_id": oid, "userId": auth.user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy đánh giá"))?;
    for image in &deleted.images {
        files::remove_image(&state, "assessments", &image.filename).await;
    }
    Ok(Json(json!({ "data": { "ok": true } })))
}

pub fn router(state: AppState) -> Router<AppState> {
    let ai_layer = middleware::from_fn_with_state(state.clone(), crate::auth::rate::ai_limiter_mw);
    Router::new()
        .route("/body-assessments", get(list_handler))
        .merge(
            Router::new()
                .route("/body-assessments", post(create_handler))
                .layer(DefaultBodyLimit::max(33 * 1024 * 1024))
                .layer(ai_layer),
        )
        .route("/body-assessments/evidence", get(evidence_handler))
        .route(
            "/body-assessments/{id}/photos/{filename}",
            get(serve_photo_handler),
        )
        .route(
            "/body-assessments/{id}",
            get(get_one_handler).delete(remove_handler),
        )
}

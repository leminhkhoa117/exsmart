//! AI bua an: uoc tinh tu ten mon + khoi luong, va phan tich anh bua an (port mealController cu).

use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use bson::oid::ObjectId;
use serde::Deserialize;
use serde_json::{json, Value};

use crate::{
    ai::{
        client::{chat_completion, vision_completion, ChatOptions},
        jsonx, quota,
    },
    app::AppState,
    auth::{
        account::get_user, account::today_key_vn, extract::AuthUser, service::db, store::now_dt,
        validation::JsonBody,
    },
    contract::ErrorDetail,
    error::AppError,
    files,
};

use super::{
    doc::{meals_coll, ImageRefDoc, MealAnalysisDoc, MealDoc, MealItemDoc},
    plan_logic::{sum_foods, FoodAmounts},
};

fn clamp_num(v: f64, min: f64, max: f64) -> f64 {
    if !v.is_finite() {
        0.0
    } else {
        v.clamp(min, max)
    }
}

fn confidence_of(raw: &str) -> String {
    match raw.trim().to_lowercase().as_str() {
        "low" => "low".to_string(),
        "high" => "high".to_string(),
        _ => "medium".to_string(),
    }
}

/// Phan tich JSON AI tra ve thanh MealAnalysisDoc (tong tinh lai bang code).
pub fn parse_analysis(v: &Value) -> Result<MealAnalysisDoc, String> {
    let items_raw = v
        .get("items")
        .and_then(|x| x.as_array())
        .ok_or_else(|| "AI không trả về danh sách món".to_string())?;
    if items_raw.is_empty() {
        return Err("AI không trả về món nào".to_string());
    }
    let mut items: Vec<MealItemDoc> = Vec::new();
    for item in items_raw {
        let name = jsonx::get_str(item, "name").trim().to_string();
        if name.is_empty() {
            return Err("AI trả về món không có tên".to_string());
        }
        items.push(MealItemDoc {
            name,
            portion: jsonx::get_str(item, "portion").trim().to_string(),
            calories: Some(clamp_num(jsonx::get_f64(item, "calories"), 0.0, 5000.0)),
            protein_g: Some(clamp_num(jsonx::get_f64(item, "proteinG"), 0.0, 500.0)),
            carbs_g: Some(clamp_num(jsonx::get_f64(item, "carbsG"), 0.0, 1000.0)),
            fat_g: Some(clamp_num(jsonx::get_f64(item, "fatG"), 0.0, 500.0)),
            confidence: confidence_of(jsonx::get_str(item, "confidence")),
            grams: None,
        });
    }
    let amounts: Vec<FoodAmounts> = items
        .iter()
        .map(|i| FoodAmounts {
            calories: i.calories.unwrap_or(0.0),
            protein_g: i.protein_g.unwrap_or(0.0),
            carbs_g: i.carbs_g.unwrap_or(0.0),
            fat_g: i.fat_g.unwrap_or(0.0),
        })
        .collect();
    let confidence_raw = jsonx::get_str(v, "confidence");
    Ok(MealAnalysisDoc {
        items,
        totals: sum_foods(&amounts),
        confidence: if confidence_raw.trim().is_empty() {
            "medium".to_string()
        } else {
            confidence_of(confidence_raw)
        },
        assumptions: jsonx::str_array(v.get("assumptions")),
        caveats: jsonx::str_array(v.get("caveats")),
        disclaimer: jsonx::get_str(v, "disclaimer").to_string(),
    })
}

fn round1(v: f64) -> f64 {
    crate::calc::engine::round(v, 1)
}

/* Estimate tu ten mon + khoi luong */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateItemInput {
    pub name: String,
    pub grams: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateInput {
    #[serde(rename = "mealType", default)]
    pub meal_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    pub items: Vec<EstimateItemInput>,
}

fn validate_estimate(
    input: EstimateInput,
) -> Result<(String, String, Vec<EstimateItemInput>), AppError> {
    let mut details: Vec<ErrorDetail> = Vec::new();
    let meal_type = input
        .meal_type
        .clone()
        .unwrap_or_else(|| "lunch".to_string());
    if !["breakfast", "lunch", "dinner", "snack"].contains(&meal_type.as_str()) {
        details.push(ErrorDetail {
            path: "mealType".to_string(),
            message: "mealType không hợp lệ".to_string(),
        });
    }
    let description = input.description.clone().unwrap_or_default();
    if description.chars().count() > 1000 {
        details.push(ErrorDetail {
            path: "description".to_string(),
            message: "description tối đa 1000 ký tự".to_string(),
        });
    }
    if input.notes.clone().unwrap_or_default().chars().count() > 2000 {
        details.push(ErrorDetail {
            path: "notes".to_string(),
            message: "notes tối đa 2000 ký tự".to_string(),
        });
    }
    if input.items.is_empty() {
        details.push(ErrorDetail {
            path: "items".to_string(),
            message: "Cần ít nhất 1 món".to_string(),
        });
    }
    if input.items.len() > 20 {
        details.push(ErrorDetail {
            path: "items".to_string(),
            message: "Tối đa 20 món mỗi lần ước tính".to_string(),
        });
    }
    for (i, item) in input.items.iter().enumerate() {
        if item.name.trim().is_empty() {
            details.push(ErrorDetail {
                path: format!("items[{i}].name"),
                message: "Tên món không được để trống".to_string(),
            });
        } else if item.name.trim().chars().count() > 160 {
            details.push(ErrorDetail {
                path: format!("items[{i}].name"),
                message: "Tên món tối đa 160 ký tự".to_string(),
            });
        }
        if !item.grams.is_finite() || item.grams < 1.0 || item.grams > 5000.0 {
            details.push(ErrorDetail {
                path: format!("items[{i}].grams"),
                message: "Khối lượng phải từ 1 đến 5000 g".to_string(),
            });
        }
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    Ok((meal_type, description, input.items))
}

const ESTIMATE_SYSTEM: &str = "Bạn là chuyên gia dinh dưỡng thể thao, ước tính calo và macro cho bữa ăn của người Việt.\n\nQUY TẮC:\n- Người dùng đã nhập tên món và khối lượng (gram). Tính calo, protein, carb, fat CHO ĐÚNG khối lượng đó.\n- Dùng giá trị tham chiếu thực tế (USDA / Bảng thành phần dinh dưỡng Việt Nam).\n- Nguyên liệu thô/khô (gạo sống, thịt sống, yến mạch khô): dùng giá trị ở trạng thái đó. Món đã nấu (cơm, phở, thịt nướng): dùng giá trị đã nấu. Nếu tên món mơ hồ, chọn cách hiểu phổ biến nhất và ghi vào assumptions.\n- Món hỗn hợp (bún bò, cơm tấm, bánh mì): ước tính theo công thức điển hình, nêu giả định chính (dầu, đường, phần thịt).\n- calories phải xấp xỉ 4*proteinG + 4*carbsG + 9*fatG.\n- Giữ đúng số món và đúng thứ tự người dùng nhập; không thêm/bớt món.\n- Làm tròn calo tới 1 kcal, macro tới 0,1 g.\n- Đây là ước lượng: dùng confidence low/medium/high và nêu caveats ngắn. Không đưa lời khuyên y tế.\n\nTrả về CHỈ JSON:\n{\"items\":[{\"name\":\"...\",\"calories\":0,\"proteinG\":0,\"carbsG\":0,\"fatG\":0,\"confidence\":\"low|medium|high\"}],\"confidence\":\"low|medium|high\",\"assumptions\":[\"...\"],\"caveats\":[\"...\"],\"disclaimer\":\"...\"}";

pub async fn estimate_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    payload: JsonBody<EstimateInput>,
) -> Result<impl IntoResponse, AppError> {
    let (meal_type, description, items) = validate_estimate(payload.0?)?;
    let user = get_user(&state, auth.user_id).await?;
    quota::assert_quota(&state, auth.user_id, "vision").await?;
    let goal = user
        .profile
        .goal
        .clone()
        .unwrap_or_else(|| "maintain".to_string());
    let list = items
        .iter()
        .enumerate()
        .map(|(i, item)| {
            format!(
                "{}. {} — {} g",
                i + 1,
                item.name.trim(),
                fmt_grams(item.grams)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let context = format!(
        "ESTIMATE_MEAL\nBữa: {meal_type}. Mục tiêu: {goal}. Mô tả thêm: {}.\nCác món người dùng đã nhập (giữ đúng thứ tự):\n{list}",
        if description.trim().is_empty() { "không có" } else { description.trim() }
    );
    let mut last_error = String::new();
    let mut total_usage = crate::ai::client::Usage::default();
    for attempt in 0..=1 {
        let user_content = if attempt == 0 {
            context.clone()
        } else {
            format!(
                "{context}\n\nLần trước lỗi: {last_error}. Trả lời đúng JSON, đúng {} món.",
                items.len()
            )
        };
        let opts = ChatOptions {
            json: true,
            max_tokens: 2500,
            temperature: 0.1,
            reasoning_effort: Some("low".to_string()),
            ..Default::default()
        };
        let messages = json!([
            { "role": "system", "content": ESTIMATE_SYSTEM },
            { "role": "user", "content": user_content },
        ]);
        let response = chat_completion(&state, messages, &opts).await?;
        total_usage.add(&response.usage);
        let parsed = jsonx::parse_json_loose(&response.text).and_then(|v| {
            let analysis = parse_analysis(&v)?;
            if analysis.items.len() != items.len() {
                return Err(format!(
                    "Cần đúng {} món, AI trả {} món",
                    items.len(),
                    analysis.items.len()
                ));
            }
            Ok(analysis)
        });
        match parsed {
            Ok(analysis) => {
                let items_value: Vec<Value> = analysis
                    .items
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let grams = items[i].grams;
                        let scale = 100.0 / grams;
                        json!({
                            "name": items[i].name.trim(),
                            "portion": format!("{} g", fmt_grams(grams)),
                            "calories": item.calories.unwrap_or(0.0),
                            "proteinG": item.protein_g.unwrap_or(0.0),
                            "carbsG": item.carbs_g.unwrap_or(0.0),
                            "fatG": item.fat_g.unwrap_or(0.0),
                            "confidence": item.confidence,
                            "grams": grams,
                            "per100g": {
                                "calories": crate::calc::engine::round(item.calories.unwrap_or(0.0) * scale, 0),
                                "proteinG": round1(item.protein_g.unwrap_or(0.0) * scale),
                                "carbsG": round1(item.carbs_g.unwrap_or(0.0) * scale),
                                "fatG": round1(item.fat_g.unwrap_or(0.0) * scale),
                            },
                        })
                    })
                    .collect();
                let analysis_value = json!({
                    "items": items_value,
                    "totals": analysis.totals,
                    "confidence": analysis.confidence,
                    "assumptions": analysis.assumptions,
                    "caveats": analysis.caveats,
                    "disclaimer": analysis.disclaimer,
                });
                quota::record_call(&state, auth.user_id, "vision", &total_usage).await?;
                return Ok(Json(json!({ "data": {
                    "analysis": analysis_value,
                    "model": response.model,
                }})));
            }
            Err(error) => {
                last_error = error;
            }
        }
    }
    Err(AppError::coded(
        StatusCode::BAD_GATEWAY,
        "AI_INVALID_OUTPUT",
        format!("AI trả về dữ liệu bữa ăn không hợp lệ: {last_error}"),
    ))
}

fn fmt_grams(grams: f64) -> String {
    if grams.fract() == 0.0 {
        format!("{}", grams as i64)
    } else {
        format!("{grams}")
    }
}

/* Phan tich anh bua an */

fn meal_vision_system() -> String {
    let evidence = crate::ai::prompts::format_evidence(&["E9".to_string()]);
    format!(
        "Bạn là chuyên gia dinh dưỡng phân tích ảnh bữa ăn cho người Việt.\n- Nhận diện từng món nhìn thấy; nêu khẩu phần ước tính bằng đơn vị quen thuộc (bát, thìa, gram, miếng).\n- Ước tính calo, protein, carb, fat cho từng món và tổng. Luôn nêu giả định (dầu, sốt, đường, phần cơm...).\n- Đây là ƯỚC LƯỢNG từ ảnh, sai số có thể lớn. Không khẳng định chính xác tuyệt đối.\n- Nếu ảnh mờ/không rõ món, nói rõ và confidence low.\n- Không đưa lời khuyên y tế cá nhân.\n- BẰNG CHỨNG THAM KHẢO: {evidence}\n\nTrả về CHỈ JSON:\n{{\"items\":[{{\"name\":\"...\",\"portion\":\"...\",\"calories\":0,\"proteinG\":0,\"carbsG\":0,\"fatG\":0,\"confidence\":\"low|medium|high\"}}],\"confidence\":\"low|medium|high\",\"assumptions\":[\"...\"],\"caveats\":[\"...\"],\"disclaimer\":\"...\"}}"
    )
}

struct PhotoForm {
    date_key: Option<String>,
    meal_type: String,
    description: String,
    notes: String,
}

pub async fn create_photo_meal_handler(
    State(state): State<AppState>,
    auth: AuthUser,
    mut multipart: Multipart,
) -> Result<impl IntoResponse, AppError> {
    let mut photo_bytes: Option<Vec<u8>> = None;
    let mut photo_mime = String::new();
    let mut date_key: Option<String> = None;
    let mut meal_type_raw: Option<String> = None;
    let mut description = String::new();
    let mut notes = String::new();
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
            if name == "photo" {
                photo_mime = mime;
                photo_bytes = Some(bytes.to_vec());
            }
        } else {
            let text = field.text().await.unwrap_or_default();
            match name.as_str() {
                "dateKey" => date_key = Some(text),
                "mealType" => meal_type_raw = Some(text),
                "description" => description = text,
                "notes" => notes = text,
                _ => {}
            }
        }
    }
    let mut details: Vec<ErrorDetail> = Vec::new();
    if let Some(dk) = &date_key {
        if !dk.is_empty() {
            if let Err(e) = crate::body::service::parse_date_key(dk) {
                details.push(ErrorDetail {
                    path: "dateKey".to_string(),
                    message: e.message(),
                });
            }
        }
    }
    let meal_type = meal_type_raw
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "lunch".to_string());
    if !["breakfast", "lunch", "dinner", "snack"].contains(&meal_type.as_str()) {
        details.push(ErrorDetail {
            path: "mealType".to_string(),
            message: "mealType không hợp lệ".to_string(),
        });
    }
    if description.chars().count() > 1000 {
        details.push(ErrorDetail {
            path: "description".to_string(),
            message: "description tối đa 1000 ký tự".to_string(),
        });
    }
    if notes.chars().count() > 2000 {
        details.push(ErrorDetail {
            path: "notes".to_string(),
            message: "notes tối đa 2000 ký tự".to_string(),
        });
    }
    if !details.is_empty() {
        return Err(AppError::validation(details));
    }
    let form = PhotoForm {
        date_key: date_key.filter(|s| !s.trim().is_empty()),
        meal_type,
        description,
        notes,
    };
    let Some(bytes) = photo_bytes else {
        return Err(AppError::bad_request("Cần ảnh bữa ăn"));
    };
    let ext = files::detect_image_ext(&bytes)
        .ok_or_else(|| AppError::bad_request("File không phải ảnh JPEG/PNG/WebP hợp lệ"))?;
    let mime = if ["image/jpeg", "image/png", "image/webp"].contains(&photo_mime.as_str()) {
        photo_mime.clone()
    } else {
        match ext {
            "png" => "image/png".to_string(),
            "webp" => "image/webp".to_string(),
            _ => "image/jpeg".to_string(),
        }
    };
    let user = get_user(&state, auth.user_id).await?;
    let filename = files::save_image(
        &state,
        &bytes,
        "meals",
        &format!("{}-{}", auth.user_id, now_dt().timestamp_millis()),
    )
    .await?;
    let process = async {
        quota::assert_quota(&state, auth.user_id, "vision").await?;
        let goal = user
            .profile
            .goal
            .clone()
            .unwrap_or_else(|| "maintain".to_string());
        let base_text = format!(
            "Bữa: {}. Mô tả của người dùng: {}. Mục tiêu: {goal}. Hãy phân tích ảnh và trả JSON.",
            form.meal_type,
            if form.description.trim().is_empty() {
                "không có"
            } else {
                form.description.trim()
            }
        );
        let mut last_error = String::new();
        let mut total_usage = crate::ai::client::Usage::default();
        let mut result: Option<(MealAnalysisDoc, crate::ai::client::ChatResponse)> = None;
        for attempt in 0..=1 {
            let text = if attempt == 0 {
                base_text.clone()
            } else {
                format!("{base_text}\nLần trước lỗi JSON: {last_error}. Trả lại đúng JSON.")
            };
            let opts = ChatOptions {
                json: true,
                max_tokens: 3000,
                session_id: Some(uuid::Uuid::new_v4().to_string()),
                ..Default::default()
            };
            let response = vision_completion(
                &state,
                &meal_vision_system(),
                &text,
                &[(bytes.clone(), mime.clone())],
                &opts,
            )
            .await?;
            total_usage.add(&response.usage);
            match jsonx::parse_json_loose(&response.text).and_then(|v| parse_analysis(&v)) {
                Ok(analysis) => {
                    result = Some((analysis, response));
                    break;
                }
                Err(error) => last_error = error,
            }
        }
        let Some((analysis, response)) = result else {
            return Err(AppError::coded(
                StatusCode::BAD_GATEWAY,
                "AI_INVALID_OUTPUT",
                format!("AI trả về dữ liệu bữa ăn không hợp lệ: {last_error}"),
            ));
        };
        quota::record_call(&state, auth.user_id, "vision", &total_usage).await?;
        let now = now_dt();
        let doc = MealDoc {
            id: ObjectId::new(),
            user_id: auth.user_id,
            date_key: form.date_key.clone().unwrap_or_else(today_key_vn),
            meal_type: form.meal_type.clone(),
            description: form.description.clone(),
            notes: form.notes.clone(),
            source: "ai".to_string(),
            image: Some(ImageRefDoc {
                filename: filename.clone(),
            }),
            analysis,
            model: response.model.clone(),
            created_at: Some(now),
            updated_at: Some(now),
        };
        meals_coll(&db(&state)?).insert_one(&doc).await?;
        Ok::<MealDoc, AppError>(doc)
    };
    match process.await {
        Ok(doc) => Ok((
            StatusCode::CREATED,
            Json(json!({ "data": { "meal": doc.to_dto() } })),
        )),
        Err(error) => {
            files::remove_image(&state, "meals", &filename).await;
            Err(error)
        }
    }
}

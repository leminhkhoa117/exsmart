use bson::{doc, oid::ObjectId};
use futures_util::StreamExt;

use crate::{
    app::AppState,
    auth::{account::today_key_vn, service::db, store::now_dt},
    error::AppError,
    files,
};

use super::{
    doc::{meals_coll, MealAnalysisDoc, MealDoc, MealItemDoc},
    plan_logic::{sum_foods, FoodAmounts, Totals},
    validation::{ValidatedManualMeal, ValidatedMealItem, ValidatedMealUpdate},
};

pub const EVIDENCE_IDS: [&str; 2] = ["E3", "E7"];

fn amounts_of(calories: f64, protein_g: f64, carbs_g: f64, fat_g: f64) -> FoodAmounts {
    FoodAmounts {
        calories,
        protein_g,
        carbs_g,
        fat_g,
    }
}

/* Meals (manual) */

pub fn manual_analysis(items: &[ValidatedMealItem]) -> MealAnalysisDoc {
    MealAnalysisDoc {
        items: items
            .iter()
            .map(|item| MealItemDoc {
                name: item.name.clone(),
                portion: item.portion.clone(),
                calories: Some(item.calories),
                protein_g: Some(item.protein_g),
                carbs_g: Some(item.carbs_g),
                fat_g: Some(item.fat_g),
                confidence: "high".to_string(),
                grams: None,
            })
            .collect(),
        totals: sum_foods(
            &items
                .iter()
                .map(|i| amounts_of(i.calories, i.protein_g, i.carbs_g, i.fat_g))
                .collect::<Vec<_>>(),
        ),
        confidence: "high".to_string(),
        assumptions: vec!["Số liệu do bạn tự nhập, không phải AI ước tính từ ảnh.".to_string()],
        caveats: Vec::new(),
        disclaimer: String::new(),
    }
}

pub async fn create_manual_meal(
    state: &AppState,
    user_id: ObjectId,
    data: ValidatedManualMeal,
) -> Result<MealDoc, AppError> {
    let mut analysis = manual_analysis(&data.items);
    if data.source == "ai" {
        analysis.confidence = data
            .confidence
            .clone()
            .unwrap_or_else(|| "medium".to_string());
        analysis.assumptions = if data.assumptions.is_empty() {
            vec!["Số liệu do AI ước tính từ tên món và khối lượng bạn nhập.".to_string()]
        } else {
            data.assumptions.clone()
        };
        analysis.caveats =
            vec!["Ước tính từ khẩu phần, có thể lệch do cách chế biến và nguyên liệu.".to_string()];
        analysis.disclaimer =
            "Đây là ước lượng dinh dưỡng, không phải phép đo chính xác.".to_string();
    }
    if data.source == "barcode" {
        analysis.confidence = data
            .confidence
            .clone()
            .unwrap_or_else(|| "high".to_string());
        analysis.assumptions = if data.assumptions.is_empty() {
            vec!["Số liệu tra theo mã vạch trên bao bì (Open Food Facts), quy đổi theo khối lượng đã ăn.".to_string()]
        } else {
            data.assumptions.clone()
        };
        analysis.caveats = vec![
            "Số liệu do nhà sản xuất/cộng đồng cung cấp cho từng đợt sản phẩm; đối chiếu nhãn bao bì nếu thấy chênh lệch.".to_string(),
        ];
    }
    let now = now_dt();
    let doc = MealDoc {
        id: ObjectId::new(),
        user_id,
        date_key: data.date_key.clone().unwrap_or_else(today_key_vn),
        meal_type: data.meal_type.clone(),
        description: data.description.clone(),
        notes: data.notes.clone(),
        source: data.source.clone(),
        image: None,
        analysis,
        model: String::new(),
        created_at: Some(now),
        updated_at: Some(now),
    };
    meals_coll(&db(state)?).insert_one(&doc).await?;
    Ok(doc)
}

pub async fn list_meals(
    state: &AppState,
    user_id: ObjectId,
    date: Option<String>,
    from: Option<String>,
    to: Option<String>,
) -> Result<Vec<MealDoc>, AppError> {
    let mut filter = doc! { "userId": user_id };
    if let Some(d) = date {
        filter.insert("dateKey", d);
    } else if from.is_some() || to.is_some() {
        let mut range = bson::Document::new();
        if let Some(f) = from {
            range.insert("$gte", f);
        }
        if let Some(t) = to {
            range.insert("$lte", t);
        }
        filter.insert("dateKey", range);
    }
    let mut cursor = meals_coll(&db(state)?)
        .find(filter)
        .sort(doc! { "dateKey": -1, "createdAt": -1 })
        .limit(100)
        .await?;
    let mut out = Vec::new();
    while let Some(item) = cursor.next().await {
        out.push(item?);
    }
    Ok(out)
}

pub async fn meal_summary(
    state: &AppState,
    user_id: ObjectId,
    date_key: &str,
) -> Result<(i64, Totals), AppError> {
    let mut cursor = meals_coll(&db(state)?)
        .find(doc! { "userId": user_id, "dateKey": date_key })
        .await?;
    let mut count = 0i64;
    let mut totals = Totals::default();
    while let Some(item) = cursor.next().await {
        let meal = item?;
        count += 1;
        totals.calories += meal.analysis.totals.calories;
        totals.protein_g += meal.analysis.totals.protein_g;
        totals.carbs_g += meal.analysis.totals.carbs_g;
        totals.fat_g += meal.analysis.totals.fat_g;
    }
    Ok((count, totals))
}

pub async fn get_meal(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<MealDoc, AppError> {
    let oid = crate::training::service::parse_program_id(id_str)?;
    meals_coll(&db(state)?)
        .find_one(doc! { "_id": oid, "userId": user_id })
        .await?
        .ok_or_else(|| AppError::not_found("Không tìm thấy bữa ăn"))
}

pub async fn update_meal(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
    data: ValidatedMealUpdate,
) -> Result<MealDoc, AppError> {
    let mut doc = get_meal(state, user_id, id_str).await?;
    if let Some(mt) = &data.meal_type {
        doc.meal_type = mt.clone();
    }
    if let Some(d) = &data.description {
        doc.description = d.clone();
    }
    if let Some(n) = &data.notes {
        doc.notes = n.clone();
    }
    if let Some(items) = &data.items {
        doc.source = "manual".to_string();
        doc.analysis = manual_analysis(items);
    }
    doc.updated_at = Some(now_dt());
    meals_coll(&db(state)?)
        .replace_one(doc! { "_id": doc.id, "userId": user_id }, &doc)
        .await?;
    Ok(doc)
}

pub async fn delete_meal(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(), AppError> {
    let doc = get_meal(state, user_id, id_str).await?;
    meals_coll(&db(state)?)
        .delete_one(doc! { "_id": doc.id, "userId": user_id })
        .await?;
    if let Some(image) = &doc.image {
        files::remove_image(state, "meals", &image.filename).await;
    }
    Ok(())
}

pub async fn serve_meal_photo(
    state: &AppState,
    user_id: ObjectId,
    id_str: &str,
) -> Result<(Vec<u8>, String), AppError> {
    let doc = get_meal(state, user_id, id_str).await?;
    let filename = doc
        .image
        .as_ref()
        .map(|i| i.filename.clone())
        .filter(|f| !f.is_empty())
        .ok_or_else(|| AppError::not_found("Không tìm thấy ảnh"))?;
    let mime = files::mime_for_filename(&filename).to_string();
    let bytes = files::read_image(state, "meals", &filename).await?;
    Ok((bytes, mime))
}

pub use super::plans::{
    activate_meal_plan, adherence_for_plan, create_meal_plan, delete_meal_plan, find_week,
    get_meal_plan, list_meal_plans, list_plan_reviews, plan_to_dto, targets_for_user,
    update_meal_plan,
};

pub use super::foods::{
    create_favorite, delete_favorite, get_barcode_product, list_favorites, use_favorite,
};

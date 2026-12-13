use std::collections::HashMap;

use serde::Deserialize;

use crate::{contract::ErrorDetail, error::AppError};

pub(crate) fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

pub(crate) fn validation(details: Vec<ErrorDetail>) -> AppError {
    AppError::validation(details)
}

pub(crate) fn check_str(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    value: &str,
    min: usize,
    max: usize,
) {
    let n = value.trim().chars().count();
    if n < min {
        details.push(detail(path, format!("{path} tối thiểu {min} ký tự")));
    } else if n > max {
        details.push(detail(path, format!("{path} tối đa {max} ký tự")));
    }
}

pub(crate) fn check_num(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    v: f64,
    min: f64,
    max: f64,
) -> Option<f64> {
    if !v.is_finite() || v < min || v > max {
        details.push(detail(path, format!("{path} phải từ {min} đến {max}")));
        None
    } else {
        Some(v)
    }
}

pub(crate) fn check_int(
    details: &mut Vec<ErrorDetail>,
    path: &str,
    v: f64,
    min: f64,
    max: f64,
) -> Option<i64> {
    if !v.is_finite() || v.fract() != 0.0 || v < min || v > max {
        details.push(detail(
            path,
            format!("{path} phải là số nguyên từ {min} đến {max}"),
        ));
        None
    } else {
        Some(v as i64)
    }
}

pub(crate) fn check_date(details: &mut Vec<ErrorDetail>, path: &str, value: &str) {
    match crate::body::service::parse_date_key(value) {
        Ok(_) => {}
        Err(e) => details.push(detail(path, e.message())),
    }
}

/* Meals */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealItemInput {
    pub name: String,
    #[serde(default)]
    pub portion: Option<String>,
    #[serde(default)]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default)]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default)]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default)]
    pub fat_g: Option<f64>,
}

#[derive(Debug, Clone)]
pub struct ValidatedMealItem {
    pub name: String,
    pub portion: String,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

fn validate_meal_item(
    input: &MealItemInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<ValidatedMealItem> {
    if input.name.trim().is_empty() {
        details.push(detail(
            &format!("{path}.name"),
            "Tên món không được để trống",
        ));
    } else {
        check_str(details, &format!("{path}.name"), &input.name, 1, 160);
    }
    let portion = input.portion.clone().unwrap_or_default();
    if portion.trim().chars().count() > 120 {
        details.push(detail(
            &format!("{path}.portion"),
            "portion tối đa 120 ký tự",
        ));
    }
    let num = |field: &str, v: Option<f64>, max: f64, details: &mut Vec<ErrorDetail>| -> f64 {
        match v {
            Some(x) => check_num(details, &format!("{path}.{field}"), x, 0.0, max).unwrap_or(0.0),
            None => 0.0,
        }
    };
    Some(ValidatedMealItem {
        name: input.name.trim().to_string(),
        portion: portion.trim().to_string(),
        calories: num("calories", input.calories, 5000.0, details),
        protein_g: num("proteinG", input.protein_g, 500.0, details),
        carbs_g: num("carbsG", input.carbs_g, 1000.0, details),
        fat_g: num("fatG", input.fat_g, 500.0, details),
    })
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualMealInput {
    #[serde(rename = "dateKey", default)]
    pub date_key: Option<String>,
    #[serde(rename = "mealType", default)]
    pub meal_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub confidence: Option<String>,
    #[serde(default)]
    pub assumptions: Option<Vec<String>>,
    pub items: Vec<MealItemInput>,
}

#[derive(Debug, Clone)]
pub struct ValidatedManualMeal {
    pub date_key: Option<String>,
    pub meal_type: String,
    pub description: String,
    pub notes: String,
    pub source: String,
    pub confidence: Option<String>,
    pub assumptions: Vec<String>,
    pub items: Vec<ValidatedMealItem>,
}

pub(crate) const MEAL_TYPES: &[&str] = &["breakfast", "lunch", "dinner", "snack"];

fn validate_items(
    items: &[MealItemInput],
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Vec<ValidatedMealItem> {
    if items.is_empty() {
        details.push(detail(path, "Cần ít nhất 1 món"));
    }
    if items.len() > 30 {
        details.push(detail(path, "Tối đa 30 món"));
    }
    items
        .iter()
        .enumerate()
        .filter_map(|(i, item)| validate_meal_item(item, &format!("{path}[{i}]"), details))
        .collect()
}

pub fn validate_manual_meal(input: ManualMealInput) -> Result<ValidatedManualMeal, AppError> {
    let mut details = Vec::new();
    if let Some(dk) = &input.date_key {
        check_date(&mut details, "dateKey", dk);
    }
    let meal_type = input
        .meal_type
        .clone()
        .unwrap_or_else(|| "lunch".to_string());
    if !MEAL_TYPES.contains(&meal_type.as_str()) {
        details.push(detail("mealType", "mealType không hợp lệ"));
    }
    let description = input.description.clone().unwrap_or_default();
    if description.chars().count() > 1000 {
        details.push(detail("description", "description tối đa 1000 ký tự"));
    }
    let notes = input.notes.clone().unwrap_or_default();
    if notes.chars().count() > 2000 {
        details.push(detail("notes", "notes tối đa 2000 ký tự"));
    }
    let source = input.source.clone().unwrap_or_else(|| "manual".to_string());
    if !["ai", "manual", "barcode"].contains(&source.as_str()) {
        details.push(detail("source", "source không hợp lệ"));
    }
    if let Some(c) = &input.confidence {
        if !["low", "medium", "high"].contains(&c.as_str()) {
            details.push(detail("confidence", "confidence không hợp lệ"));
        }
    }
    let assumptions_in = input.assumptions.clone().unwrap_or_default();
    if assumptions_in.len() > 10 {
        details.push(detail("assumptions", "Tối đa 10 giả định"));
    }
    let mut assumptions = Vec::new();
    for (i, a) in assumptions_in.iter().enumerate() {
        if a.trim().chars().count() > 300 {
            details.push(detail(
                &format!("assumptions[{i}]"),
                "Giả định tối đa 300 ký tự",
            ));
        }
        assumptions.push(a.trim().to_string());
    }
    let items = validate_items(&input.items, "items", &mut details);
    if details.is_empty() {
        Ok(ValidatedManualMeal {
            date_key: input.date_key,
            meal_type,
            description,
            notes,
            source,
            confidence: input.confidence,
            assumptions,
            items,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManualMealUpdateInput {
    #[serde(rename = "mealType", default)]
    pub meal_type: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub notes: Option<String>,
    #[serde(default)]
    pub items: Option<Vec<MealItemInput>>,
}

#[derive(Debug, Default)]
pub struct ValidatedMealUpdate {
    pub meal_type: Option<String>,
    pub description: Option<String>,
    pub notes: Option<String>,
    pub items: Option<Vec<ValidatedMealItem>>,
}

pub fn validate_manual_meal_update(
    input: ManualMealUpdateInput,
) -> Result<ValidatedMealUpdate, AppError> {
    let mut details = Vec::new();
    if let Some(mt) = &input.meal_type {
        if !MEAL_TYPES.contains(&mt.as_str()) {
            details.push(detail("mealType", "mealType không hợp lệ"));
        }
    }
    if let Some(d) = &input.description {
        if d.chars().count() > 1000 {
            details.push(detail("description", "description tối đa 1000 ký tự"));
        }
    }
    if let Some(n) = &input.notes {
        if n.chars().count() > 2000 {
            details.push(detail("notes", "notes tối đa 2000 ký tự"));
        }
    }
    let items = input
        .items
        .as_ref()
        .map(|list| validate_items(list, "items", &mut details));
    if details.is_empty() {
        Ok(ValidatedMealUpdate {
            meal_type: input.meal_type,
            description: input.description,
            notes: input.notes,
            items,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Default)]
pub struct MealListQuery {
    pub date: Option<String>,
    pub from: Option<String>,
    pub to: Option<String>,
}

pub fn parse_meal_list_query(query: &HashMap<String, String>) -> Result<MealListQuery, AppError> {
    let mut details = Vec::new();
    let mut out = MealListQuery::default();
    if let Some(v) = query.get("date") {
        check_date(&mut details, "date", v);
        out.date = Some(v.clone());
    }
    if let Some(v) = query.get("from") {
        check_date(&mut details, "from", v);
        out.from = Some(v.clone());
    }
    if let Some(v) = query.get("to") {
        check_date(&mut details, "to", v);
        out.to = Some(v.clone());
    }
    if let (Some(f), Some(t)) = (&out.from, &out.to) {
        if f > t {
            details.push(detail("", "from phải nhỏ hơn hoặc bằng to"));
        }
    }
    if details.is_empty() {
        Ok(out)
    } else {
        Err(validation(details))
    }
}

pub use super::validation_plans::{
    validate_favorite_create, validate_meal_plan_create, validate_meal_plan_suggest,
    FavoriteCreateInput, MealPlanCreateInput, MealPlanSuggestInput, VPlanDay, ValidatedFavorite,
    ValidatedMealPlanCreate,
};

//! Quy tac thuan cho ke hoach an uong (port tu shared/nutrition/mealPlan.js).

use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use crate::calc::engine::{calorie_target, macro_split};

pub const MEAL_PLAN_MIN_DAYS: i64 = 7;
pub const MEAL_PLAN_MAX_DAYS: i64 = 90;
pub const MEAL_PLAN_CYCLE_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[serde(rename_all = "camelCase")]
pub struct Totals {
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

pub fn round1(v: f64) -> f64 {
    crate::calc::engine::round(v, 1)
}

pub fn parse_date_key_safe(key: &str) -> Option<NaiveDate> {
    if key.len() != 10 {
        return None;
    }
    NaiveDate::parse_from_str(key, "%Y-%m-%d").ok()
}

pub fn add_days_to_key(key: &str, days: i64) -> Result<String, String> {
    let date =
        parse_date_key_safe(key).ok_or_else(|| "Ngày phải có định dạng YYYY-MM-DD".to_string())?;
    Ok((date + chrono::Duration::days(days))
        .format("%Y-%m-%d")
        .to_string())
}

pub fn days_between_keys(later: &str, earlier: &str) -> Result<i64, String> {
    let a = parse_date_key_safe(later)
        .ok_or_else(|| "Ngày phải có định dạng YYYY-MM-DD".to_string())?;
    let b = parse_date_key_safe(earlier)
        .ok_or_else(|| "Ngày phải có định dạng YYYY-MM-DD".to_string())?;
    Ok((a - b).num_days())
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RangeInfo {
    pub start_date: String,
    pub end_date: String,
    pub duration_days: i64,
}

pub fn validate_meal_plan_range(start_date: &str, end_date: &str) -> Result<RangeInfo, String> {
    let start =
        parse_date_key_safe(start_date).ok_or_else(|| "Ngày bắt đầu không hợp lệ".to_string())?;
    let end =
        parse_date_key_safe(end_date).ok_or_else(|| "Ngày kết thúc không hợp lệ".to_string())?;
    if end < start {
        return Err("Ngày kết thúc phải sau hoặc bằng ngày bắt đầu".to_string());
    }
    let duration_days = (end - start).num_days() + 1;
    if duration_days < MEAL_PLAN_MIN_DAYS {
        return Err(format!(
            "Khoảng thời gian tối thiểu {MEAL_PLAN_MIN_DAYS} ngày"
        ));
    }
    if duration_days > MEAL_PLAN_MAX_DAYS {
        return Err(format!(
            "Khoảng thời gian tối đa {MEAL_PLAN_MAX_DAYS} ngày (3 tháng)"
        ));
    }
    Ok(RangeInfo {
        start_date: start_date.to_string(),
        end_date: end_date.to_string(),
        duration_days,
    })
}

pub fn meal_plan_end_date(start_date: &str, duration_days: i64) -> Result<String, String> {
    if !(MEAL_PLAN_MIN_DAYS..=MEAL_PLAN_MAX_DAYS).contains(&duration_days) {
        return Err(format!(
            "Thời lượng phải từ {MEAL_PLAN_MIN_DAYS} đến {MEAL_PLAN_MAX_DAYS} ngày"
        ));
    }
    add_days_to_key(start_date, duration_days - 1)
}

pub fn cycle_index_for_date(
    start_date: &str,
    date_key: &str,
    cycle_days: i64,
) -> Result<Option<i64>, String> {
    if cycle_days < 1 {
        return Err("Chu kỳ phải là số nguyên dương".to_string());
    }
    let diff = days_between_keys(date_key, start_date)?;
    if diff < 0 {
        return Ok(None);
    }
    Ok(Some(diff % cycle_days))
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealPlanPhase {
    pub status: &'static str,
    pub total_days: i64,
    pub days_until_start: Option<i64>,
    pub days_elapsed: i64,
    pub days_remaining: i64,
    pub cycle_index: Option<i64>,
}

pub fn meal_plan_phase(
    start_date: &str,
    end_date: &str,
    today_key: &str,
) -> Result<MealPlanPhase, String> {
    let total_days = days_between_keys(end_date, start_date)? + 1;
    if today_key < start_date {
        return Ok(MealPlanPhase {
            status: "upcoming",
            total_days,
            days_until_start: Some(days_between_keys(start_date, today_key)?),
            days_elapsed: 0,
            days_remaining: total_days,
            cycle_index: None,
        });
    }
    if today_key > end_date {
        return Ok(MealPlanPhase {
            status: "ended",
            total_days,
            days_until_start: None,
            days_elapsed: total_days,
            days_remaining: 0,
            cycle_index: None,
        });
    }
    let days_elapsed = days_between_keys(today_key, start_date)?;
    Ok(MealPlanPhase {
        status: "active",
        total_days,
        days_until_start: Some(0),
        days_elapsed,
        days_remaining: total_days - days_elapsed,
        cycle_index: Some(days_elapsed % MEAL_PLAN_CYCLE_DAYS),
    })
}

pub fn sum_totals_raw(totals: &[Totals]) -> Totals {
    let mut acc = Totals::default();
    for t in totals {
        acc.calories += t.calories;
        acc.protein_g += t.protein_g;
        acc.carbs_g += t.carbs_g;
        acc.fat_g += t.fat_g;
    }
    acc
}

pub fn finalize_totals(t: Totals) -> Totals {
    Totals {
        calories: t.calories.round(),
        protein_g: round1(t.protein_g),
        carbs_g: round1(t.carbs_g),
        fat_g: round1(t.fat_g),
    }
}

pub trait FoodAmountsSource {
    fn amounts(&self) -> FoodAmounts;
}

impl FoodAmountsSource for FoodAmounts {
    fn amounts(&self) -> FoodAmounts {
        *self
    }
}

pub fn sum_foods<I: FoodAmountsSource>(foods: &[I]) -> Totals {
    let raw = sum_totals_raw(
        &foods
            .iter()
            .map(|f| {
                let a = f.amounts();
                Totals {
                    calories: a.calories,
                    protein_g: a.protein_g,
                    carbs_g: a.carbs_g,
                    fat_g: a.fat_g,
                }
            })
            .collect::<Vec<_>>(),
    );
    finalize_totals(raw)
}

pub fn sum_meals(meals_foods: &[Vec<FoodAmounts>]) -> Totals {
    let per_meal: Vec<Totals> = meals_foods.iter().map(|foods| sum_foods(foods)).collect();
    finalize_totals(sum_totals_raw(&per_meal))
}

#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FoodAmounts {
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WeekWindow {
    pub week_index: i64,
    pub label: String,
    pub start: String,
    pub end: String,
    pub days: i64,
}

pub fn meal_plan_week_windows(start_date: &str, end_date: &str) -> Result<Vec<WeekWindow>, String> {
    let range = validate_meal_plan_range(start_date, end_date)?;
    let mut windows = Vec::new();
    let mut offset = 0i64;
    while offset < range.duration_days {
        let start = add_days_to_key(start_date, offset)?;
        let planned_end = add_days_to_key(start_date, offset + MEAL_PLAN_CYCLE_DAYS - 1)?;
        let end = if planned_end.as_str() > end_date {
            end_date.to_string()
        } else {
            planned_end
        };
        windows.push(WeekWindow {
            week_index: windows.len() as i64,
            label: format!("Tuần {}", windows.len() + 1),
            start: start.clone(),
            end: end.clone(),
            days: days_between_keys(&end, &start)? + 1,
        });
        offset += MEAL_PLAN_CYCLE_DAYS;
    }
    Ok(windows)
}

/* Daily targets */

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CalorieRange {
    pub min: f64,
    pub max: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyTargets {
    pub calories: f64,
    pub calorie_range: CalorieRange,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub protein_per_kg: f64,
    pub fat_per_kg: f64,
    pub feasible: bool,
    pub note: Option<String>,
}

pub fn compute_daily_targets(
    tdee: f64,
    weight_kg: f64,
    goal: &str,
) -> Result<DailyTargets, String> {
    let protein_per_kg = if goal == "cut" { 2.0 } else { 1.8 };
    let fat_per_kg = 0.8;
    let calories = calorie_target(tdee, goal).map_err(|e| e.0)?;
    let macros = macro_split(
        weight_kg,
        calories.recommended,
        Some(protein_per_kg),
        Some(fat_per_kg),
    )
    .map_err(|e| e.0)?;
    Ok(DailyTargets {
        calories: calories.recommended,
        calorie_range: CalorieRange {
            min: calories.min,
            max: calories.max,
        },
        protein_g: macros.protein_g,
        carbs_g: macros.carb_g,
        fat_g: macros.fat_g,
        protein_per_kg,
        fat_per_kg,
        feasible: macros.feasible,
        note: macros.note,
    })
}

pub use super::plan_adherence::{
    adherence_grade, compute_meal_plan_adherence, meal_type_label, AdherenceAverages,
    AdherenceMeal, AdherencePlan, AdherencePlanDay, AdherencePlanMeal, AdherenceRow,
    AdherenceStats, MealTypeAdherence, MEAL_TYPE_ORDER,
};

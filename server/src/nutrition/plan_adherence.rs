//! Danh gia muc do bam plan theo tuan (tach tu plan_logic.rs).

use std::collections::HashMap;

use serde::Serialize;

use super::plan_logic::{
    add_days_to_key, cycle_index_for_date, days_between_keys, finalize_totals, sum_totals_raw,
    Totals, MEAL_PLAN_CYCLE_DAYS,
};

/* Adherence */

pub const MEAL_TYPE_ORDER: [&str; 4] = ["breakfast", "lunch", "dinner", "snack"];

pub fn meal_type_label(t: &str) -> &'static str {
    match t {
        "breakfast" => "Bữa sáng",
        "lunch" => "Bữa trưa",
        "dinner" => "Bữa tối",
        _ => "Bữa phụ",
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdherenceRow {
    pub date_key: String,
    pub cycle_index: i64,
    pub logged: bool,
    pub meals: i64,
    pub planned: Totals,
    pub actual: Totals,
    pub calorie_delta_pct: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MealTypeAdherence {
    #[serde(rename = "type")]
    pub typ: String,
    pub label: String,
    pub planned: Totals,
    pub actual: Totals,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdherenceAverages {
    pub planned: Totals,
    pub actual: Totals,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AdherenceStats {
    pub week_start: String,
    pub week_end: String,
    pub days: i64,
    pub counted_days: i64,
    pub logged_days: i64,
    pub missed_days: i64,
    pub coverage_pct: i64,
    pub score: i64,
    pub grade: String,
    pub grade_tone: String,
    pub averages: AdherenceAverages,
    pub rows: Vec<AdherenceRow>,
    pub meal_types: Vec<MealTypeAdherence>,
}

pub fn adherence_grade(score: i64) -> (&'static str, &'static str) {
    if score >= 85 {
        ("Rất bám plan", "emerald")
    } else if score >= 70 {
        ("Khá tốt", "brand")
    } else if score >= 50 {
        ("Trung bình", "amber")
    } else {
        ("Lệch plan", "rose")
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdherencePlanMeal {
    pub typ: String,
    pub totals: Totals,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdherencePlanDay {
    pub meals: Vec<AdherencePlanMeal>,
    pub totals: Option<Totals>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdherencePlan {
    pub start_date: String,
    pub end_date: String,
    pub cycle_days: Vec<AdherencePlanDay>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AdherenceMeal {
    pub date_key: String,
    pub meal_type: String,
    pub totals: Totals,
}

fn score_calories(ratio: f64) -> f64 {
    if !ratio.is_finite() {
        return 0.0;
    }
    let deviation = (ratio - 1.0).abs();
    (1.0 - (deviation - 0.1).max(0.0) / 0.25).clamp(0.0, 1.0)
}

fn score_protein(actual: f64, planned: f64) -> f64 {
    if planned == 0.0 {
        return 0.0;
    }
    let ratio = actual / planned;
    if ratio >= 0.9 {
        return 1.0;
    }
    ((ratio - 0.5) / 0.4).clamp(0.0, 1.0)
}

pub fn compute_meal_plan_adherence(
    plan: &AdherencePlan,
    meals: &[AdherenceMeal],
    week_start: &str,
    week_end: &str,
    today_key: &str,
) -> Result<AdherenceStats, String> {
    if plan.cycle_days.len() as i64 != MEAL_PLAN_CYCLE_DAYS {
        return Err("Plan chưa có đủ 7 ngày thực đơn mẫu để đánh giá".to_string());
    }
    let start = if week_start > plan.start_date.as_str() {
        week_start
    } else {
        &plan.start_date
    };
    let end = if week_end < plan.end_date.as_str() {
        week_end
    } else {
        &plan.end_date
    };
    if start > end {
        return Err("Tuần đánh giá nằm ngoài khoảng thời gian của plan".to_string());
    }

    let mut by_date: HashMap<&str, Vec<&AdherenceMeal>> = HashMap::new();
    for meal in meals {
        if meal.date_key.is_empty() {
            continue;
        }
        by_date
            .entry(meal.date_key.as_str())
            .or_default()
            .push(meal);
    }

    let mut planned_by_type: HashMap<&str, Totals> = MEAL_TYPE_ORDER
        .iter()
        .map(|t| (*t, Totals::default()))
        .collect();
    for day in &plan.cycle_days {
        for meal in &day.meals {
            let typ = if MEAL_TYPE_ORDER.contains(&meal.typ.as_str()) {
                meal.typ.as_str()
            } else {
                "lunch"
            };
            let slot = planned_by_type.entry(typ).or_default();
            slot.calories += meal.totals.calories;
            slot.protein_g += meal.totals.protein_g;
            slot.carbs_g += meal.totals.carbs_g;
            slot.fat_g += meal.totals.fat_g;
        }
    }
    let mut actual_by_type: HashMap<&str, Totals> = MEAL_TYPE_ORDER
        .iter()
        .map(|t| (*t, Totals::default()))
        .collect();

    let mut rows: Vec<AdherenceRow> = Vec::new();
    let mut counted_days = 0i64;
    let mut logged_days = 0i64;
    let mut calorie_score_sum = 0.0f64;
    let mut protein_score_sum = 0.0f64;
    let mut planned_sum = Totals::default();
    let mut actual_sum = Totals::default();

    let mut cursor = start.to_string();
    loop {
        if cursor.as_str() > today_key {
            break;
        }
        if cursor.as_str() > end {
            break;
        }
        let cycle_index =
            cycle_index_for_date(&plan.start_date, &cursor, MEAL_PLAN_CYCLE_DAYS)?.unwrap_or(0);
        if let Some(planned_day) = plan.cycle_days.get(cycle_index as usize) {
            let day_meals: Vec<&&AdherenceMeal> = by_date
                .get(cursor.as_str())
                .map(|v| v.iter().collect())
                .unwrap_or_default();
            let mut actual = Totals::default();
            for meal in &day_meals {
                actual.calories += meal.totals.calories;
                actual.protein_g += meal.totals.protein_g;
                actual.carbs_g += meal.totals.carbs_g;
                actual.fat_g += meal.totals.fat_g;
                let typ = if MEAL_TYPE_ORDER.contains(&meal.meal_type.as_str()) {
                    meal.meal_type.as_str()
                } else {
                    "lunch"
                };
                let slot = actual_by_type.entry(typ).or_default();
                slot.calories += meal.totals.calories;
                slot.protein_g += meal.totals.protein_g;
                slot.carbs_g += meal.totals.carbs_g;
                slot.fat_g += meal.totals.fat_g;
            }
            let planned = planned_day.totals.unwrap_or_else(|| {
                finalize_totals(sum_totals_raw(
                    &planned_day
                        .meals
                        .iter()
                        .map(|m| m.totals)
                        .collect::<Vec<_>>(),
                ))
            });
            let logged = !day_meals.is_empty();
            counted_days += 1;
            planned_sum.calories += planned.calories;
            planned_sum.protein_g += planned.protein_g;
            planned_sum.carbs_g += planned.carbs_g;
            planned_sum.fat_g += planned.fat_g;
            if logged {
                logged_days += 1;
                actual_sum.calories += actual.calories;
                actual_sum.protein_g += actual.protein_g;
                actual_sum.carbs_g += actual.carbs_g;
                actual_sum.fat_g += actual.fat_g;
                calorie_score_sum += score_calories(if planned.calories != 0.0 {
                    actual.calories / planned.calories
                } else {
                    1.0
                });
                protein_score_sum += score_protein(actual.protein_g, planned.protein_g);
            }
            rows.push(AdherenceRow {
                date_key: cursor.clone(),
                cycle_index,
                logged,
                meals: day_meals.len() as i64,
                planned,
                actual: finalize_totals(actual),
                calorie_delta_pct: if planned.calories != 0.0 {
                    (((actual.calories - planned.calories) / planned.calories) * 100.0).round()
                        as i64
                } else {
                    0
                },
            });
        }
        if cursor.as_str() >= end {
            break;
        }
        cursor = add_days_to_key(&cursor, 1)?;
    }

    if counted_days == 0 {
        return Err("Tuần này chưa có ngày nào trong plan để đánh giá".to_string());
    }

    let coverage = logged_days as f64 / counted_days as f64;
    let calorie_score = if logged_days > 0 {
        calorie_score_sum / logged_days as f64
    } else {
        0.0
    };
    let protein_score = if logged_days > 0 {
        protein_score_sum / logged_days as f64
    } else {
        0.0
    };
    let score =
        (100.0 * (0.4 * coverage + 0.35 * calorie_score + 0.25 * protein_score)).round() as i64;
    let (grade, grade_tone) = adherence_grade(score);

    let divide_totals = |t: &Totals, divisor: f64| Totals {
        calories: t.calories / divisor,
        protein_g: t.protein_g / divisor,
        carbs_g: t.carbs_g / divisor,
        fat_g: t.fat_g / divisor,
    };

    let meal_types: Vec<MealTypeAdherence> = MEAL_TYPE_ORDER
        .iter()
        .map(|t| MealTypeAdherence {
            typ: t.to_string(),
            label: meal_type_label(t).to_string(),
            planned: finalize_totals(divide_totals(
                &planned_by_type.get(*t).cloned().unwrap_or_default(),
                MEAL_PLAN_CYCLE_DAYS as f64,
            )),
            actual: finalize_totals(divide_totals(
                &actual_by_type.get(*t).cloned().unwrap_or_default(),
                if logged_days > 0 {
                    logged_days as f64
                } else {
                    1.0
                },
            )),
        })
        .collect();

    Ok(AdherenceStats {
        week_start: start.to_string(),
        week_end: end.to_string(),
        days: days_between_keys(end, start)? + 1,
        counted_days,
        logged_days,
        missed_days: counted_days - logged_days,
        coverage_pct: (coverage * 100.0).round() as i64,
        score,
        grade: grade.to_string(),
        grade_tone: grade_tone.to_string(),
        averages: AdherenceAverages {
            planned: finalize_totals(divide_totals(&planned_sum, counted_days as f64)),
            actual: finalize_totals(divide_totals(
                &actual_sum,
                if logged_days > 0 {
                    logged_days as f64
                } else {
                    1.0
                },
            )),
        },
        rows,
        meal_types,
    })
}

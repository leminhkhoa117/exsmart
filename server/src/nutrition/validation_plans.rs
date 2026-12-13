//! Validate meal plan + favorites (tach tu validation.rs).

use serde::Deserialize;

use crate::{contract::ErrorDetail, error::AppError};

use super::validation::{
    check_date, check_int, check_num, check_str, detail, validation, MEAL_TYPES,
};

/* Meal plans */

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreferencesInput {
    #[serde(rename = "mealsPerDay", default)]
    pub meals_per_day: Option<f64>,
    #[serde(rename = "dietStyle", default)]
    pub diet_style: Option<String>,
    #[serde(default)]
    pub allergies: Option<Vec<String>>,
    #[serde(default)]
    pub dislikes: Option<String>,
    #[serde(default)]
    pub budget: Option<String>,
    #[serde(rename = "cookingMinutes", default)]
    pub cooking_minutes: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanFoodInput {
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

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanMealInput {
    #[serde(rename = "type", default)]
    pub typ: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    pub foods: Vec<PlanFoodInput>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlanDayInput {
    pub label: Option<String>,
    pub meals: Vec<PlanMealInput>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealPlanCreateInput {
    pub name: String,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(rename = "startDate")]
    pub start_date: String,
    #[serde(rename = "endDate")]
    pub end_date: String,
    #[serde(rename = "preferences", default)]
    pub preferences: Option<PreferencesInput>,
    #[serde(rename = "cycleDays")]
    pub cycle_days: Vec<PlanDayInput>,
    #[serde(default)]
    pub rationale: Option<String>,
    #[serde(default)]
    pub cautions: Option<Vec<String>>,
    #[serde(rename = "evidenceIds", default)]
    pub evidence_ids: Option<Vec<String>>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
}

#[derive(Debug, Clone)]
pub struct VPlanFood {
    pub name: String,
    pub portion: String,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

#[derive(Debug, Clone)]
pub struct VPlanMeal {
    pub typ: Option<String>,
    pub name: String,
    pub foods: Vec<VPlanFood>,
}

#[derive(Debug, Clone)]
pub struct VPlanDay {
    pub label: Option<String>,
    pub meals: Vec<VPlanMeal>,
}

#[derive(Debug, Clone)]
pub struct ValidatedPreferences {
    pub meals_per_day: i64,
    pub diet_style: String,
    pub allergies: Vec<String>,
    pub dislikes: String,
    pub budget: String,
    pub cooking_minutes: i64,
    pub notes: String,
}

#[derive(Debug, Clone)]
pub struct ValidatedMealPlanCreate {
    pub name: String,
    pub goal: String,
    pub start_date: String,
    pub end_date: String,
    pub preferences: ValidatedPreferences,
    pub cycle_days: Vec<VPlanDay>,
    pub rationale: String,
    pub cautions: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub source: String,
    pub model: String,
}

pub(crate) fn validate_preferences(
    input: Option<&PreferencesInput>,
    details: &mut Vec<ErrorDetail>,
) -> ValidatedPreferences {
    let mut out = ValidatedPreferences {
        meals_per_day: 3,
        diet_style: "omnivore".to_string(),
        allergies: Vec::new(),
        dislikes: String::new(),
        budget: "medium".to_string(),
        cooking_minutes: 30,
        notes: String::new(),
    };
    let Some(p) = input else { return out };
    if let Some(v) = p.meals_per_day {
        if let Some(n) = check_int(details, "preferences.mealsPerDay", v, 3.0, 5.0) {
            out.meals_per_day = n;
        }
    }
    if let Some(s) = &p.diet_style {
        if ![
            "omnivore",
            "high_protein",
            "vegetarian",
            "vegan",
            "pescatarian",
        ]
        .contains(&s.as_str())
        {
            details.push(detail("preferences.dietStyle", "dietStyle không hợp lệ"));
        } else {
            out.diet_style = s.clone();
        }
    }
    if let Some(allergies) = &p.allergies {
        if allergies.len() > 20 {
            details.push(detail("preferences.allergies", "Tối đa 20 dị ứng"));
        }
        for (i, a) in allergies.iter().enumerate() {
            if a.trim().chars().count() > 80 {
                details.push(detail(
                    &format!("preferences.allergies[{i}]"),
                    "Dị ứng tối đa 80 ký tự",
                ));
            }
        }
        out.allergies = allergies.iter().map(|s| s.trim().to_string()).collect();
    }
    if let Some(d) = &p.dislikes {
        if d.chars().count() > 1000 {
            details.push(detail("preferences.dislikes", "dislikes tối đa 1000 ký tự"));
        }
        out.dislikes = d.clone();
    }
    if let Some(b) = &p.budget {
        if !["low", "medium", "high"].contains(&b.as_str()) {
            details.push(detail("preferences.budget", "budget không hợp lệ"));
        } else {
            out.budget = b.clone();
        }
    }
    if let Some(v) = p.cooking_minutes {
        if let Some(n) = check_int(details, "preferences.cookingMinutes", v, 10.0, 180.0) {
            out.cooking_minutes = n;
        }
    }
    if let Some(n) = &p.notes {
        if n.chars().count() > 2000 {
            details.push(detail("preferences.notes", "notes tối đa 2000 ký tự"));
        }
        out.notes = n.clone();
    }
    out
}

fn validate_plan_food(
    input: &PlanFoodInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<VPlanFood> {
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
    Some(VPlanFood {
        name: input.name.trim().to_string(),
        portion: portion.trim().to_string(),
        calories: num("calories", input.calories, 3000.0, details),
        protein_g: num("proteinG", input.protein_g, 500.0, details),
        carbs_g: num("carbsG", input.carbs_g, 500.0, details),
        fat_g: num("fatG", input.fat_g, 300.0, details),
    })
}

pub fn validate_meal_plan_create(
    input: MealPlanCreateInput,
) -> Result<ValidatedMealPlanCreate, AppError> {
    let mut details = Vec::new();
    check_str(&mut details, "name", &input.name, 2, 160);
    let goal = input.goal.clone().unwrap_or_else(|| "maintain".to_string());
    if !["cut", "maintain", "lean_bulk", "bulk"].contains(&goal.as_str()) {
        details.push(detail("goal", "goal không hợp lệ"));
    }
    check_date(&mut details, "startDate", &input.start_date);
    check_date(&mut details, "endDate", &input.end_date);
    let preferences = validate_preferences(input.preferences.as_ref(), &mut details);
    if input.cycle_days.len() != 7 {
        details.push(detail("cycleDays", "Cần đúng 7 ngày thực đơn mẫu"));
    }
    let mut cycle_days = Vec::new();
    for (di, day) in input.cycle_days.iter().enumerate() {
        let dpath = format!("cycleDays[{di}]");
        if let Some(label) = &day.label {
            check_str(&mut details, &format!("{dpath}.label"), label, 1, 40);
        }
        if day.meals.is_empty() || day.meals.len() > 6 {
            details.push(detail(
                &format!("{dpath}.meals"),
                "Số bữa mỗi ngày từ 1 đến 6",
            ));
        }
        let mut meals = Vec::new();
        for (mi, meal) in day.meals.iter().enumerate() {
            let mpath = format!("{dpath}.meals[{mi}]");
            if let Some(t) = &meal.typ {
                if !MEAL_TYPES.contains(&t.as_str()) {
                    details.push(detail(&format!("{mpath}.type"), "type không hợp lệ"));
                }
            }
            let name = meal.name.clone().unwrap_or_default();
            if name.trim().chars().count() > 160 {
                details.push(detail(&format!("{mpath}.name"), "name tối đa 160 ký tự"));
            }
            if meal.foods.is_empty() || meal.foods.len() > 12 {
                details.push(detail(
                    &format!("{mpath}.foods"),
                    "Số món mỗi bữa từ 1 đến 12",
                ));
            }
            let mut foods = Vec::new();
            for (fi, food) in meal.foods.iter().enumerate() {
                if let Some(v) =
                    validate_plan_food(food, &format!("{mpath}.foods[{fi}]"), &mut details)
                {
                    foods.push(v);
                }
            }
            meals.push(VPlanMeal {
                typ: meal.typ.clone(),
                name: name.trim().to_string(),
                foods,
            });
        }
        cycle_days.push(VPlanDay {
            label: day.label.clone(),
            meals,
        });
    }
    let rationale = input.rationale.clone().unwrap_or_default();
    if rationale.chars().count() > 8000 {
        details.push(detail("rationale", "rationale tối đa 8000 ký tự"));
    }
    let cautions = input.cautions.clone().unwrap_or_default();
    if cautions.len() > 20 {
        details.push(detail("cautions", "Tối đa 20 lưu ý"));
    }
    for (i, c) in cautions.iter().enumerate() {
        if c.chars().count() > 500 {
            details.push(detail(&format!("cautions[{i}]"), "Lưu ý tối đa 500 ký tự"));
        }
    }
    let evidence_ids = input.evidence_ids.clone().unwrap_or_default();
    if evidence_ids.len() > 10 {
        details.push(detail("evidenceIds", "Tối đa 10 bằng chứng"));
    }
    let source = input.source.clone().unwrap_or_else(|| "ai".to_string());
    if !["ai", "fallback", "manual"].contains(&source.as_str()) {
        details.push(detail("source", "source không hợp lệ"));
    }
    let model = input.model.clone().unwrap_or_default();
    if model.chars().count() > 120 {
        details.push(detail("model", "model tối đa 120 ký tự"));
    }
    if details.is_empty() {
        Ok(ValidatedMealPlanCreate {
            name: input.name.trim().to_string(),
            goal,
            start_date: input.start_date,
            end_date: input.end_date,
            preferences,
            cycle_days,
            rationale,
            cautions,
            evidence_ids,
            source,
            model,
        })
    } else {
        Err(validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MealPlanSuggestInput {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(rename = "startDate")]
    pub start_date: String,
    #[serde(rename = "endDate")]
    pub end_date: String,
    #[serde(rename = "mealsPerDay", default)]
    pub meals_per_day: Option<f64>,
    #[serde(rename = "dietStyle", default)]
    pub diet_style: Option<String>,
    #[serde(default)]
    pub allergies: Option<Vec<String>>,
    #[serde(default)]
    pub dislikes: Option<String>,
    #[serde(default)]
    pub budget: Option<String>,
    #[serde(rename = "cookingMinutes", default)]
    pub cooking_minutes: Option<f64>,
    #[serde(default)]
    pub notes: Option<String>,
}

pub fn validate_meal_plan_suggest(
    input: MealPlanSuggestInput,
) -> Result<(String, String), AppError> {
    let mut details = Vec::new();
    if let Some(n) = &input.name {
        if n.trim().chars().count() > 120 {
            details.push(detail("name", "name tối đa 120 ký tự"));
        }
    }
    if let Some(g) = &input.goal {
        if !["cut", "maintain", "lean_bulk", "bulk"].contains(&g.as_str()) {
            details.push(detail("goal", "goal không hợp lệ"));
        }
    }
    check_date(&mut details, "startDate", &input.start_date);
    check_date(&mut details, "endDate", &input.end_date);
    // Validate preferences phan mung (dung lai logic preferences neu co)
    let prefs_probe = PreferencesInput {
        meals_per_day: input.meals_per_day,
        diet_style: input.diet_style.clone(),
        allergies: input.allergies.clone(),
        dislikes: input.dislikes.clone(),
        budget: input.budget.clone(),
        cooking_minutes: input.cooking_minutes,
        notes: input.notes.clone(),
    };
    let _ = validate_preferences(Some(&prefs_probe), &mut details);
    if details.is_empty() {
        Ok((input.start_date, input.end_date))
    } else {
        Err(validation(details))
    }
}

/* Favorites */

#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FavoriteItemInput {
    pub name: String,
    #[serde(default)]
    pub portion: Option<String>,
    #[serde(default)]
    pub grams: Option<Option<f64>>,
    #[serde(default)]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default)]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default)]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default)]
    pub fat_g: Option<f64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FavoriteCreateInput {
    pub name: String,
    #[serde(default)]
    pub portion: Option<String>,
    #[serde(default)]
    pub grams: Option<Option<f64>>,
    #[serde(default)]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default)]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default)]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default)]
    pub fat_g: Option<f64>,
    #[serde(default)]
    pub source: Option<String>,
    #[serde(default)]
    pub kind: Option<String>,
    #[serde(default)]
    pub items: Option<Vec<FavoriteItemInput>>,
}

#[derive(Debug, Clone)]
pub struct ValidatedFavoriteItem {
    pub name: String,
    pub portion: String,
    pub grams: Option<f64>,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

#[derive(Debug, Clone)]
pub struct ValidatedFavorite {
    pub name: String,
    pub portion: String,
    pub grams: Option<f64>,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub source: String,
    pub kind: String,
    pub items: Vec<ValidatedFavoriteItem>,
}

fn validate_favorite_item(
    input: &FavoriteItemInput,
    path: &str,
    details: &mut Vec<ErrorDetail>,
) -> Option<ValidatedFavoriteItem> {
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
    let grams = match input.grams {
        Some(Some(v)) => check_num(details, &format!("{path}.grams"), v, 0.0, 5000.0),
        _ => None,
    };
    let num = |field: &str, v: Option<f64>, max: f64, details: &mut Vec<ErrorDetail>| -> f64 {
        match v {
            Some(x) => check_num(details, &format!("{path}.{field}"), x, 0.0, max).unwrap_or(0.0),
            None => 0.0,
        }
    };
    Some(ValidatedFavoriteItem {
        name: input.name.trim().to_string(),
        portion: portion.trim().to_string(),
        grams,
        calories: num("calories", input.calories, 5000.0, details),
        protein_g: num("proteinG", input.protein_g, 500.0, details),
        carbs_g: num("carbsG", input.carbs_g, 1000.0, details),
        fat_g: num("fatG", input.fat_g, 500.0, details),
    })
}

pub fn validate_favorite_create(input: FavoriteCreateInput) -> Result<ValidatedFavorite, AppError> {
    let mut details = Vec::new();
    if input.name.trim().is_empty() {
        details.push(detail("name", "Tên món không được để trống"));
    } else {
        check_str(&mut details, "name", &input.name, 1, 160);
    }
    let portion = input.portion.clone().unwrap_or_default();
    if portion.trim().chars().count() > 120 {
        details.push(detail("portion", "portion tối đa 120 ký tự"));
    }
    let grams = match input.grams {
        Some(Some(v)) => check_num(&mut details, "grams", v, 0.0, 5000.0),
        _ => None,
    };
    let num = |field: &str, v: Option<f64>, max: f64, details: &mut Vec<ErrorDetail>| -> f64 {
        match v {
            Some(x) => check_num(details, field, x, 0.0, max).unwrap_or(0.0),
            None => 0.0,
        }
    };
    let source = input.source.clone().unwrap_or_else(|| "manual".to_string());
    if !["ai", "manual", "barcode"].contains(&source.as_str()) {
        details.push(detail("source", "source không hợp lệ"));
    }
    let kind = input.kind.clone().unwrap_or_else(|| "dish".to_string());
    if !["dish", "meal"].contains(&kind.as_str()) {
        details.push(detail("kind", "kind không hợp lệ"));
    }
    let items_in = input.items.clone().unwrap_or_default();
    if items_in.len() > 30 {
        details.push(detail("items", "Tối đa 30 món"));
    }
    let mut items = Vec::new();
    for (i, item) in items_in.iter().enumerate() {
        if let Some(v) = validate_favorite_item(item, &format!("items[{i}]"), &mut details) {
            items.push(v);
        }
    }
    if kind == "meal" && items_in.is_empty() {
        details.push(detail("items", "Bữa mẫu cần ít nhất 1 món."));
    }
    if details.is_empty() {
        Ok(ValidatedFavorite {
            name: input.name.trim().to_string(),
            portion: portion.trim().to_string(),
            grams,
            calories: num("calories", input.calories, 5000.0, &mut details),
            protein_g: num("proteinG", input.protein_g, 500.0, &mut details),
            carbs_g: num("carbsG", input.carbs_g, 1000.0, &mut details),
            fat_g: num("fatG", input.fat_g, 500.0, &mut details),
            source,
            kind,
            items,
        })
    } else {
        Err(validation(details))
    }
}

pub use super::validation_suggest::{validate_meal_plan_suggest_full, ValidatedMealPlanSuggest};

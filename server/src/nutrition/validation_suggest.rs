//! Validate tham so goi y meal plan AI (tach tu validation_plans.rs).

use crate::error::AppError;

use super::validation::{check_date, detail, validation};
use super::validation_plans::{
    validate_preferences, MealPlanSuggestInput, PreferencesInput, ValidatedPreferences,
};

#[derive(Debug, Clone)]
pub struct ValidatedMealPlanSuggest {
    pub name: Option<String>,
    pub goal: String,
    pub start_date: String,
    pub end_date: String,
    pub preferences: ValidatedPreferences,
}

pub fn validate_meal_plan_suggest_full(
    input: MealPlanSuggestInput,
) -> Result<ValidatedMealPlanSuggest, AppError> {
    let mut details = Vec::new();
    if let Some(n) = &input.name {
        if n.trim().chars().count() > 120 {
            details.push(detail("name", "name tối đa 120 ký tự"));
        }
    }
    let goal = input.goal.clone().unwrap_or_else(|| "maintain".to_string());
    if !["cut", "maintain", "lean_bulk", "bulk"].contains(&goal.as_str()) {
        details.push(detail("goal", "goal không hợp lệ"));
    }
    check_date(&mut details, "startDate", &input.start_date);
    check_date(&mut details, "endDate", &input.end_date);
    let prefs_probe = PreferencesInput {
        meals_per_day: input.meals_per_day,
        diet_style: input.diet_style.clone(),
        allergies: input.allergies.clone(),
        dislikes: input.dislikes.clone(),
        budget: input.budget.clone(),
        cooking_minutes: input.cooking_minutes,
        notes: input.notes.clone(),
    };
    let preferences = validate_preferences(Some(&prefs_probe), &mut details);
    if details.is_empty() {
        Ok(ValidatedMealPlanSuggest {
            name: input.name,
            goal,
            start_date: input.start_date,
            end_date: input.end_date,
            preferences,
        })
    } else {
        Err(validation(details))
    }
}

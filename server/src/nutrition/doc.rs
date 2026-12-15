use bson::{DateTime, Document};
use mongodb::bson::{self, oid::ObjectId};
use serde::{Deserialize, Deserializer, Serialize};

use crate::contract::{
    FoodFavoriteDto, FoodFavoriteItemDto, MealAnalysisDto, MealDto, MealItemDto, MealPlanDayDto,
    MealPlanDto, MealPlanPreferencesDto, MealPlanReviewDto, PlanFoodDto, PlanMealDto,
};

use super::plan_logic::{FoodAmounts, Totals};

fn de_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<bson::Bson>::deserialize(deserializer)?;
    Ok(v.and_then(|b| crate::db::bson_to_f64(&b)))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MealItemDoc {
    pub name: String,
    #[serde(default)]
    pub portion: String,
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default, deserialize_with = "de_opt_f64")]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default, deserialize_with = "de_opt_f64")]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default, deserialize_with = "de_opt_f64")]
    pub fat_g: Option<f64>,
    #[serde(default = "default_high")]
    pub confidence: String,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub grams: Option<f64>,
}

fn default_high() -> String {
    "high".to_string()
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MealAnalysisDoc {
    #[serde(default)]
    pub items: Vec<MealItemDoc>,
    #[serde(default)]
    pub totals: Totals,
    #[serde(default)]
    pub confidence: String,
    #[serde(default)]
    pub assumptions: Vec<String>,
    #[serde(default)]
    pub caveats: Vec<String>,
    #[serde(default)]
    pub disclaimer: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ImageRefDoc {
    #[serde(default)]
    pub filename: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MealDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "dateKey")]
    pub date_key: String,
    #[serde(rename = "mealType", default = "default_lunch")]
    pub meal_type: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default = "default_ai_source")]
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<ImageRefDoc>,
    #[serde(default)]
    pub analysis: MealAnalysisDoc,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_lunch() -> String {
    "lunch".to_string()
}
fn default_ai_source() -> String {
    "ai".to_string()
}

impl MealDoc {
    pub fn to_dto(&self) -> MealDto {
        MealDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            date_key: self.date_key.clone(),
            meal_type: self.meal_type.clone(),
            description: self.description.clone(),
            notes: self.notes.clone(),
            source: self.source.clone(),
            image: self.image.as_ref().map(|i| i.filename.clone()),
            analysis: MealAnalysisDto {
                items: self
                    .analysis
                    .items
                    .iter()
                    .map(|i| MealItemDto {
                        name: i.name.clone(),
                        portion: i.portion.clone(),
                        calories: i.calories.unwrap_or(0.0),
                        protein_g: i.protein_g.unwrap_or(0.0),
                        carbs_g: i.carbs_g.unwrap_or(0.0),
                        fat_g: i.fat_g.unwrap_or(0.0),
                        confidence: i.confidence.clone(),
                    })
                    .collect(),
                totals: self.analysis.totals,
                confidence: self.analysis.confidence.clone(),
                assumptions: self.analysis.assumptions.clone(),
                caveats: self.analysis.caveats.clone(),
                disclaimer: self.analysis.disclaimer.clone(),
            },
            model: self.model.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanFoodDoc {
    pub name: String,
    #[serde(default)]
    pub portion: String,
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default, deserialize_with = "de_opt_f64")]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default, deserialize_with = "de_opt_f64")]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default, deserialize_with = "de_opt_f64")]
    pub fat_g: Option<f64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanMealDoc {
    #[serde(rename = "type", default = "default_lunch")]
    pub typ: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub foods: Vec<PlanFoodDoc>,
    #[serde(default)]
    pub totals: Totals,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PlanDayDoc {
    pub label: String,
    #[serde(default)]
    pub meals: Vec<PlanMealDoc>,
    #[serde(default)]
    pub totals: Totals,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PreferencesDoc {
    #[serde(rename = "mealsPerDay", default = "default_meals_per_day")]
    pub meals_per_day: i64,
    #[serde(rename = "dietStyle", default = "default_diet_style")]
    pub diet_style: String,
    #[serde(default)]
    pub allergies: Vec<String>,
    #[serde(default)]
    pub dislikes: String,
    #[serde(default = "default_budget")]
    pub budget: String,
    #[serde(rename = "cookingMinutes", default = "default_cooking")]
    pub cooking_minutes: i64,
    #[serde(default)]
    pub notes: String,
}

fn default_meals_per_day() -> i64 {
    3
}
fn default_diet_style() -> String {
    "omnivore".to_string()
}
fn default_budget() -> String {
    "medium".to_string()
}
fn default_cooking() -> i64 {
    30
}

impl Default for PreferencesDoc {
    fn default() -> Self {
        PreferencesDoc {
            meals_per_day: 3,
            diet_style: "omnivore".to_string(),
            allergies: Vec::new(),
            dislikes: String::new(),
            budget: "medium".to_string(),
            cooking_minutes: 30,
            notes: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MealPlanDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    pub name: String,
    #[serde(default = "default_goal")]
    pub goal: String,
    #[serde(rename = "startDate")]
    pub start_date: String,
    #[serde(rename = "endDate")]
    pub end_date: String,
    #[serde(rename = "durationDays", default)]
    pub duration_days: i64,
    #[serde(default = "default_active")]
    pub status: String,
    #[serde(rename = "dailyTargets", default)]
    pub daily_targets: Totals,
    #[serde(rename = "cycleDays", default)]
    pub cycle_days: Vec<PlanDayDoc>,
    #[serde(default)]
    pub preferences: PreferencesDoc,
    #[serde(default)]
    pub rationale: String,
    #[serde(default)]
    pub cautions: Vec<String>,
    #[serde(rename = "evidenceIds", default)]
    pub evidence_ids: Vec<String>,
    #[serde(default = "default_ai_source")]
    pub source: String,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_goal() -> String {
    "maintain".to_string()
}
fn default_active() -> String {
    "active".to_string()
}

impl MealPlanDoc {
    pub fn to_dto(&self, evidence: Vec<crate::contract::EvidenceReferenceDto>) -> MealPlanDto {
        MealPlanDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            name: self.name.clone(),
            goal: self.goal.clone(),
            start_date: self.start_date.clone(),
            end_date: self.end_date.clone(),
            duration_days: self.duration_days,
            status: self.status.clone(),
            daily_targets: self.daily_targets,
            cycle_days: self
                .cycle_days
                .iter()
                .map(|d| MealPlanDayDto {
                    label: d.label.clone(),
                    meals: d
                        .meals
                        .iter()
                        .map(|m| PlanMealDto {
                            typ: m.typ.clone(),
                            name: m.name.clone(),
                            foods: m
                                .foods
                                .iter()
                                .map(|f| PlanFoodDto {
                                    name: f.name.clone(),
                                    portion: f.portion.clone(),
                                    calories: f.calories.unwrap_or(0.0),
                                    protein_g: f.protein_g.unwrap_or(0.0),
                                    carbs_g: f.carbs_g.unwrap_or(0.0),
                                    fat_g: f.fat_g.unwrap_or(0.0),
                                })
                                .collect(),
                            totals: m.totals,
                        })
                        .collect(),
                    totals: d.totals,
                })
                .collect(),
            preferences: MealPlanPreferencesDto {
                meals_per_day: self.preferences.meals_per_day,
                diet_style: self.preferences.diet_style.clone(),
                allergies: self.preferences.allergies.clone(),
                dislikes: self.preferences.dislikes.clone(),
                budget: self.preferences.budget.clone(),
                cooking_minutes: self.preferences.cooking_minutes,
                notes: self.preferences.notes.clone(),
            },
            rationale: self.rationale.clone(),
            cautions: self.cautions.clone(),
            evidence_ids: self.evidence_ids.clone(),
            evidence,
            source: self.source.clone(),
            model: self.model.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MealPlanReviewDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "planId")]
    pub plan_id: ObjectId,
    #[serde(rename = "weekIndex")]
    pub week_index: i64,
    #[serde(rename = "weekStart")]
    pub week_start: String,
    #[serde(rename = "weekEnd")]
    pub week_end: String,
    pub score: f64,
    #[serde(default)]
    pub grade: String,
    pub content: serde_json::Value,
    #[serde(default)]
    pub model: String,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl MealPlanReviewDoc {
    pub fn to_dto(&self) -> MealPlanReviewDto {
        MealPlanReviewDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            plan_id: self.plan_id.to_hex(),
            week_index: self.week_index,
            week_start: self.week_start.clone(),
            week_end: self.week_end.clone(),
            score: self.score,
            grade: self.grade.clone(),
            content: self.content.clone(),
            model: self.model.clone(),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct FavoriteItemDoc {
    pub name: String,
    #[serde(default)]
    pub portion: String,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub grams: Option<f64>,
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default, deserialize_with = "de_opt_f64")]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default, deserialize_with = "de_opt_f64")]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default, deserialize_with = "de_opt_f64")]
    pub fat_g: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodFavoriteDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(default = "default_dish")]
    pub kind: String,
    #[serde(default)]
    pub items: Vec<FavoriteItemDoc>,
    pub name: String,
    #[serde(default)]
    pub portion: String,
    #[serde(
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub grams: Option<f64>,
    #[serde(default, deserialize_with = "de_opt_f64")]
    pub calories: Option<f64>,
    #[serde(rename = "proteinG", default, deserialize_with = "de_opt_f64")]
    pub protein_g: Option<f64>,
    #[serde(rename = "carbsG", default, deserialize_with = "de_opt_f64")]
    pub carbs_g: Option<f64>,
    #[serde(rename = "fatG", default, deserialize_with = "de_opt_f64")]
    pub fat_g: Option<f64>,
    #[serde(default = "default_manual")]
    pub source: String,
    #[serde(rename = "useCount", default)]
    pub use_count: i64,
    #[serde(
        rename = "lastUsedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub last_used_at: Option<DateTime>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

fn default_dish() -> String {
    "dish".to_string()
}
fn default_manual() -> String {
    "manual".to_string()
}

impl FoodFavoriteDoc {
    pub fn to_dto(&self) -> FoodFavoriteDto {
        FoodFavoriteDto {
            id: self.id.to_hex(),
            user_id: self.user_id.to_hex(),
            kind: self.kind.clone(),
            items: self
                .items
                .iter()
                .map(|i| FoodFavoriteItemDto {
                    name: i.name.clone(),
                    portion: i.portion.clone(),
                    grams: i.grams,
                    calories: i.calories.unwrap_or(0.0),
                    protein_g: i.protein_g.unwrap_or(0.0),
                    carbs_g: i.carbs_g.unwrap_or(0.0),
                    fat_g: i.fat_g.unwrap_or(0.0),
                })
                .collect(),
            name: self.name.clone(),
            portion: self.portion.clone(),
            grams: self.grams,
            calories: self.calories.unwrap_or(0.0),
            protein_g: self.protein_g.unwrap_or(0.0),
            carbs_g: self.carbs_g.unwrap_or(0.0),
            fat_g: self.fat_g.unwrap_or(0.0),
            source: self.source.clone(),
            use_count: self.use_count,
            last_used_at: self.last_used_at.as_ref().map(crate::auth::store::fmt_dt),
            created_at: self.created_at.as_ref().map(crate::auth::store::fmt_dt),
            updated_at: self.updated_at.as_ref().map(crate::auth::store::fmt_dt),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FoodCacheDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub gtin: String,
    pub found: bool,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub payload: serde_json::Value,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

impl crate::nutrition::plan_logic::FoodAmountsSource for MealItemDoc {
    fn amounts(&self) -> FoodAmounts {
        FoodAmounts {
            calories: self.calories.unwrap_or(0.0),
            protein_g: self.protein_g.unwrap_or(0.0),
            carbs_g: self.carbs_g.unwrap_or(0.0),
            fat_g: self.fat_g.unwrap_or(0.0),
        }
    }
}

impl crate::nutrition::plan_logic::FoodAmountsSource for PlanFoodDoc {
    fn amounts(&self) -> FoodAmounts {
        FoodAmounts {
            calories: self.calories.unwrap_or(0.0),
            protein_g: self.protein_g.unwrap_or(0.0),
            carbs_g: self.carbs_g.unwrap_or(0.0),
            fat_g: self.fat_g.unwrap_or(0.0),
        }
    }
}

impl crate::nutrition::plan_logic::FoodAmountsSource for FavoriteItemDoc {
    fn amounts(&self) -> FoodAmounts {
        FoodAmounts {
            calories: self.calories.unwrap_or(0.0),
            protein_g: self.protein_g.unwrap_or(0.0),
            carbs_g: self.carbs_g.unwrap_or(0.0),
            fat_g: self.fat_g.unwrap_or(0.0),
        }
    }
}

pub fn meals_coll(db: &mongodb::Database) -> mongodb::Collection<MealDoc> {
    db.collection::<MealDoc>("meals")
}

pub fn meal_plans_coll(db: &mongodb::Database) -> mongodb::Collection<MealPlanDoc> {
    db.collection::<MealPlanDoc>("mealplans")
}

pub fn meal_plan_reviews_coll(db: &mongodb::Database) -> mongodb::Collection<MealPlanReviewDoc> {
    db.collection::<MealPlanReviewDoc>("mealplanreviews")
}

pub fn food_caches_coll(db: &mongodb::Database) -> mongodb::Collection<FoodCacheDoc> {
    db.collection::<FoodCacheDoc>("foodcaches")
}

pub fn food_favorites_coll(db: &mongodb::Database) -> mongodb::Collection<FoodFavoriteDoc> {
    db.collection::<FoodFavoriteDoc>("foodfavorites")
}

pub fn doc_coll(db: &mongodb::Database, name: &str) -> mongodb::Collection<Document> {
    db.collection::<Document>(name)
}

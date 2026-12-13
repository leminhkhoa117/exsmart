use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use ts_rs::TS;

/// Loi chi tiet cho mot truong du lieu khong hop le (thay cho zod issues cu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ErrorDetail {
    pub path: String,
    pub message: String,
}

/// Body loi chuan: { "error": { code, message, details? } } — giu nguyen envelope client dang dung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ErrorBody {
    pub code: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub details: Option<Vec<ErrorDetail>>,
}

/// Payload cua GET /api/health va /api/ready (giu dinh dang cu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct HealthResponse {
    pub ok: bool,
    pub service: String,
    pub db: String,
    #[ts(type = "number")]
    pub uptime_sec: u64,
    pub time: String,
}

/// Ho so ca nhan cua user (subset cua profile trong User cu). Mo rong dan o lat S1.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct UserProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_level: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experience: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    #[serde(default)]
    pub health_conditions: Vec<String>,
    #[serde(default)]
    pub condition_notes: String,
}

/// User da loc bo thong tin nhay cam, dung cho moi response auth (tuong duong toSafeJSON cu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AuthUser {
    #[serde(rename = "_id")]
    pub id: String,
    pub email: String,
    pub has_password: bool,
    pub google_linked: bool,
    pub email_verified: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    pub name: String,
    pub profile: UserProfile,
    pub onboarding_required: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Thong tin mot phien dang nhap theo thiet bi (GET /me/sessions).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct SessionInfo {
    pub id: String,
    pub current: bool,
    pub device: String,
    pub user_agent: String,
    pub ip: String,
    pub remember: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
}

/// Muc do dung AI hom nay cua user (GET /me/ai-usage).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AiUsageResponse {
    pub date_key: String,
    pub summarize: i64,
    pub translate: i64,
    pub ask: i64,
    pub search: i64,
    pub synthesize: i64,
    pub apply: i64,
    pub quiz: i64,
    pub vision: i64,
    pub mealplan: i64,
    pub muscle: i64,
    pub curriculum: i64,
    pub limit: i64,
    pub tokens_in: i64,
    pub tokens_out: i64,
    pub cost_usd: f64,
}

/// Tong macro/calori dang chuan (dung cho meal analysis, plan targets, favorites).
pub type TotalsDto = crate::nutrition::plan_logic::Totals;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealItemDto {
    pub name: String,
    pub portion: String,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub confidence: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealAnalysisDto {
    pub items: Vec<MealItemDto>,
    pub totals: TotalsDto,
    pub confidence: String,
    pub assumptions: Vec<String>,
    pub caveats: Vec<String>,
    pub disclaimer: String,
}

/// Mot bua an cua user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub date_key: String,
    pub meal_type: String,
    pub description: String,
    pub notes: String,
    pub source: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image: Option<String>,
    pub analysis: MealAnalysisDto,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealSummaryDto {
    pub date_key: String,
    pub meals: i64,
    pub totals: TotalsDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PlanFoodDto {
    pub name: String,
    pub portion: String,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PlanMealDto {
    #[serde(rename = "type")]
    pub typ: String,
    pub name: String,
    pub foods: Vec<PlanFoodDto>,
    pub totals: TotalsDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealPlanDayDto {
    pub label: String,
    pub meals: Vec<PlanMealDto>,
    pub totals: TotalsDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealPlanPreferencesDto {
    pub meals_per_day: i64,
    pub diet_style: String,
    pub allergies: Vec<String>,
    pub dislikes: String,
    pub budget: String,
    pub cooking_minutes: i64,
    pub notes: String,
}

/// Ke hoach an uong 7 ngay (chu ky lap lai) cua user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealPlanDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub goal: String,
    pub start_date: String,
    pub end_date: String,
    pub duration_days: i64,
    pub status: String,
    pub daily_targets: TotalsDto,
    pub cycle_days: Vec<MealPlanDayDto>,
    pub preferences: MealPlanPreferencesDto,
    pub rationale: String,
    pub cautions: Vec<String>,
    pub evidence_ids: Vec<String>,
    pub evidence: Vec<EvidenceReferenceDto>,
    pub source: String,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealPlanReviewDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub plan_id: String,
    pub week_index: i64,
    pub week_start: String,
    pub week_end: String,
    pub score: f64,
    pub grade: String,
    #[ts(type = "unknown")]
    pub content: serde_json::Value,
    pub model: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct FoodFavoriteItemDto {
    pub name: String,
    pub portion: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grams: Option<f64>,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

/// Mon an thuong dung (dish) hoac bua mau (meal) cua user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct FoodFavoriteDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub kind: String,
    pub items: Vec<FoodFavoriteItemDto>,
    pub name: String,
    pub portion: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grams: Option<f64>,
    pub calories: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
    pub source: String,
    pub use_count: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AmountUnitDto {
    pub amount: f64,
    pub unit: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct Per100gDto {
    pub kcal: f64,
    pub protein_g: f64,
    pub carbs_g: f64,
    pub fat_g: f64,
}

/// Ket qua tra cuu ma vach (found=false khi khong tim thay).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct BarcodeProductDto {
    pub found: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    pub gtin: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brand: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity_text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quantity_grams: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub serving: Option<AmountUnitDto>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub per100g: Option<Per100gDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AdherenceRowDto {
    pub date_key: String,
    pub cycle_index: i64,
    pub logged: bool,
    pub meals: i64,
    pub planned: TotalsDto,
    pub actual: TotalsDto,
    pub calorie_delta_pct: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealTypeAdherenceDto {
    #[serde(rename = "type")]
    pub typ: String,
    pub label: String,
    pub planned: TotalsDto,
    pub actual: TotalsDto,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct AdherenceAveragesDto {
    pub planned: TotalsDto,
    pub actual: TotalsDto,
}

/// Ket qua danh gia muc do bam plan theo tuan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MealPlanAdherenceDto {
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
    pub averages: AdherenceAveragesDto,
    pub rows: Vec<AdherenceRowDto>,
    pub meal_types: Vec<MealTypeAdherenceDto>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct WeekWindowDto {
    pub week_index: i64,
    pub label: String,
    pub start: String,
    pub end: String,
    pub days: i64,
}

pub use crate::contract_research::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_response_uses_camel_case() {
        let dto = HealthResponse {
            ok: true,
            service: "pt-brain-api".into(),
            db: "up".into(),
            uptime_sec: 42,
            time: "2026-12-13T00:00:00.000Z".into(),
        };
        let v = serde_json::to_value(&dto).unwrap();
        assert_eq!(v["uptimeSec"], 42);
        assert_eq!(v["ok"], true);
    }

    #[test]
    fn user_profile_uses_camel_case() {
        let dto = UserProfile {
            height_cm: Some(180.0),
            health_conditions: vec!["hypertension".into()],
            ..Default::default()
        };
        let v = serde_json::to_value(&dto).unwrap();
        assert_eq!(v["heightCm"], 180.0);
        assert_eq!(v["healthConditions"][0], "hypertension");
    }
}

pub mod curriculum;
pub mod learning;
pub use curriculum::*;
pub use learning::*;

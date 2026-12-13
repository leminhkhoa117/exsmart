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

/// So do co the (subdocument cua BodyLog).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MeasurementsDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waist_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub neck_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hip_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chest_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arm_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thigh_cm: Option<f64>,
}

/// Chi so phai sinh da chot tai thoi diem ghi (snapshot).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ComputedDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bmi: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_fat_navy: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lean_mass_kg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmi: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ffmi_normalized: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bmr: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdee: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PhotoDto {
    pub filename: String,
    pub note: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uploaded_at: Option<String>,
}

/// Mot ban ghi theo doi co the cua mot ngay.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct BodyLogDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub date_key: String,
    pub weight_kg: f64,
    pub measurements: MeasurementsDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub body_fat_pct: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resting_hr: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sleep_hours: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub calories: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protein_g: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    pub photos: Vec<PhotoDto>,
    pub computed: ComputedDto,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct WarningDto {
    pub code: String,
    pub severity: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct TrendPoint {
    pub date_key: String,
    pub weight_kg: f64,
    pub ma7: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct WeeklyRateDto {
    pub recent_avg: f64,
    pub previous_avg: f64,
    pub weekly_rate_pct: f64,
    pub weekly_rate_kg: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct SummaryProfile {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub height_cm: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity_level: Option<String>,
}

/// Tong quan theo doi co the cho dashboard (GET /metrics/summary).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct MetricsSummaryDto {
    pub latest: Option<Box<BodyLogDto>>,
    pub previous: Option<Box<BodyLogDto>>,
    pub trend: Vec<TrendPoint>,
    pub rate: Option<WeeklyRateDto>,
    pub warnings: Vec<WarningDto>,
    pub count: i64,
    pub first_date: Option<String>,
    pub last_date: Option<String>,
    pub today_key: String,
    pub profile: SummaryProfile,
}

/// Mot muc lich su tinh toan.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct CalcHistoryItem {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    #[serde(rename = "type")]
    pub typ: String,
    #[ts(type = "unknown")]
    pub inputs: serde_json::Value,
    #[ts(type = "unknown")]
    pub outputs: serde_json::Value,
    pub date: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Mot bai tap trong thu vien.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ExerciseDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub slug: String,
    pub name_vi: String,
    pub name_en: String,
    pub primary_muscles: Vec<String>,
    pub secondary_muscles: Vec<String>,
    pub equipment: Vec<String>,
    pub category: String,
    pub is_compound: bool,
    pub instructions: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct RepRangeDto {
    pub min: i64,
    pub max: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgramExerciseDto {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_id: Option<String>,
    pub name: String,
    pub muscle_group: String,
    pub sets: i64,
    pub rep_range: RepRangeDto,
    pub target_rir: f64,
    pub rest_sec: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgramCardioDto {
    pub activity: String,
    pub duration_min: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_km: Option<f64>,
    pub intensity: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgramDayDto {
    pub name: String,
    pub exercises: Vec<ProgramExerciseDto>,
    pub cardio: Vec<ProgramCardioDto>,
}

/// Giao an tap luyen cua user.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgramDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub name: String,
    pub goal: String,
    pub days_per_week: i64,
    pub split: String,
    pub equipment: Vec<String>,
    pub days: Vec<ProgramDayDto>,
    pub status: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deload_every_weeks: Option<i64>,
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct VolumeStatusDto {
    pub muscle: String,
    pub sets: f64,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct VolumeTargetDto {
    pub min: f64,
    pub max: f64,
}

/// Volume cua giao an theo nhom co (GET /programs/:id/volume).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgramVolumeDto {
    #[ts(type = "Record<string, unknown>")]
    pub volume: serde_json::Map<String, serde_json::Value>,
    pub status: Vec<VolumeStatusDto>,
    pub target: VolumeTargetDto,
    pub total_sets: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct WorkoutSetDto {
    pub exercise: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exercise_id: Option<String>,
    pub muscle_group: String,
    pub weight_kg: f64,
    pub reps: i64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rir: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rpe: Option<f64>,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ComputedSessionDto {
    pub tonnage: f64,
    #[ts(type = "Record<string, unknown>")]
    pub sets_by_muscle: serde_json::Map<String, serde_json::Value>,
    #[ts(type = "Record<string, unknown>")]
    #[serde(rename = "estimated1RMs")]
    #[ts(rename = "estimated1RMs")]
    pub estimated_1rms: serde_json::Map<String, serde_json::Value>,
    pub calories: i64,
    pub met: f64,
    pub pace_min_per_km: f64,
}

/// Mot buoi tap da ghi.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct WorkoutDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub date: String,
    pub date_key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program_id: Option<String>,
    pub day_name: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub activity: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub distance_km: Option<f64>,
    pub intensity: String,
    pub calories_burned: i64,
    pub calories_source: String,
    pub sets: Vec<WorkoutSetDto>,
    pub computed: ComputedSessionDto,
    pub notes: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_min: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<String>,
}

/// Mot diem tien trinh 1RM theo thoi gian.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct ProgressionPointDto {
    pub date_key: String,
    #[serde(rename = "estimated1RM")]
    #[ts(rename = "estimated1RM")]
    pub estimated_1rm: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_weight_kg: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub best_reps: Option<f64>,
    pub tonnage: f64,
}

/// Mot lan danh gia giao an da luu (noi dung AI se co o S6).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema, TS)]
#[ts(rename_all = "camelCase")]
#[serde(rename_all = "camelCase")]
pub struct PlanEvaluationDto {
    #[serde(rename = "_id")]
    pub id: String,
    pub user_id: String,
    pub program_id: String,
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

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

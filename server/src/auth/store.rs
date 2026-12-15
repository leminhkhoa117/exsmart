use bson::{DateTime, Document};
use mongodb::{
    bson::{self, oid::ObjectId},
    Collection, Database,
};
use serde::{Deserialize, Deserializer, Serialize};

use crate::contract::{AuthUser, UserProfile};

fn de_opt_f64<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: Deserializer<'de>,
{
    let v = Option::<bson::Bson>::deserialize(deserializer)?;
    Ok(v.and_then(|b| crate::db::bson_to_f64(&b)))
}

fn default_activity() -> String {
    "moderate".to_string()
}

/// Profile luu trong Mongo (birthDate la BSON Date nhu Mongoose cu).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfileDoc {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sex: Option<String>,
    #[serde(rename = "birthDate", default, skip_serializing_if = "Option::is_none")]
    pub birth_date: Option<DateTime>,
    #[serde(
        rename = "heightCm",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub height_cm: Option<f64>,
    #[serde(
        rename = "weightKg",
        default,
        deserialize_with = "de_opt_f64",
        skip_serializing_if = "Option::is_none"
    )]
    pub weight_kg: Option<f64>,
    #[serde(rename = "activityLevel", default = "default_activity")]
    pub activity_level: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experience: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub units: Option<String>,
    #[serde(rename = "healthConditions", default)]
    pub health_conditions: Vec<String>,
    #[serde(rename = "conditionNotes", default)]
    pub condition_notes: String,
}

impl Default for ProfileDoc {
    fn default() -> Self {
        ProfileDoc {
            sex: None,
            birth_date: None,
            height_cm: None,
            weight_kg: None,
            activity_level: default_activity(),
            goal: None,
            experience: None,
            units: None,
            health_conditions: Vec::new(),
            condition_notes: String::new(),
        }
    }
}

impl ProfileDoc {
    pub fn to_contract(&self) -> UserProfile {
        UserProfile {
            sex: self.sex.clone(),
            birth_date: self.birth_date.as_ref().map(fmt_dt),
            height_cm: self.height_cm,
            weight_kg: self.weight_kg,
            activity_level: if self.activity_level.is_empty() {
                None
            } else {
                Some(self.activity_level.clone())
            },
            goal: self.goal.clone(),
            experience: self.experience.clone(),
            units: self.units.clone(),
            health_conditions: self.health_conditions.clone(),
            condition_notes: self.condition_notes.clone(),
        }
    }
}

/// Document users trong Mongo (giu nguyen hinh dang du lieu cu theo D1).
/// Cac field nhay cam (hash/token) chi doc o cac query can thiet trong service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UserDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub email: String,
    #[serde(
        rename = "passwordHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub password_hash: Option<String>,
    #[serde(rename = "hasPassword", default)]
    pub has_password: bool,
    #[serde(rename = "googleId", default, skip_serializing_if = "Option::is_none")]
    pub google_id: Option<String>,
    #[serde(rename = "googleLinked", default)]
    pub google_linked: bool,
    #[serde(rename = "emailVerified", default)]
    pub email_verified: bool,
    #[serde(rename = "avatarUrl", default, skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    pub name: String,
    #[serde(default)]
    pub profile: ProfileDoc,
    #[serde(rename = "onboardingRequired", default)]
    pub onboarding_required: bool,
    #[serde(
        rename = "passwordChangedAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub password_changed_at: Option<DateTime>,
    #[serde(rename = "failedLoginAttempts", default)]
    pub failed_login_attempts: i64,
    #[serde(
        rename = "lockedUntil",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub locked_until: Option<DateTime>,
    #[serde(
        rename = "passwordResetTokenHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub password_reset_token_hash: Option<String>,
    #[serde(
        rename = "passwordResetExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub password_reset_expires_at: Option<DateTime>,
    #[serde(
        rename = "refreshTokenHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub refresh_token_hash: Option<String>,
    #[serde(
        rename = "refreshTokenExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub refresh_token_expires_at: Option<DateTime>,
    #[serde(
        rename = "prevRefreshTokenHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prev_refresh_token_hash: Option<String>,
    #[serde(
        rename = "prevRefreshTokenExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prev_refresh_token_expires_at: Option<DateTime>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionDoc {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    #[serde(rename = "userId")]
    pub user_id: ObjectId,
    #[serde(rename = "tokenHash")]
    pub token_hash: String,
    #[serde(
        rename = "prevTokenHash",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prev_token_hash: Option<String>,
    #[serde(
        rename = "prevTokenExpiresAt",
        default,
        skip_serializing_if = "Option::is_none"
    )]
    pub prev_token_expires_at: Option<DateTime>,
    #[serde(rename = "expiresAt")]
    pub expires_at: DateTime,
    pub remember: bool,
    #[serde(rename = "authVersion", default)]
    pub auth_version: i64,
    #[serde(rename = "userAgent", default)]
    pub user_agent: String,
    #[serde(default)]
    pub ip: String,
    #[serde(rename = "lastUsedAt", default)]
    pub last_used_at: Option<DateTime>,
    #[serde(rename = "createdAt", default, skip_serializing_if = "Option::is_none")]
    pub created_at: Option<DateTime>,
    #[serde(rename = "updatedAt", default, skip_serializing_if = "Option::is_none")]
    pub updated_at: Option<DateTime>,
}

pub fn now_dt() -> DateTime {
    DateTime::now()
}

pub fn fmt_dt(dt: &DateTime) -> String {
    match chrono::DateTime::from_timestamp_millis(dt.timestamp_millis()) {
        Some(c) => c.format("%Y-%m-%dT%H:%M:%S%.3fZ").to_string(),
        None => String::new(),
    }
}

/// Tuoi theo UTC nhu User.age() cu.
pub fn age_of(user: &UserDoc) -> Option<i32> {
    let birth_dt = user.profile.birth_date?;
    let birth = chrono::DateTime::from_timestamp_millis(birth_dt.timestamp_millis())?;
    let birth_date = birth.date_naive();
    let today = chrono::Utc::now().date_naive();
    let mut years = today.year() - birth_date.year();
    use chrono::Datelike;
    let _ = birth_date.year();
    if (today.month(), today.day()) < (birth_date.month(), birth_date.day()) {
        years -= 1;
    }
    Some(years)
}

/// Ban ghi user an toan de tra client (tuong duong toSafeJSON cu): khong hash/token.
pub fn user_to_dto(user: &UserDoc) -> AuthUser {
    AuthUser {
        id: user.id.to_hex(),
        email: user.email.clone(),
        has_password: user.has_password || user.password_hash.is_some(),
        google_linked: user.google_linked,
        email_verified: user.email_verified,
        avatar_url: user.avatar_url.clone(),
        name: user.name.clone(),
        profile: user.profile.to_contract(),
        onboarding_required: user.onboarding_required,
        created_at: user.created_at.as_ref().map(fmt_dt),
        updated_at: user.updated_at.as_ref().map(fmt_dt),
    }
}

pub fn users_coll(db: &Database) -> Collection<UserDoc> {
    db.collection::<UserDoc>("users")
}

pub fn sessions_coll(db: &Database) -> Collection<SessionDoc> {
    db.collection::<SessionDoc>("sessions")
}

pub fn doc_coll(db: &Database, name: &str) -> Collection<Document> {
    db.collection::<Document>(name)
}

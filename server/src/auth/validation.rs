use chrono::{Datelike, NaiveDate};
use serde::Deserialize;

use crate::{contract::ErrorDetail, error::AppError};

use super::password::password_problems;

fn detail(path: &str, message: impl Into<String>) -> ErrorDetail {
    ErrorDetail {
        path: path.to_string(),
        message: message.into(),
    }
}

fn to_validation(details: Vec<ErrorDetail>) -> AppError {
    AppError::validation(details)
}

pub fn normalize_email(raw: &str) -> Result<String, Vec<ErrorDetail>> {
    let email = raw.trim().to_lowercase();
    let valid = {
        let parts: Vec<&str> = email.split('@').collect();
        parts.len() == 2
            && !parts[0].is_empty()
            && parts[0].len() <= 64
            && parts[1].contains('.')
            && !parts[1].starts_with('.')
            && !parts[1].ends_with('.')
            && !email.chars().any(|c| c.is_whitespace())
            && email.len() >= 5
    };
    if valid {
        Ok(email)
    } else {
        Err(vec![detail("email", "Email không hợp lệ")])
    }
}

fn check_password_len(value: &str, path: &str, details: &mut Vec<ErrorDetail>) {
    if value.is_empty() {
        details.push(detail(path, "Vui lòng nhập mật khẩu mới"));
    }
    if value.chars().count() > 100 {
        details.push(detail(path, "Mật khẩu tối đa 100 ký tự"));
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub name: String,
    #[serde(default)]
    pub remember: Option<bool>,
}

pub struct ValidatedRegister {
    pub email: String,
    pub password: String,
    pub name: String,
    pub remember: bool,
}

pub fn validate_register(req: RegisterRequest) -> Result<ValidatedRegister, AppError> {
    let mut details = Vec::new();
    let email = match normalize_email(&req.email) {
        Ok(e) => e,
        Err(mut d) => {
            details.append(&mut d);
            req.email.trim().to_lowercase()
        }
    };
    let name = req.name.trim().to_string();
    if name.chars().count() < 2 {
        details.push(detail("name", "Tên tối thiểu 2 ký tự"));
    }
    if name.chars().count() > 80 {
        details.push(detail("name", "Tên tối đa 80 ký tự"));
    }
    check_password_len(&req.password, "password", &mut details);
    for m in password_problems(&req.password, &email, &name) {
        details.push(detail("password", m));
    }
    if details.is_empty() {
        Ok(ValidatedRegister {
            email,
            password: req.password,
            name,
            remember: req.remember.unwrap_or(true),
        })
    } else {
        Err(to_validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
    #[serde(default)]
    pub remember: Option<bool>,
}

pub struct ValidatedLogin {
    pub email: String,
    pub password: String,
    pub remember: bool,
}

pub fn validate_login(req: LoginRequest) -> Result<ValidatedLogin, AppError> {
    let mut details = Vec::new();
    let email = match normalize_email(&req.email) {
        Ok(e) => e,
        Err(mut d) => {
            details.append(&mut d);
            req.email.trim().to_lowercase()
        }
    };
    if req.password.is_empty() {
        details.push(detail("password", "Vui lòng nhập mật khẩu"));
    }
    if req.password.chars().count() > 100 {
        details.push(detail("password", "Mật khẩu tối đa 100 ký tự"));
    }
    if details.is_empty() {
        Ok(ValidatedLogin {
            email,
            password: req.password,
            remember: req.remember.unwrap_or(true),
        })
    } else {
        Err(to_validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForgotPasswordRequest {
    pub email: String,
}

pub fn validate_forgot(req: ForgotPasswordRequest) -> Result<String, AppError> {
    normalize_email(&req.email).map_err(to_validation)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResetPasswordRequest {
    pub token: String,
    #[serde(rename = "newPassword")]
    pub new_password: String,
}

pub fn validate_reset(req: ResetPasswordRequest) -> Result<(String, String), AppError> {
    let mut details = Vec::new();
    let token = req.token.trim().to_string();
    if token.chars().count() < 20 || token.chars().count() > 200 {
        details.push(detail("token", "Token không hợp lệ"));
    }
    check_password_len(&req.new_password, "newPassword", &mut details);
    for m in password_problems(&req.new_password, "", "") {
        details.push(detail("newPassword", m));
    }
    if details.is_empty() {
        Ok((token, req.new_password))
    } else {
        Err(to_validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChangePasswordRequest {
    #[serde(rename = "currentPassword", default)]
    pub current_password: Option<String>,
    #[serde(rename = "newPassword")]
    pub new_password: String,
}

pub fn validate_change_password(
    req: ChangePasswordRequest,
) -> Result<(Option<String>, String), AppError> {
    let mut details = Vec::new();
    if let Some(cp) = &req.current_password {
        if cp.chars().count() > 100 {
            details.push(detail("currentPassword", "Mật khẩu tối đa 100 ký tự"));
        }
    }
    check_password_len(&req.new_password, "newPassword", &mut details);
    for m in password_problems(&req.new_password, "", "") {
        details.push(detail("newPassword", m));
    }
    if details.is_empty() {
        Ok((req.current_password, req.new_password))
    } else {
        Err(to_validation(details))
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DeleteAccountRequest {
    #[serde(default)]
    pub password: Option<String>,
}

pub fn validate_delete_account(req: DeleteAccountRequest) -> Result<Option<String>, AppError> {
    if let Some(pw) = &req.password {
        if pw.chars().count() > 100 {
            return Err(to_validation(vec![detail(
                "password",
                "Mật khẩu tối đa 100 ký tự",
            )]));
        }
    }
    Ok(req.password)
}

pub const HEALTH_CONDITION_KEYS: &[&str] = &[
    "herniated_disc",
    "low_back_pain",
    "neck_pain",
    "shoulder_pain",
    "knee_pain",
    "wrist_pain",
    "hypertension",
    "pregnancy",
    "other",
];

const ACTIVITY_LEVELS: &[&str] = &[
    "sedentary",
    "light",
    "moderate",
    "very_active",
    "extra_active",
];
const GOALS: &[&str] = &["cut", "maintain", "lean_bulk", "bulk"];
const EXPERIENCE: &[&str] = &["beginner", "intermediate", "advanced"];
const UNITS: &[&str] = &["metric", "imperial"];

pub fn age_from_birth_date(value: &str) -> Option<i64> {
    let birth = NaiveDate::parse_from_str(value, "%Y-%m-%d").ok()?;
    let today = chrono::Utc::now().date_naive();
    let mut years = (today.year() - birth.year()) as i64;
    if (today.month(), today.day()) < (birth.month(), birth.day()) {
        years -= 1;
    }
    Some(years)
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProfileUpdate {
    #[serde(default)]
    pub sex: Option<String>,
    #[serde(rename = "birthDate", default)]
    pub birth_date: Option<String>,
    #[serde(rename = "heightCm", default)]
    pub height_cm: Option<f64>,
    #[serde(rename = "weightKg", default)]
    pub weight_kg: Option<f64>,
    #[serde(rename = "activityLevel", default)]
    pub activity_level: Option<String>,
    #[serde(default)]
    pub goal: Option<String>,
    #[serde(default)]
    pub experience: Option<String>,
    #[serde(default)]
    pub units: Option<String>,
    #[serde(rename = "healthConditions", default)]
    pub health_conditions: Option<Vec<String>>,
    #[serde(rename = "conditionNotes", default)]
    pub condition_notes: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct UpdateMeRequest {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub profile: Option<ProfileUpdate>,
}

pub fn validate_update_me(
    req: UpdateMeRequest,
) -> Result<(Option<String>, Option<ProfileUpdate>), AppError> {
    let mut details = Vec::new();
    if req.name.is_none() && req.profile.is_none() {
        details.push(detail("", "Không có dữ liệu cần cập nhật"));
    }
    let name = req.name.map(|n| {
        let t = n.trim().to_string();
        if t.chars().count() < 2 {
            details.push(detail("name", "Tên tối thiểu 2 ký tự"));
        }
        if t.chars().count() > 80 {
            details.push(detail("name", "Tên tối đa 80 ký tự"));
        }
        t
    });
    if let Some(p) = &req.profile {
        if let Some(sex) = &p.sex {
            if sex != "male" && sex != "female" {
                details.push(detail("profile.sex", "Giới tính phải là male hoặc female"));
            }
        }
        if let Some(bd) = &p.birth_date {
            if !bd.is_empty() {
                if NaiveDate::parse_from_str(bd, "%Y-%m-%d").is_err() || bd.len() != 10 {
                    details.push(detail(
                        "profile.birthDate",
                        "Ngày sinh phải có dạng YYYY-MM-DD",
                    ));
                } else if let Some(age) = age_from_birth_date(bd) {
                    if !(14..=100).contains(&age) {
                        details.push(detail(
                            "profile.birthDate",
                            "Ngày sinh phải cho tuổi từ 14 đến 100",
                        ));
                    }
                }
            }
        }
        if let Some(h) = p.height_cm {
            if !(100.0..=250.0).contains(&h) {
                details.push(detail(
                    "profile.heightCm",
                    "Chiều cao phải từ 100 đến 250 cm",
                ));
            }
        }
        if let Some(w) = p.weight_kg {
            if !(20.0..=400.0).contains(&w) {
                details.push(detail("profile.weightKg", "Cân nặng phải từ 20 đến 400 kg"));
            }
        }
        if let Some(a) = &p.activity_level {
            if !ACTIVITY_LEVELS.contains(&a.as_str()) {
                details.push(detail("profile.activityLevel", "Mức vận động không hợp lệ"));
            }
        }
        if let Some(g) = &p.goal {
            if !GOALS.contains(&g.as_str()) {
                details.push(detail("profile.goal", "Mục tiêu không hợp lệ"));
            }
        }
        if let Some(e) = &p.experience {
            if !EXPERIENCE.contains(&e.as_str()) {
                details.push(detail(
                    "profile.experience",
                    "Mức độ kinh nghiệm không hợp lệ",
                ));
            }
        }
        if let Some(u) = &p.units {
            if !UNITS.contains(&u.as_str()) {
                details.push(detail("profile.units", "Đơn vị không hợp lệ"));
            }
        }
        if let Some(conds) = &p.health_conditions {
            if conds.len() > 10 {
                details.push(detail(
                    "profile.healthConditions",
                    "Tối đa 10 tình trạng sức khoẻ",
                ));
            }
            for c in conds {
                if !HEALTH_CONDITION_KEYS.contains(&c.as_str()) {
                    details.push(detail(
                        "profile.healthConditions",
                        format!("Tình trạng sức khoẻ không hợp lệ: {c}"),
                    ));
                }
            }
        }
        if let Some(notes) = &p.condition_notes {
            if notes.trim().chars().count() > 1000 {
                details.push(detail(
                    "profile.conditionNotes",
                    "Ghi chú tối đa 1000 ký tự",
                ));
            }
        }
    }
    if details.is_empty() {
        Ok((name, req.profile))
    } else {
        Err(to_validation(details))
    }
}

/// Extractor doc JSON body va gom loi parse thanh AppError::validation (envelope chuan).
/// Body rong duoc coi la {} de cac endpoint khong bat buoc body (vd DELETE /me) van chay.
pub struct JsonBody<T>(pub Result<T, AppError>);

impl<T, S> axum::extract::FromRequest<S> for JsonBody<T>
where
    T: serde::de::DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = AppError;

    async fn from_request(
        req: axum::extract::Request,
        _state: &S,
    ) -> Result<Self, Self::Rejection> {
        let bytes = axum::body::to_bytes(req.into_body(), 2 * 1024 * 1024)
            .await
            .map_err(|_| {
                AppError::validation(vec![ErrorDetail {
                    path: "body".to_string(),
                    message: "Dữ liệu gửi lên quá lớn".to_string(),
                }])
            })?;
        let slice: &[u8] = if bytes.is_empty() { b"{}" } else { &bytes };
        Ok(JsonBody(serde_json::from_slice(slice).map_err(|e| {
            AppError::validation(vec![ErrorDetail {
                path: "body".to_string(),
                message: format!("{e}"),
            }])
        })))
    }
}

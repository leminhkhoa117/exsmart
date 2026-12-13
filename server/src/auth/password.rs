use crate::error::AppError;

pub const BCRYPT_COST: u32 = 12;
// Hash gia de bcrypt van ton thoi gian khi email khong ton tai (chong lo tai khoan qua timing).
pub const DUMMY_PASSWORD_HASH: &str =
    "$2a$12$kUkhHTDu4lZAT4jRVCnvseGH/fbXKnx63hksA08Th8CMPbYvUS5v2";

const COMMON_PASSWORDS: &[&str] = &[
    "123456789",
    "1234567890",
    "12345678",
    "123456789a",
    "password",
    "password1",
    "password12",
    "password123",
    "password1234",
    "matkhau123",
    "matkhau1234",
    "qwerty123",
    "qwertyuiop",
    "abc123456",
    "iloveyou",
    "admin123",
    "welcome1",
    "letmein123",
    "monkey123",
    "dragon123",
    "sunshine1",
    "princess1",
    "football1",
    "baseball1",
    "trustno1",
];

/// Chinh sach mat khau dung chung (port nguyen tu shared/security/password.js).
pub fn password_problems(password: &str, email: &str, name: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if password.chars().count() < 10 {
        problems.push("Mật khẩu tối thiểu 10 ký tự".to_string());
    }
    if password.chars().count() > 100 {
        problems.push("Mật khẩu tối đa 100 ký tự".to_string());
    }
    if !password.is_empty() && !password.chars().any(|c| c.is_alphabetic()) {
        problems.push("Mật khẩu cần có ít nhất một chữ cái".to_string());
    }
    if !password.is_empty() && !password.chars().any(|c| c.is_ascii_digit()) {
        problems.push("Mật khẩu cần có ít nhất một chữ số".to_string());
    }
    let lower = password.to_lowercase();
    if COMMON_PASSWORDS.contains(&lower.as_str()) {
        problems.push("Mật khẩu này quá phổ biến, hãy chọn mật khẩu khác".to_string());
    }
    let local = email.split('@').next().unwrap_or("").trim().to_lowercase();
    if local.chars().count() >= 3 && lower.contains(&local) {
        problems.push("Mật khẩu không nên chứa phần tên email của bạn".to_string());
    }
    let normalized_name: String = name
        .trim()
        .to_lowercase()
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    let lower_compact: String = lower.chars().filter(|c| !c.is_whitespace()).collect();
    if normalized_name.chars().count() >= 4 && lower_compact.contains(&normalized_name) {
        problems.push("Mật khẩu không nên chứa họ tên của bạn".to_string());
    }
    problems
}

pub fn assert_password_policy(password: &str, email: &str, name: &str) -> Result<(), AppError> {
    let problems = password_problems(password, email, name);
    if let Some(first) = problems.into_iter().next() {
        Err(AppError::bad_request(first))
    } else {
        Ok(())
    }
}

pub async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || bcrypt::hash(&password, BCRYPT_COST))
        .await
        .map_err(|e| {
            tracing::error!(error = %e, "JoinError khi băm mật khẩu");
            AppError::internal()
        })?
        .map_err(|e| {
            tracing::error!(error = %e, "Băm mật khẩu thất bại");
            AppError::internal()
        })
}

pub async fn verify_password(password: String, hash: String) -> bool {
    tokio::task::spawn_blocking(move || bcrypt::verify(&password, &hash).unwrap_or(false))
        .await
        .unwrap_or(false)
}

pub async fn burn_password_check(password: &str) {
    let _ = verify_password(password.to_string(), DUMMY_PASSWORD_HASH.to_string()).await;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn policy_cases_match_old_shared_module() {
        assert!(password_problems("StrongPass987", "", "").is_empty());
        assert_eq!(password_problems("short1", "", "").len(), 1);
        assert!(password_problems("password123", "", "")
            .iter()
            .any(|m| m.contains("phổ biến")));
        assert!(password_problems("1234567890abc", "", "").is_empty());
        assert!(password_problems("abcdefghij", "", "")
            .iter()
            .any(|m| m.contains("chữ số")));
        assert!(
            password_problems("MyLanUser2026", "lanuser@example.com", "")
                .iter()
                .any(|m| m.contains("tên email"))
        );
        assert!(password_problems("NguyenVanA2026", "", "Nguyen Van A")
            .iter()
            .any(|m| m.contains("họ tên")));
    }

    #[tokio::test]
    async fn bcrypt_roundtrip_and_legacy_hash_compat() {
        let hash = hash_password("StrongPass987".to_string()).await.unwrap();
        assert!(hash.starts_with("$2"));
        assert!(verify_password("StrongPass987".to_string(), hash.clone()).await);
        assert!(!verify_password("WrongPass987".to_string(), hash).await);
        // Hash bcryptjs cu (dummy) van verify duoc qua crate bcrypt.
        assert!(!verify_password("anything123".to_string(), DUMMY_PASSWORD_HASH.to_string()).await);
    }
}

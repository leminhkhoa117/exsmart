use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::{json, Map, Value};

use crate::contract::ErrorDetail;

#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("{message}")]
    BadRequest {
        code: String,
        message: String,
        details: Option<Vec<ErrorDetail>>,
    },
    #[error("Dữ liệu không hợp lệ")]
    Validation { details: Vec<ErrorDetail> },
    #[error("{0}")]
    Unauthorized(String),
    #[error("{0}")]
    CsrfBlocked(String),
    #[error("{0}")]
    NotFound(String),
    #[error("{message}")]
    Conflict { code: String, message: String },
    #[error("{0}")]
    Upstream(String),
    #[error("{0}")]
    RateLimited(String),
    #[error("{status} {code}: {message}")]
    Coded {
        status: StatusCode,
        code: String,
        message: String,
        details: Option<Value>,
    },
    /// Loi 5xx khong co chu dich: message khong bao gio ra client (port tu errorHandler.js cu).
    #[error("Lỗi máy chủ nội bộ")]
    Internal,
}

impl AppError {
    pub fn bad_request(message: impl Into<String>) -> Self {
        AppError::BadRequest {
            code: "BAD_REQUEST".to_string(),
            message: message.into(),
            details: None,
        }
    }

    pub fn bad_request_with_details(message: impl Into<String>, details: Vec<ErrorDetail>) -> Self {
        AppError::BadRequest {
            code: "BAD_REQUEST".to_string(),
            message: message.into(),
            details: Some(details),
        }
    }

    pub fn validation(details: Vec<ErrorDetail>) -> Self {
        AppError::Validation { details }
    }

    pub fn unauthorized() -> Self {
        AppError::Unauthorized("Chưa đăng nhập hoặc phiên đã hết hạn".to_string())
    }

    pub fn unauthorized_msg(message: impl Into<String>) -> Self {
        AppError::Unauthorized(message.into())
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        AppError::BadRequest {
            code: "FORBIDDEN".to_string(),
            message: message.into(),
            details: None,
        }
    }

    pub fn csrf_blocked() -> Self {
        AppError::CsrfBlocked("Nguồn yêu cầu không hợp lệ".to_string())
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        AppError::NotFound(message.into())
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        AppError::Conflict {
            code: "CONFLICT".to_string(),
            message: message.into(),
        }
    }

    pub fn duplicate_key(fields: &[&str]) -> Self {
        let message = if fields.is_empty() {
            "Dữ liệu đã tồn tại".to_string()
        } else {
            format!("Dữ liệu đã tồn tại ({})", fields.join(", "))
        };
        AppError::Conflict {
            code: "DUPLICATE_KEY".to_string(),
            message,
        }
    }

    pub fn upstream(message: impl Into<String>) -> Self {
        AppError::Upstream(message.into())
    }

    pub fn rate_limited(message: impl Into<String>) -> Self {
        AppError::RateLimited(message.into())
    }

    pub fn coded(status: StatusCode, code: impl Into<String>, message: impl Into<String>) -> Self {
        AppError::Coded {
            status,
            code: code.into(),
            message: message.into(),
            details: None,
        }
    }

    pub fn coded_with_details(
        status: StatusCode,
        code: impl Into<String>,
        message: impl Into<String>,
        details: Value,
    ) -> Self {
        AppError::Coded {
            status,
            code: code.into(),
            message: message.into(),
            details: Some(details),
        }
    }

    pub fn internal() -> Self {
        AppError::Internal
    }

    pub fn status(&self) -> StatusCode {
        match self {
            AppError::BadRequest { code, .. } if code == "FORBIDDEN" => StatusCode::FORBIDDEN,
            AppError::BadRequest { .. } | AppError::Validation { .. } => StatusCode::BAD_REQUEST,
            AppError::Unauthorized(_) => StatusCode::UNAUTHORIZED,
            AppError::CsrfBlocked(_) => StatusCode::FORBIDDEN,
            AppError::NotFound(_) => StatusCode::NOT_FOUND,
            AppError::Conflict { .. } => StatusCode::CONFLICT,
            AppError::Upstream(_) => StatusCode::BAD_GATEWAY,
            AppError::RateLimited(_) => StatusCode::TOO_MANY_REQUESTS,
            AppError::Coded { status, .. } => *status,
            AppError::Internal => StatusCode::INTERNAL_SERVER_ERROR,
        }
    }

    pub fn code(&self) -> &str {
        match self {
            AppError::BadRequest { code, .. } => code,
            AppError::Validation { .. } => "VALIDATION_ERROR",
            AppError::Unauthorized(_) => "UNAUTHORIZED",
            AppError::CsrfBlocked(_) => "CSRF_BLOCKED",
            AppError::NotFound(_) => "NOT_FOUND",
            AppError::Conflict { code, .. } => code,
            AppError::Upstream(_) => "UPSTREAM_UNAVAILABLE",
            AppError::RateLimited(_) => "RATE_LIMITED",
            AppError::Coded { code, .. } => code,
            AppError::Internal => "INTERNAL_ERROR",
        }
    }

    pub fn message(&self) -> String {
        match self {
            AppError::BadRequest { message, .. } => message.clone(),
            AppError::Validation { .. } => "Dữ liệu không hợp lệ".to_string(),
            AppError::Unauthorized(m)
            | AppError::CsrfBlocked(m)
            | AppError::NotFound(m)
            | AppError::Upstream(m)
            | AppError::RateLimited(m) => m.clone(),
            AppError::Coded { message, .. } => message.clone(),
            AppError::Conflict { message, .. } => message.clone(),
            AppError::Internal => "Lỗi máy chủ, vui lòng thử lại sau.".to_string(),
        }
    }

    pub fn details(&self) -> Option<&Vec<ErrorDetail>> {
        match self {
            AppError::BadRequest { details, .. } => details.as_ref(),
            AppError::Validation { details } => Some(details),
            _ => None,
        }
    }
}

impl From<serde_json::Error> for AppError {
    fn from(err: serde_json::Error) -> Self {
        tracing::error!(error = %err, "Serialize JSON that bai");
        AppError::Internal
    }
}

impl From<mongodb::error::Error> for AppError {
    fn from(err: mongodb::error::Error) -> Self {
        let is_duplicate = format!("{err}").contains("E11000");
        if is_duplicate {
            AppError::duplicate_key(&[])
        } else {
            tracing::error!(error = %err, "Loi MongoDB");
            AppError::Internal
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let mut error_obj = Map::new();
        error_obj.insert("code".to_string(), Value::String(self.code().to_string()));
        error_obj.insert("message".to_string(), Value::String(self.message()));
        if let Some(details) = self.details() {
            if let Ok(v) = serde_json::to_value(details) {
                error_obj.insert("details".to_string(), v);
            }
        }
        if let AppError::Coded {
            details: Some(v), ..
        } = &self
        {
            error_obj.insert("details".to_string(), v.clone());
        }
        let body = json!({ "error": Value::Object(error_obj) });
        (self.status(), Json(body)).into_response()
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_and_statuses_match_old_api() {
        assert_eq!(AppError::validation(vec![]).code(), "VALIDATION_ERROR");
        assert_eq!(
            AppError::validation(vec![]).status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(AppError::unauthorized().status(), StatusCode::UNAUTHORIZED);
        assert_eq!(AppError::csrf_blocked().code(), "CSRF_BLOCKED");
        assert_eq!(AppError::duplicate_key(&["email"]).code(), "DUPLICATE_KEY");
        assert_eq!(
            AppError::duplicate_key(&["email"]).status(),
            StatusCode::CONFLICT
        );
        assert_eq!(
            AppError::internal().message(),
            "Lỗi máy chủ, vui lòng thử lại sau."
        );
    }
}

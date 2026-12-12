//! Single JSON error shape with real HTTP status codes (TECH.md: no `200 + ok:false`).

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use utoipa::ToSchema;

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorBody {
    pub error: ErrorDetail,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct ErrorDetail {
    /// Stable machine-readable code, snake_case.
    pub code: String,
    /// Human-readable message in Russian, safe to show to users.
    pub message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(value_type = Option<Object>)]
    pub details: Option<serde_json::Value>,
}

#[derive(Debug, thiserror::Error)]
pub enum ApiError {
    #[error("unauthenticated")]
    Unauthenticated,
    #[error("invalid credentials")]
    InvalidCredentials,
    #[error("signup disabled")]
    SignupDisabled,
    #[error("email taken")]
    EmailTaken,
    #[error("not found")]
    NotFound,
    #[error("validation: {field}: {message}")]
    Validation {
        field: &'static str,
        message: String,
    },
    #[error("the product URL cannot be sent for recrawling")]
    RecrawlPageBlocked(Box<guru_domain::webmaster_audit::PageResult>),
    #[error("precondition required")]
    PreconditionRequired,
    #[error("busy")]
    Busy(&'static str),
    #[error("version conflict")]
    Conflict(serde_json::Value),
    /// A Yandex source refused or failed (docs/integrations/yandex.md); `code` is the legacy code the UI explains.
    #[error("yandex: {code}")]
    Yandex {
        status: StatusCode,
        code: &'static str,
        retry_after: Option<u64>,
    },
    #[error(transparent)]
    Database(#[from] sqlx::Error),
    #[error("internal: {0}")]
    Internal(String),
}

impl ApiError {
    pub fn validation(field: &'static str, message: impl Into<String>) -> Self {
        ApiError::Validation {
            field,
            message: message.into(),
        }
    }

    fn parts(&self) -> (StatusCode, &'static str, String, Option<serde_json::Value>) {
        match self {
            ApiError::Unauthenticated => (
                StatusCode::UNAUTHORIZED,
                "unauthenticated",
                "Требуется вход в систему.".into(),
                None,
            ),
            ApiError::InvalidCredentials => (
                StatusCode::UNAUTHORIZED,
                "invalid_credentials",
                "Неверный email или пароль.".into(),
                None,
            ),
            ApiError::SignupDisabled => (
                StatusCode::FORBIDDEN,
                "signup_disabled",
                "Регистрация отключена. Обратитесь к администратору.".into(),
                None,
            ),
            ApiError::EmailTaken => (
                StatusCode::CONFLICT,
                "email_taken",
                "Пользователь с таким email уже существует.".into(),
                None,
            ),
            ApiError::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Не найдено.".into(),
                None,
            ),
            ApiError::Validation { field, message } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation_failed",
                message.clone(),
                Some(serde_json::json!({ "field": field })),
            ),
            ApiError::RecrawlPageBlocked(page) => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "recrawl_page_blocked",
                "Страница недоступна для переобхода.".into(),
                Some(serde_json::json!({ "page": page })),
            ),
            ApiError::PreconditionRequired => (
                StatusCode::PRECONDITION_REQUIRED,
                "precondition_required",
                "Нужен заголовок If-Match с текущей версией.".into(),
                None,
            ),
            ApiError::Busy(message) => (
                StatusCode::TOO_MANY_REQUESTS,
                "busy",
                (*message).into(),
                None,
            ),
            ApiError::Conflict(current) => (
                StatusCode::CONFLICT,
                "version_conflict",
                "Данные изменились в другом окне. Обновите страницу и повторите.".into(),
                Some(serde_json::json!({ "current": current })),
            ),
            ApiError::Yandex {
                status,
                code,
                retry_after,
            } => (
                *status,
                code,
                "Яндекс не подтвердил действие. Подробности в карточке источника.".into(),
                retry_after.map(|s| serde_json::json!({ "retry_after": s })),
            ),
            ApiError::Database(_) | ApiError::Internal(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal",
                "Внутренняя ошибка сервера.".into(),
                None,
            ),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        if matches!(self, ApiError::Database(_) | ApiError::Internal(_)) {
            tracing::error!(error = %self, "request failed");
        }
        let (status, code, message, details) = self.parts();
        (
            status,
            Json(ErrorBody {
                error: ErrorDetail {
                    code: code.into(),
                    message,
                    details,
                },
            }),
        )
            .into_response()
    }
}

pub type ApiResult<T> = Result<T, ApiError>;

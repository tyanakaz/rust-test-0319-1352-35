use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde_json::json;

use domain::error::DomainError;

pub struct AppError(DomainError);

impl From<DomainError> for AppError {
    fn from(err: DomainError) -> Self {
        Self(err)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self.0 {
            DomainError::NotFound(msg) => (StatusCode::NOT_FOUND, "not_found", msg.clone()),
            DomainError::InvalidTitle(msg) => {
                (StatusCode::BAD_REQUEST, "invalid_title", msg.clone())
            }
            DomainError::InvalidStatusTransition { from, to } => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "invalid_status_transition",
                format!("無効なステータス遷移: {:?} → {:?}", from, to),
            ),
            DomainError::InvalidStatus(msg) => (
                StatusCode::BAD_REQUEST,
                "invalid_status",
                format!("無効なステータス値: {}", msg),
            ),
            DomainError::InfrastructureError(_) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                "internal_error",
                "内部エラーが発生しました".to_string(),
            ),
        };

        let body = json!({
            "error": message,
            "code": code,
        });

        (status, Json(body)).into_response()
    }
}

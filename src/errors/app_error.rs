use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum AppError {
    #[error("Session not found: {0}")]
    SessionNotFound(String),

    #[error("Session expired: {0}")]
    SessionExpired(String),

    #[error("Invalid image: {0}")]
    InvalidImage(String),

    #[error("Verification failed: {0}")]
    VerificationFailed(String),

    #[error("Unauthorized: {0}")]
    Unauthorized(String),

    #[error("Internal error: {0}")]
    Internal(#[from] anyhow::Error),

    #[error("Image processing error: {0}")]
    ImageProcessing(String),

    #[error("Face detection failed: {0}")]
    FaceDetection(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, error_message) = match self {
            AppError::SessionNotFound(_) => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::SessionExpired(_) => (StatusCode::GONE, self.to_string()),
            AppError::InvalidImage(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::VerificationFailed(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::Unauthorized(_) => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::ImageProcessing(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::FaceDetection(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::Internal(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "Internal server error".to_string())
            }
        };

        let body = Json(json!({
            "error": error_message
        }));

        (status, body).into_response()
    }
}


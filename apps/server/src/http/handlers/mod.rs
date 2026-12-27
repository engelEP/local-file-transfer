use axum::http::StatusCode;

use super::error::ApiError;
use crate::error::AppError;

pub mod events;
pub mod files;
pub mod session;

pub async fn not_found() -> ApiError {
    AppError::NotFound.into()
}

/// Without this, Axum would answer HEAD by running the download and recording it.
pub async fn method_not_allowed() -> StatusCode {
    StatusCode::METHOD_NOT_ALLOWED
}

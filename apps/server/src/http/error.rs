use axum::{
    Json,
    extract::rejection::{JsonRejection, PathRejection, QueryRejection},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;

use crate::error::AppError;

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub enum ErrorCode {
    Unauthorized,
    InvalidPin,
    TooManyAttempts,
    ForbiddenOrigin,
    InvalidRequest,
    LengthRequired,
    FileTooLarge,
    DuplicateTransfer,
    NotFound,
    Interrupted,
    StorageFull,
    Internal,
}

#[derive(Debug, Serialize)]
#[cfg_attr(test, derive(ts_rs::TS), ts(export))]
pub struct ErrorBody {
    pub code: ErrorCode,
    pub message: String,
}

/// The only place where an application error becomes a response.
#[derive(Debug)]
pub struct ApiError(AppError);

impl<E: Into<AppError>> From<E> for ApiError {
    fn from(error: E) -> Self {
        Self(error.into())
    }
}

macro_rules! invalid_request_from {
    ($($rejection:ty),+) => {$(
        impl From<$rejection> for AppError {
            fn from(rejection: $rejection) -> Self {
                Self::InvalidRequest(rejection.body_text())
            }
        }
    )+};
}
invalid_request_from!(JsonRejection, PathRejection, QueryRejection);

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = match &self.0 {
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, ErrorCode::Unauthorized),
            AppError::InvalidPin => (StatusCode::UNAUTHORIZED, ErrorCode::InvalidPin),
            AppError::TooManyAttempts => (StatusCode::TOO_MANY_REQUESTS, ErrorCode::TooManyAttempts),
            AppError::ForbiddenOrigin => (StatusCode::FORBIDDEN, ErrorCode::ForbiddenOrigin),
            AppError::InvalidRequest(_) => (StatusCode::BAD_REQUEST, ErrorCode::InvalidRequest),
            AppError::LengthRequired => (StatusCode::LENGTH_REQUIRED, ErrorCode::LengthRequired),
            AppError::FileTooLarge { .. } => (StatusCode::PAYLOAD_TOO_LARGE, ErrorCode::FileTooLarge),
            AppError::DuplicateTransfer => (StatusCode::CONFLICT, ErrorCode::DuplicateTransfer),
            AppError::NotFound => (StatusCode::NOT_FOUND, ErrorCode::NotFound),
            AppError::Interrupted => (StatusCode::BAD_REQUEST, ErrorCode::Interrupted),
            AppError::StorageFull => (StatusCode::INSUFFICIENT_STORAGE, ErrorCode::StorageFull),
            AppError::Io(source) => {
                tracing::error!(error = %source, "unexpected I/O error");
                (StatusCode::INTERNAL_SERVER_ERROR, ErrorCode::Internal)
            }
        };
        let body = ErrorBody {
            code,
            message: self.0.to_string(),
        };
        (status, Json(body)).into_response()
    }
}

use std::io;

use thiserror::Error;

use crate::domain::transfer::FailureReason;

/// Every expected application failure, without HTTP details.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("authentication required")]
    Unauthorized,
    #[error("the PIN is incorrect")]
    InvalidPin,
    #[error("too many failed attempts, try again later")]
    TooManyAttempts,
    #[error("the request origin is not allowed")]
    ForbiddenOrigin,
    #[error("invalid request: {0}")]
    InvalidRequest(String),
    #[error("a Content-Length header is required")]
    LengthRequired,
    #[error("the file exceeds the limit of {limit_bytes} bytes")]
    FileTooLarge { limit_bytes: u64 },
    #[error("the transfer id was already used")]
    DuplicateTransfer,
    #[error("resource not found")]
    NotFound,
    #[error("the transfer was interrupted")]
    Interrupted,
    #[error("there is not enough disk space")]
    StorageFull,
    #[error("internal error")]
    Io(#[source] io::Error),
}

impl From<io::Error> for AppError {
    fn from(error: io::Error) -> Self {
        match error.kind() {
            io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => Self::StorageFull,
            _ => Self::Io(error),
        }
    }
}

impl AppError {
    /// Reason shown to the user when this error ends a transfer.
    pub fn failure_reason(&self) -> FailureReason {
        match self {
            Self::Interrupted => FailureReason::Interrupted,
            Self::StorageFull => FailureReason::StorageFull,
            _ => FailureReason::Internal,
        }
    }
}

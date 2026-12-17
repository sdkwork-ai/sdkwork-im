//! Typed, closed error set for the IM Cloud service.
//!
//! The service never leaks storage error details to callers. The route layer
//! maps [`CloudErrorKind`] onto the canonical SDKWork RFC 9457 problem kinds.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloudErrorKind {
    BadRequest,
    Unauthorized,
    Forbidden,
    NotFound,
    Conflict,
    Unavailable,
    Internal,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CloudError {
    kind: CloudErrorKind,
    message: String,
}

impl CloudError {
    pub fn new(kind: CloudErrorKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }

    pub fn bad_request(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::BadRequest, message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::Unauthorized, message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::Forbidden, message)
    }

    pub fn not_found(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::NotFound, message)
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::Conflict, message)
    }

    pub fn unavailable(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::Unavailable, message)
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(CloudErrorKind::Internal, message)
    }

    pub fn kind(&self) -> CloudErrorKind {
        self.kind
    }

    pub fn message(&self) -> &str {
        self.message.as_str()
    }
}

impl fmt::Display for CloudError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.kind, self.message)
    }
}

impl std::error::Error for CloudError {}

impl From<postgres::Error> for CloudError {
    fn from(error: postgres::Error) -> Self {
        if let Some(db_error) = error.as_db_error() {
            let code = db_error.code().code();
            if code == "23505" {
                return CloudError::conflict("resource already exists");
            }
            if code == "23503" || code == "23514" || code == "22P02" || code == "22001" {
                return CloudError::bad_request("request violates a storage constraint");
            }
        }
        CloudError::internal(format!("storage operation failed: {error}"))
    }
}

impl From<r2d2::Error> for CloudError {
    fn from(error: r2d2::Error) -> Self {
        CloudError::unavailable(format!("database pool is unavailable: {error}"))
    }
}

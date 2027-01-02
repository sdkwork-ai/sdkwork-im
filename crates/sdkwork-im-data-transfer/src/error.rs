use thiserror::Error;

/// Errors surfaced by the generic data transfer runtime.
///
/// Every variant maps to a stable machine-readable code so HTTP, CCP, and SDK
/// boundaries never have to parse human readable messages.
#[derive(Debug, Error)]
pub enum DataTransferError {
    #[error("data channel not found")]
    ChannelNotFound,
    #[error("data channel already exists")]
    ChannelAlreadyExists,
    #[error("data channel access denied")]
    AccessDenied,
    #[error("data channel mode does not allow this operation: {0}")]
    InvalidChannelMode(&'static str),
    #[error("data member not found")]
    MemberNotFound,
    #[error("data member already exists")]
    MemberAlreadyExists,
    #[error("invalid data transfer request: {0}")]
    InvalidRequest(String),
    #[error("data payload too large: max={max} bytes actual={actual} bytes")]
    PayloadTooLarge { max: usize, actual: usize },
    #[error("data publish rate limit exceeded; retry after {retry_after_ms} ms")]
    RateLimited { retry_after_ms: u64 },
    #[error("data channel capacity exceeded: {0}")]
    CapacityExceeded(&'static str),
    #[error("data transfer link not found")]
    LinkNotFound,
    #[error("data fragment reassembly failed: {0}")]
    FragmentError(String),
    #[error("data transfer internal error: {0}")]
    Internal(String),
}

impl DataTransferError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::ChannelNotFound => "data_channel_not_found",
            Self::ChannelAlreadyExists => "data_channel_already_exists",
            Self::AccessDenied => "data_channel_access_denied",
            Self::InvalidChannelMode(_) => "data_channel_mode_invalid",
            Self::MemberNotFound => "data_member_not_found",
            Self::MemberAlreadyExists => "data_member_already_exists",
            Self::InvalidRequest(_) => "data_request_invalid",
            Self::PayloadTooLarge { .. } => "data_payload_too_large",
            Self::RateLimited { .. } => "data_rate_limited",
            Self::CapacityExceeded(_) => "data_capacity_exceeded",
            Self::LinkNotFound => "data_link_not_found",
            Self::FragmentError(_) => "data_fragment_invalid",
            Self::Internal(_) => "data_internal_error",
        }
    }

    pub fn retry_after_ms(&self) -> Option<u64> {
        match self {
            Self::RateLimited { retry_after_ms } => Some(*retry_after_ms),
            _ => None,
        }
    }
}

pub type DataTransferResult<T> = Result<T, DataTransferError>;

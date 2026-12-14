use thiserror::Error;

#[derive(Debug, Error)]
pub enum RecordError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("invariant violated: {0}")]
    InvariantViolation(String),
    #[error("invalid identifier: {0}")]
    InvalidId(String),
    #[error("not found")]
    NotFound,
    #[error("conflict: {0}")]
    Conflict(String),
    #[error("unauthorized")]
    Unauthorized,
    #[error("Invalid Record Type: {0}")]
    InvalidRecordType(String),
    #[error("Invalid Principal")]
    InvalidPrincipal,
    #[error("Rule Violation")]
    RuleViolation(String),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("command error: {0}")]
    Command(String),
    #[error("concurrency conflict: expected seq {expected}, found {found}")]
    Concurrency { expected: u64, found: u64 },
    #[error("store error: {0}")]
    Other(String),
}

impl RecordError {
    pub fn validation(msg: impl Into<String>) -> Self {
        Self::Validation(msg.into())
    }

    pub fn invariant(msg: impl Into<String>) -> Self {
        Self::InvariantViolation(msg.into())
    }

    pub fn invalid_id(msg: impl Into<String>) -> Self {
        Self::InvalidId(msg.into())
    }

    pub fn conflict(msg: impl Into<String>) -> Self {
        Self::Conflict(msg.into())
    }

    pub fn not_found() -> Self {
        Self::NotFound
    }
}

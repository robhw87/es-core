use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError {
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
    InvalidType(String),
    #[error("Invalid Principal")]
    InvalidPrincipal,
    #[error("Rule Violation")]
    RuleViolation(String),
    #[error("serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("command error: {0}")]
    Command(String),
    #[error("concurrency conflict: expected seq {expected}, found {actual}")]
    ConcurrencyConflict { expected: u64, actual: u64 },
    #[error("store error: {0}")]
    Other(String),
    #[error("Invalid Data Append: {0}")]
    InvalidAppend(String),
    #[error("Deserialize Failed: {0}")]
    Deserialize(String),
    #[error("Server Error: {0}")]
    Backend(String),
    #[error("Bus Publish Failed: {0}")]
    Publish(String),
    #[error("Bus Subscribe Error: {0}")]
    Subscribe(String),
}

use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrgError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("Utility Error")]
    RecordError(#[from] engine::EngineError),
    #[error("Version Is Not Defined")]
    UnknownVersion,
}

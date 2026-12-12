use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum EntityError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("Utility Error")]
    UtilityError(#[from] domain::utility::UtilityError),
    #[error("Utility Error")]
    RecordError(#[from] domain::records::RecordError),
}

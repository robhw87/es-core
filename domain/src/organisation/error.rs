use thiserror::Error;

#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum OrgsError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("Utility Error")]
    UtilityError(#[from] crate::utility::UtilityError),
    #[error("Utility Error")]
    RecordError(#[from] crate::records::RecordError),
    #[error("Version Is Not Defined")]
    UnknownVersion,
}

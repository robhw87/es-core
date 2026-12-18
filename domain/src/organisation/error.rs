use thiserror::Error;

#[derive(Debug, Error)]
pub enum OrgError {
    #[error("validation failed: {0}")]
    Validation(String),
    #[error("Utility Error")]
    RecordError(#[from] crate::records::RecordError),
    #[error("Version Is Not Defined")]
    UnknownVersion,
}

use adapters;
use domain;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error : {0}")]
    GeneralError(String),
    #[error("Config error: {0}")]
    ConfigError(#[from] adapters::config::ConfigError),
    #[error("Database Connection error: {0}")]
    DbError(#[from] adapters::db::DbError),
    #[error("Record Engine error: {0}")]
    RecordError(#[from] domain::records::RecordError),
}

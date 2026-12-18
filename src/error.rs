use adapters;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("Error : {0}")]
    GeneralError(String),
    #[error("Config error: {0}")]
    ConfigError(#[from] adapters::config::ConfigError),
    #[error("Database Connection error: {0}")]
    DbError(#[from] adapters::db::DbError),
    #[error("Engine error: {0}")]
    EngineError(#[from] engine::EngineError),
}

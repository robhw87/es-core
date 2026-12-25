use std::error;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum EngineError<T: std::error::Error> {
    #[error(transparent)]
    UserError(T),
    #[error("aggregate conflict")]
    AggregateConflict,
    #[error("{0}")]
    DatabaseConnectionError(Box<dyn error::Error + Send + Sync + 'static>),
    #[error("{0}")]
    DeserializationError(Box<dyn error::Error + Send + Sync + 'static>),
    #[error("{0}")]
    UnexpectedError(Box<dyn error::Error + Send + Sync + 'static>),
}

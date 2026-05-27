use thiserror::Error;

pub type Result<T> = std::result::Result<T, EngineError>;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("duplicate id: {0}")]
    DuplicateId(String),
    #[error("unknown node id: {0}")]
    UnknownNode(String),
    #[error("invalid case: {0}")]
    InvalidCase(String),
    #[error("solver failed: {0}")]
    SolverFailed(String),
    #[error("io error: {0}")]
    Io(String),
}

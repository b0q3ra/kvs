use thiserror::Error;

#[derive(Debug, Error)]
pub enum KVSError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Key not found")]
    KeyNotFound,
}

pub type Result<T> = std::result::Result<T, KVSError>;
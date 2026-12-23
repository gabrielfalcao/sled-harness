use std::fmt::Display;

use serde::{Deserialize, Serialize};
use thiserror::Error as ThisError;
#[derive(Debug, ThisError)]
pub enum Error {
    #[error("I/O Error {0}")]
    IOError(#[from] std::io::Error),
    #[error("I/O Error {0}")]
    IOCoreError(#[from] iocore::Error),

    #[error("Sled Error {0}")]
    SledError(#[from] sled::Error),

    #[error("Database Error {0}")]
    DatabaseError(String),

    #[error("Runtime Error {0}")]
    RuntimeError(String),
}

pub type Result<T> = std::result::Result<T, Error>;

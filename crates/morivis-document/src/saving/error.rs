//! Structured document saving errors.

use std::fmt;
use std::io;

use crate::validation::ValidationReport;

#[derive(Debug)]
pub enum DocumentSaveError {
    Io(io::Error),
    InvalidOptions(&'static str),
    FileTooLarge {
        limit: u64,
    },
    Serialization(serde_json::Error),
    Integrity(ValidationReport),

    /// The destination was replaced successfully, but synchronizing its
    /// parent directory failed. The new document is already committed.
    CommittedButDurabilityUncertain(io::Error),
}

pub type DocumentSaveResult<T> = Result<T, DocumentSaveError>;

impl fmt::Display for DocumentSaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Document I/O error: {error}"),
            Self::InvalidOptions(message) => {
                write!(f, "Invalid saving options: {message}")
            }
            Self::FileTooLarge { limit } => {
                write!(
                    f,
                    "Serialized document exceeds the maximum size of {limit} bytes"
                )
            }
            Self::Serialization(error) => {
                write!(f, "Document serialization failed: {error}")
            }
            Self::Integrity(report) => {
                write!(
                    f,
                    "Document integrity validation failed: {} issue(s)",
                    report.issue_count()
                )
            }
            Self::CommittedButDurabilityUncertain(error) => {
                write!(
                    f,
                    "Document was committed, but durability could not be confirmed: {error}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentSaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Serialization(error) => Some(error),
            Self::CommittedButDurabilityUncertain(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DocumentSaveError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

//! Structured autosave errors.

use std::fmt;
use std::io;

use super::info::DocumentAutosaveInfo;
use crate::saving::DocumentSaveError;

/// Errors produced by autosave snapshot operations.
#[derive(Debug)]
pub enum DocumentAutosaveError {
    Io(io::Error),
    InvalidOptions(&'static str),
    InvalidRecoveryDirectory,

    /// Serialization or persistence failed before the snapshot was committed.
    Save(Box<DocumentSaveError>),

    /// The snapshot was atomically published, but directory durability
    /// could not be confirmed. The snapshot already exists.
    CommittedButDurabilityUncertain {
        info: Box<DocumentAutosaveInfo>,
        source: io::Error,
    },
    /// The snapshot was published, but pruning older snapshots failed.
    /// The new snapshot is already available at the path stored in `info`.
    CommittedButRetentionFailed {
        info: Box<DocumentAutosaveInfo>,
        source: Box<DocumentAutosaveError>,
    },
}

pub type DocumentAutosaveResult<T> = Result<T, DocumentAutosaveError>;

impl fmt::Display for DocumentAutosaveError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Autosave I/O error: {error}"),
            Self::InvalidOptions(message) => {
                write!(f, "Invalid autosave options: {message}")
            }
            Self::InvalidRecoveryDirectory => {
                write!(f, "Recovery path is not a regular directory")
            }
            Self::Save(error) => {
                write!(f, "Autosave snapshot could not be saved: {error}")
            }
            Self::CommittedButDurabilityUncertain { source, .. } => {
                write!(
                    f,
                    "Autosave snapshot was committed, but durability is uncertain: {source}"
                )
            }
            Self::CommittedButRetentionFailed { source, .. } => {
                write!(
                    f,
                    "Autosave snapshot was committed, but retention cleanup failed: {source}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentAutosaveError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Save(error) => Some(error.as_ref()),
            Self::CommittedButDurabilityUncertain { source, .. } => Some(source),
            Self::CommittedButRetentionFailed { source, .. } => Some(source.as_ref()),
            _ => None,
        }
    }
}

impl From<io::Error> for DocumentAutosaveError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<DocumentSaveError> for DocumentAutosaveError {
    fn from(value: DocumentSaveError) -> Self {
        match value {
            DocumentSaveError::CommittedButDurabilityUncertain(source) => Self::Io(source),
            other => Self::Save(Box::new(other)),
        }
    }
}

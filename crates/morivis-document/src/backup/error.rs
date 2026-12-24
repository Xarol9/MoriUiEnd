//! Structured document backup errors.

use std::fmt;
use std::io;

#[derive(Debug)]
pub enum DocumentBackupError {
    Io(io::Error),
    InvalidOptions(&'static str),
    InvalidPath(&'static str),
    InvalidBackupDirectory,
    FileTooLarge {
        limit: u64,
    },
    SourceChanged,
    /// The backup file was published, but directory synchronization failed.
    /// The backup is already present at its destination.
    CommittedButDurabilityUncertain(io::Error),
}

pub type DocumentBackupResult<T> = Result<T, DocumentBackupError>;

impl fmt::Display for DocumentBackupError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Document backup I/O error: {error}"),
            Self::InvalidOptions(message) => {
                write!(f, "Invalid backup options: {message}")
            }
            Self::InvalidPath(message) => {
                write!(f, "Invalid backup path: {message}")
            }
            Self::InvalidBackupDirectory => {
                write!(f, "Backup directory path is not a regular directory")
            }
            Self::FileTooLarge { limit } => {
                write!(
                    f,
                    "Document backup exceeds the maximum size of {limit} bytes"
                )
            }
            Self::SourceChanged => {
                write!(
                    f,
                    "Source file size changed while the backup was being created"
                )
            }
            Self::CommittedButDurabilityUncertain(error) => {
                write!(
                    f,
                    "Backup was published, but durability could not be confirmed: {error}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentBackupError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::CommittedButDurabilityUncertain(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DocumentBackupError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

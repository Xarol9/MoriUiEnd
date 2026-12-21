use std::fmt;
use std::io;

use crate::validation::ValidationReport;

#[derive(Debug)]
pub enum DocumentLoadError {
    Io(io::Error),
    InvalidOptions(&'static str),
    FileTooLarge { limit: u64 },
    JsonDepthExceeded { limit: usize },
    InvalidJson(serde_json::Error),
    Deserialization(serde_json::Error),
    Integrity(ValidationReport),
}

impl fmt::Display for DocumentLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Document I/O error: {error}"),
            Self::InvalidOptions(message) => write!(f, "Invalid loading options: {message}"),
            Self::FileTooLarge { limit } => {
                write!(f, "Document exceeds the maximum size of {limit} bytes")
            }
            Self::JsonDepthExceeded { limit } => {
                write!(f, "JSON structural depth exceeds the limit of {limit}")
            }
            Self::InvalidJson(error) => write!(f, "Invalid JSON: {error}"),
            Self::Deserialization(error) => {
                write!(f, "JSON cannot be deserialized into a Document: {error}")
            }
            Self::Integrity(report) => {
                write!(
                    f,
                    "Document integrity validation failed: {} issue(s)",
                    report.issue_count()
                )
            }
        }
    }
}

impl std::error::Error for DocumentLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::InvalidJson(error) | Self::Deserialization(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for DocumentLoadError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

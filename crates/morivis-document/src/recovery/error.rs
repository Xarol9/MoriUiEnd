//! Startup recovery coordinator errors.

use std::fmt;

/// Errors that prevent startup recovery discovery from being configured.
#[derive(Debug)]
pub enum StartupRecoveryError {
    InvalidOptions(&'static str),
}

impl fmt::Display for StartupRecoveryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOptions(message) => {
                write!(f, "Invalid startup recovery options: {message}")
            }
        }
    }
}

impl std::error::Error for StartupRecoveryError {}

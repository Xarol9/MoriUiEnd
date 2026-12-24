//! Startup recovery discovery report.

use std::path::PathBuf;
use std::time::SystemTime;

use crate::DocumentLoadError;

use super::candidate::{StartupRecoveryCandidate, StartupRecoverySource};

/// A recognized recovery file that failed document loading or validation.
#[derive(Debug)]
pub struct RejectedStartupRecovery {
    pub source: StartupRecoverySource,
    pub path: PathBuf,
    pub created_at: SystemTime,
    pub size: u64,
    pub autosave_revision: Option<u64>,
    pub error: DocumentLoadError,
}

/// A failure while listing one recovery source.
///
/// The other source is still scanned independently.
#[derive(Debug)]
pub enum StartupRecoverySourceError {
    Backup(crate::DocumentBackupError),
    Autosave(crate::DocumentAutosaveError),
}

/// Results from scanning both startup recovery sources.
#[derive(Debug, Default)]
pub struct StartupRecoveryReport {
    /// Valid candidates, globally sorted newest first.
    pub candidates: Vec<StartupRecoveryCandidate>,
    /// Recognized files that could not be loaded or validated.
    pub rejected: Vec<RejectedStartupRecovery>,
    /// Errors encountered while listing a source.
    pub source_errors: Vec<StartupRecoverySourceError>,
}

impl StartupRecoveryReport {
    pub fn is_empty(&self) -> bool {
        self.candidates.is_empty()
    }

    pub fn candidate_count(&self) -> usize {
        self.candidates.len()
    }

    pub fn rejected_count(&self) -> usize {
        self.rejected.len()
    }
}

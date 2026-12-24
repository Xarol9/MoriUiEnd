//! Valid startup recovery candidates.

use std::path::PathBuf;
use std::time::SystemTime;

use crate::Document;

/// Origin of a startup recovery candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StartupRecoverySource {
    Autosave,
    Backup,
}

/// One fully loaded and validated recovery candidate.
///
/// The document is already loaded, so selecting a candidate does not require
/// reading the recovery file again.
#[derive(Debug, Clone, PartialEq)]
pub struct StartupRecoveryCandidate {
    pub source: StartupRecoverySource,
    pub path: PathBuf,
    pub created_at: SystemTime,
    pub size: u64,
    /// Present only for autosave snapshots.
    pub autosave_revision: Option<u64>,
    pub document: Document,
}

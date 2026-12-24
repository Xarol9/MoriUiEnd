//! Discovery of valid autosave snapshots for startup recovery.

use std::path::Path;

use crate::document::Document;
use crate::loading::{DocumentLoadError, DocumentLoadOptions};

use super::error::DocumentAutosaveResult;
use super::info::DocumentAutosaveInfo;
use super::manager::{list_autosave_snapshots, load_autosave_snapshot};

/// A successfully loaded autosave snapshot.
#[derive(Debug)]
pub struct RecoveredAutosaveSnapshot {
    /// Metadata describing the snapshot file.
    pub info: DocumentAutosaveInfo,

    /// The validated document loaded from the snapshot.
    pub document: Document,
}

/// A snapshot that could not be loaded or validated.
#[derive(Debug)]
pub struct RejectedAutosaveSnapshot {
    /// Metadata describing the rejected snapshot file.
    pub info: DocumentAutosaveInfo,

    /// The loading or validation error.
    pub error: DocumentLoadError,
}

/// Result of scanning autosave snapshots for recovery.
///
/// `recovered` contains the newest valid snapshot, if one was found.
/// `rejected_snapshots` contains invalid snapshots encountered before
/// the valid snapshot, or all snapshots if none could be loaded.
///
/// An empty report means that no recognized snapshots were found.
#[derive(Debug)]
pub struct DocumentAutosaveRecoveryReport {
    /// The newest valid snapshot, if available.
    pub recovered: Option<RecoveredAutosaveSnapshot>,

    /// Snapshots rejected during the search.
    pub rejected_snapshots: Vec<RejectedAutosaveSnapshot>,
}

/// Finds the newest valid autosave snapshot without modifying the document,
/// lifecycle state, or recovery files.
///
/// Snapshots are checked newest first. If a snapshot fails loading or
/// integrity validation, the search continues with older snapshots.
///
/// Directory listing errors are returned as `DocumentAutosaveError`.
/// Individual snapshot loading errors are collected in the report.
pub fn find_latest_valid_autosave_snapshot(
    recovery_directory: impl AsRef<Path>,
    options: &DocumentLoadOptions,
) -> DocumentAutosaveResult<DocumentAutosaveRecoveryReport> {
    let snapshots = list_autosave_snapshots(recovery_directory)?;

    let mut rejected_snapshots = Vec::new();

    for info in snapshots {
        match load_autosave_snapshot(&info.path, options) {
            Ok(document) => {
                return Ok(DocumentAutosaveRecoveryReport {
                    recovered: Some(RecoveredAutosaveSnapshot { info, document }),
                    rejected_snapshots,
                });
            }
            Err(error) => {
                rejected_snapshots.push(RejectedAutosaveSnapshot { info, error });
            }
        }
    }

    Ok(DocumentAutosaveRecoveryReport {
        recovered: None,
        rejected_snapshots,
    })
}

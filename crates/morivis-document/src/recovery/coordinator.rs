//! Read-only startup recovery discovery.

use std::path::{Path, PathBuf};

use crate::{
    DocumentLoadOptions, list_autosave_snapshots, list_document_backups, load_autosave_snapshot,
    load_document_backup,
};

use super::candidate::{StartupRecoveryCandidate, StartupRecoverySource};
use super::error::StartupRecoveryError;
use super::report::{RejectedStartupRecovery, StartupRecoveryReport, StartupRecoverySourceError};

/// Configuration used when loading discovered recovery files.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct StartupRecoveryOptions {
    pub load_options: DocumentLoadOptions,
}

/// Discovers valid backups and autosave snapshots without restoring them.
///
/// Discovery never mutates the active document, deletes recovery files,
/// or overwrites the original document.
#[derive(Debug, Clone)]
pub struct StartupRecoveryCoordinator {
    document_path: PathBuf,
    autosave_directory: PathBuf,
    options: StartupRecoveryOptions,
}

impl StartupRecoveryCoordinator {
    pub fn new(
        document_path: impl AsRef<Path>,
        autosave_directory: impl AsRef<Path>,
        options: StartupRecoveryOptions,
    ) -> Self {
        Self {
            document_path: document_path.as_ref().to_path_buf(),
            autosave_directory: autosave_directory.as_ref().to_path_buf(),
            options,
        }
    }

    /// Scans both sources independently and returns every valid candidate.
    ///
    /// A listing failure in one source does not prevent scanning the other.
    /// Individual corrupt or invalid files are recorded in `rejected`.
    pub fn discover(&self) -> Result<StartupRecoveryReport, StartupRecoveryError> {
        self.options
            .load_options
            .validate()
            .map_err(StartupRecoveryError::InvalidOptions)?;

        let mut report = StartupRecoveryReport::default();

        self.discover_backups(&mut report);
        self.discover_autosaves(&mut report);

        report.candidates.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.path.cmp(&left.path))
        });

        report.rejected.sort_by(|left, right| {
            right
                .created_at
                .cmp(&left.created_at)
                .then_with(|| right.path.cmp(&left.path))
        });

        Ok(report)
    }

    fn discover_backups(&self, report: &mut StartupRecoveryReport) {
        let backups = match list_document_backups(&self.document_path) {
            Ok(backups) => backups,
            Err(error) => {
                report
                    .source_errors
                    .push(StartupRecoverySourceError::Backup(error));
                return;
            }
        };

        for info in backups {
            match load_document_backup(&info.path, &self.options.load_options) {
                Ok(document) => {
                    report.candidates.push(StartupRecoveryCandidate {
                        source: StartupRecoverySource::Backup,
                        path: info.path,
                        created_at: info.created_at,
                        size: info.size,
                        autosave_revision: None,
                        document,
                    });
                }
                Err(error) => {
                    report.rejected.push(RejectedStartupRecovery {
                        source: StartupRecoverySource::Backup,
                        path: info.path,
                        created_at: info.created_at,
                        size: info.size,
                        autosave_revision: None,
                        error,
                    });
                }
            }
        }
    }

    fn discover_autosaves(&self, report: &mut StartupRecoveryReport) {
        let snapshots = match list_autosave_snapshots(&self.autosave_directory) {
            Ok(snapshots) => snapshots,
            Err(error) => {
                report
                    .source_errors
                    .push(StartupRecoverySourceError::Autosave(error));
                return;
            }
        };

        for info in snapshots {
            match load_autosave_snapshot(&info.path, &self.options.load_options) {
                Ok(document) => {
                    report.candidates.push(StartupRecoveryCandidate {
                        source: StartupRecoverySource::Autosave,
                        path: info.path,
                        created_at: info.created_at,
                        size: info.size,
                        autosave_revision: Some(info.revision),
                        document,
                    });
                }
                Err(error) => {
                    report.rejected.push(RejectedStartupRecovery {
                        source: StartupRecoverySource::Autosave,
                        path: info.path,
                        created_at: info.created_at,
                        size: info.size,
                        autosave_revision: Some(info.revision),
                        error,
                    });
                }
            }
        }
    }
}

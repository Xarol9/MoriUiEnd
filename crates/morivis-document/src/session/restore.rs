//! Lifecycle-aware restoration of document backups.

use std::fmt;
use std::io;
use std::path::Path;

use crate::backup::{
    DocumentRestoreError, DocumentRestoreInfo, DocumentRestoreOptions, RestoreCommitOutcome,
    restore_document_backup_loaded,
};
use crate::{Document, DocumentLifecycle};

/// Errors produced while restoring a backup into an active document session.
#[derive(Debug)]
pub enum DocumentRestoreSessionError {
    /// Restoration failed before the destination was committed.
    Restore(Box<DocumentRestoreError>),

    /// Restoration was committed, but parent-directory durability is uncertain.
    /// The active Document and lifecycle have already been updated.
    CommittedButDurabilityUncertain {
        info: Box<DocumentRestoreInfo>,
        source: io::Error,
    },

    /// The lifecycle did not allow the restore operation to begin.
    Lifecycle(&'static str),

    /// Restoration failed and the lifecycle could not enter Error state.
    RestoreAndLifecycle {
        restore: Box<DocumentRestoreError>,
        lifecycle: &'static str,
    },

    /// The destination and active Document were replaced, but lifecycle
    /// completion failed unexpectedly.
    CommittedButLifecycle {
        info: Box<DocumentRestoreInfo>,
        lifecycle: &'static str,
    },
}

impl fmt::Display for DocumentRestoreSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Restore(error) => write!(f, "Session restore failed: {error}"),
            Self::CommittedButDurabilityUncertain { source, .. } => {
                write!(
                    f,
                    "Session was restored, but durability is uncertain: {source}"
                )
            }
            Self::Lifecycle(message) => {
                write!(f, "Document lifecycle transition failed: {message}")
            }
            Self::RestoreAndLifecycle { restore, lifecycle } => {
                write!(
                    f,
                    "Restore failed ({restore}); lifecycle transition also failed ({lifecycle})"
                )
            }
            Self::CommittedButLifecycle { lifecycle, .. } => {
                write!(
                    f,
                    "Document was restored, but lifecycle completion failed: {lifecycle}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentRestoreSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Restore(error) => Some(error.as_ref()),
            Self::CommittedButDurabilityUncertain { source, .. } => Some(source),
            Self::RestoreAndLifecycle { restore, .. } => Some(restore.as_ref()),
            Self::Lifecycle(_) | Self::CommittedButLifecycle { .. } => None,
        }
    }
}

/// Restores a backup into both the on-disk document and the active session.
///
/// The lifecycle enters Recovering before validation or filesystem changes.
/// On success, the active Document is replaced and the lifecycle becomes
/// Modified, requiring an explicit save.
///
/// The selected backup is validated before the current destination is backed
/// up. If any operation fails before replacement, the active Document remains
/// unchanged and the lifecycle enters Error.
///
/// If replacement succeeds but directory synchronization fails, the active
/// Document is still updated and the lifecycle completes recovery. The
/// function then returns `CommittedButDurabilityUncertain`.
///
/// This operation is synchronous and does not provide concurrent editing
/// or background snapshot semantics. The caller should obtain confirmation
/// before replacing a session containing unsaved in-memory edits.
pub fn restore_document_backup_with_lifecycle(
    document: &mut Document,
    lifecycle: &mut DocumentLifecycle,
    backup_path: impl AsRef<Path>,
    destination: impl AsRef<Path>,
    options: &DocumentRestoreOptions,
) -> Result<DocumentRestoreInfo, DocumentRestoreSessionError> {
    restore_document_backup_with_lifecycle_using(
        document,
        lifecycle,
        backup_path.as_ref(),
        destination.as_ref(),
        options,
        restore_document_backup_loaded,
    )
}

fn restore_document_backup_with_lifecycle_using<F>(
    document: &mut Document,
    lifecycle: &mut DocumentLifecycle,
    backup_path: &Path,
    destination: &Path,
    options: &DocumentRestoreOptions,
    restore: F,
) -> Result<DocumentRestoreInfo, DocumentRestoreSessionError>
where
    F: FnOnce(
        &Path,
        &Path,
        &DocumentRestoreOptions,
    ) -> Result<RestoreCommitOutcome, DocumentRestoreError>,
{
    lifecycle
        .begin_recovering()
        .map_err(DocumentRestoreSessionError::Lifecycle)?;

    let outcome = match restore(backup_path, destination, options) {
        Ok(outcome) => outcome,
        Err(restore_error) => {
            return match lifecycle.fail_operation() {
                Ok(()) => Err(DocumentRestoreSessionError::Restore(Box::new(
                    restore_error,
                ))),
                Err(lifecycle_error) => Err(DocumentRestoreSessionError::RestoreAndLifecycle {
                    restore: Box::new(restore_error),
                    lifecycle: lifecycle_error,
                }),
            };
        }
    };

    match outcome {
        RestoreCommitOutcome::Committed {
            document: restored_document,
            info,
        } => finish_committed_restore(document, lifecycle, restored_document, info, None),

        RestoreCommitOutcome::CommittedButDurabilityUncertain {
            document: restored_document,
            info,
            source,
        } => finish_committed_restore(document, lifecycle, restored_document, info, Some(source)),
    }
}

fn finish_committed_restore(
    document: &mut Document,
    lifecycle: &mut DocumentLifecycle,
    restored_document: Document,
    info: DocumentRestoreInfo,
    durability_error: Option<io::Error>,
) -> Result<DocumentRestoreInfo, DocumentRestoreSessionError> {
    // The disk replacement has committed. Keep the active Document consistent
    // even if an unexpected lifecycle completion error occurs.
    *document = restored_document;

    if let Err(lifecycle_error) = lifecycle.complete_recovering() {
        return Err(DocumentRestoreSessionError::CommittedButLifecycle {
            info: Box::new(info),
            lifecycle: lifecycle_error,
        });
    }

    match durability_error {
        Some(source) => Err(
            DocumentRestoreSessionError::CommittedButDurabilityUncertain {
                info: Box::new(info),
                source,
            },
        ),
        None => Ok(info),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::backup::restore_document_backup_loaded_with;
    use crate::saving::save_bytes_atomically_with_sync;
    use crate::{DocumentRestoreError, LifecycleState};

    use std::fs;

    fn project_paths(label: &str) -> (PathBuf, PathBuf, PathBuf) {
        let directory = std::env::temp_dir().join(format!(
            "morivis-session-restore-{label}-{}",
            uuid::Uuid::new_v4()
        ));

        fs::create_dir_all(&directory).unwrap();

        let destination = directory.join("Project.morui");
        let source_backup = directory.join("selected.backup");

        (directory, destination, source_backup)
    }

    use std::path::PathBuf;

    #[test]
    fn successful_restore_updates_disk_document_and_lifecycle() {
        let (directory, destination, source_backup) = project_paths("success");

        let old_document = Document::new("Old active document");
        let old_bytes = serde_json::to_vec_pretty(&old_document).unwrap();
        fs::write(&destination, &old_bytes).unwrap();

        let restored_document = Document::new("Restored active document");
        let mut restored_bytes = serde_json::to_vec_pretty(&restored_document).unwrap();
        restored_bytes.push(b'\n');
        fs::write(&source_backup, &restored_bytes).unwrap();

        let mut active_document = old_document;
        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();
        lifecycle.mark_modified().unwrap();

        let info = restore_document_backup_with_lifecycle(
            &mut active_document,
            &mut lifecycle,
            &source_backup,
            &destination,
            &DocumentRestoreOptions::default(),
        )
        .unwrap();

        assert_eq!(active_document, restored_document);
        assert_eq!(fs::read(&destination).unwrap(), restored_bytes);

        let previous_backup = info
            .previous_backup
            .expect("Previous destination must be backed up");

        assert_eq!(fs::read(previous_backup.path).unwrap(), old_bytes);

        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert_eq!(lifecycle.revision(), 1);
        assert_eq!(lifecycle.saved_revision(), 0);
        assert_eq!(lifecycle.autosaved_revision(), None);
        assert!(lifecycle.is_modified());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn failed_restore_keeps_active_document_and_recovers_previous_lifecycle_state() {
        let (directory, destination, source_backup) = project_paths("failure");

        let old_document = Document::new("Must remain active");
        let old_bytes = serde_json::to_vec(&old_document).unwrap();
        fs::write(&destination, &old_bytes).unwrap();
        fs::write(&source_backup, b"{ invalid json }").unwrap();

        let mut active_document = old_document.clone();
        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();
        lifecycle.mark_modified().unwrap();

        let result = restore_document_backup_with_lifecycle(
            &mut active_document,
            &mut lifecycle,
            &source_backup,
            &destination,
            &DocumentRestoreOptions::default(),
        );

        assert!(matches!(
            result,
            Err(DocumentRestoreSessionError::Restore(error))
                if matches!(error.as_ref(), DocumentRestoreError::Load(_))
        ));

        assert_eq!(active_document, old_document);
        assert_eq!(fs::read(&destination).unwrap(), old_bytes);
        assert_eq!(lifecycle.state(), LifecycleState::Error);

        lifecycle.recover_from_error().unwrap();

        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert_eq!(lifecycle.revision(), 2);
        assert_eq!(lifecycle.saved_revision(), 0);

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn committed_restore_with_directory_sync_failure_updates_active_session() {
        let (directory, destination, source_backup) = project_paths("uncertain");

        let old_document = Document::new("Old document");
        fs::write(&destination, serde_json::to_vec(&old_document).unwrap()).unwrap();

        let restored_document = Document::new("Committed restored document");
        let mut restored_bytes = serde_json::to_vec_pretty(&restored_document).unwrap();
        restored_bytes.push(b'\n');
        fs::write(&source_backup, &restored_bytes).unwrap();

        let mut active_document = old_document;
        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();

        let options = DocumentRestoreOptions::default();

        let result = restore_document_backup_with_lifecycle_using(
            &mut active_document,
            &mut lifecycle,
            &source_backup,
            &destination,
            &options,
            |backup, destination, options| {
                restore_document_backup_loaded_with(backup, destination, options, |path, bytes| {
                    save_bytes_atomically_with_sync(path, bytes, |_| {
                        Err(std::io::Error::other("simulated directory sync failure"))
                    })
                })
            },
        );

        match result {
            Err(DocumentRestoreSessionError::CommittedButDurabilityUncertain { info, source }) => {
                assert_eq!(source.to_string(), "simulated directory sync failure");
                assert_eq!(info.restored_size, restored_bytes.len() as u64);
                assert!(info.previous_backup.is_some());
            }
            other => panic!("Expected committed-but-durability-uncertain result, got: {other:?}"),
        }

        // The actual atomic replacement took place before the simulated fsync error.
        assert_eq!(fs::read(&destination).unwrap(), restored_bytes);
        assert_eq!(active_document, restored_document);

        // The committed restoration remains modified until the user saves it.
        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert_eq!(lifecycle.revision(), 1);
        assert_eq!(lifecycle.saved_revision(), 0);
        assert!(lifecycle.is_modified());

        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn restore_is_rejected_when_another_lifecycle_operation_is_active() {
        let (directory, destination, source_backup) = project_paths("active-operation");

        let old_document = Document::new("Active document");
        let old_bytes = serde_json::to_vec(&old_document).unwrap();
        fs::write(&destination, &old_bytes).unwrap();

        let restored_document = Document::new("Should not be restored");
        fs::write(
            &source_backup,
            serde_json::to_vec(&restored_document).unwrap(),
        )
        .unwrap();

        let mut active_document = old_document.clone();
        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.begin_loading().unwrap();

        let result = restore_document_backup_with_lifecycle(
            &mut active_document,
            &mut lifecycle,
            &source_backup,
            &destination,
            &DocumentRestoreOptions::default(),
        );

        assert!(matches!(
            result,
            Err(DocumentRestoreSessionError::Lifecycle(_))
        ));

        assert_eq!(active_document, old_document);
        assert_eq!(fs::read(&destination).unwrap(), old_bytes);
        assert_eq!(lifecycle.state(), LifecycleState::Loading);

        fs::remove_dir_all(directory).unwrap();
    }
}

//! Lifecycle-aware autosave operations for active document sessions.

use std::fmt;
use std::path::Path;

use crate::autosave::{
    DocumentAutosaveError, DocumentAutosaveInfo, DocumentAutosaveOptions, create_autosave_snapshot,
};
use crate::{Document, DocumentLifecycle};

/// Errors produced while coordinating autosave with document lifecycle.
#[derive(Debug)]
pub enum DocumentAutosaveSessionError {
    /// Snapshot creation failed before publication.
    Autosave(Box<DocumentAutosaveError>),

    /// Snapshot was published, but durability or retention cleanup is uncertain.
    /// The lifecycle has already recorded the captured revision as autosaved.
    CommittedButSnapshotUncertain {
        info: Box<DocumentAutosaveInfo>,
        source: Box<DocumentAutosaveError>,
    },

    /// Lifecycle could not begin or complete the operation.
    Lifecycle(&'static str),

    /// Autosave failed and lifecycle could not enter Error state.
    AutosaveAndLifecycle {
        autosave: Box<DocumentAutosaveError>,
        lifecycle: &'static str,
    },

    /// Snapshot was committed, but lifecycle completion unexpectedly failed.
    CommittedButLifecycle {
        info: Box<DocumentAutosaveInfo>,
        lifecycle: &'static str,
    },
}

impl fmt::Display for DocumentAutosaveSessionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Autosave(error) => write!(f, "Session autosave failed: {error}"),
            Self::CommittedButSnapshotUncertain { source, .. } => {
                write!(
                    f,
                    "Autosave snapshot was committed, but durability or retention is uncertain: {source}"
                )
            }
            Self::Lifecycle(message) => {
                write!(f, "Document lifecycle transition failed: {message}")
            }
            Self::AutosaveAndLifecycle {
                autosave,
                lifecycle,
            } => {
                write!(
                    f,
                    "Autosave failed ({autosave}); lifecycle transition also failed ({lifecycle})"
                )
            }
            Self::CommittedButLifecycle { lifecycle, .. } => {
                write!(
                    f,
                    "Autosave snapshot was committed, but lifecycle completion failed: {lifecycle}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentAutosaveSessionError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Autosave(error) => Some(error.as_ref()),
            Self::CommittedButSnapshotUncertain { source, .. } => Some(source.as_ref()),
            Self::AutosaveAndLifecycle { autosave, .. } => Some(autosave.as_ref()),
            Self::Lifecycle(_) | Self::CommittedButLifecycle { .. } => None,
        }
    }
}

/// Creates an autosave snapshot and updates the active document lifecycle.
///
/// The revision is captured before the operation starts. If the document is
/// edited while autosaving, only the captured revision is marked as autosaved.
///
/// Autosave never marks the primary document as Clean.
///
/// A snapshot that was published but encountered a directory-sync or
/// retention error is still recorded as autosaved. The returned error
/// preserves the committed snapshot information.
///
/// This operation is synchronous. The caller must coordinate access to the
/// Document itself when integrating it with a background editor/runtime.
pub fn autosave_document_with_lifecycle(
    document: &Document,
    lifecycle: &mut DocumentLifecycle,
    recovery_directory: impl AsRef<Path>,
    options: &DocumentAutosaveOptions,
) -> Result<DocumentAutosaveInfo, DocumentAutosaveSessionError> {
    autosave_document_with_lifecycle_using(
        document,
        lifecycle,
        recovery_directory.as_ref(),
        options,
        |document, revision, directory, options, _lifecycle| {
            create_autosave_snapshot(document, revision, directory, options)
        },
    )
}

fn autosave_document_with_lifecycle_using<F>(
    document: &Document,
    lifecycle: &mut DocumentLifecycle,
    recovery_directory: &Path,
    options: &DocumentAutosaveOptions,
    autosave: F,
) -> Result<DocumentAutosaveInfo, DocumentAutosaveSessionError>
where
    F: FnOnce(
        &Document,
        u64,
        &Path,
        &DocumentAutosaveOptions,
        &mut DocumentLifecycle,
    ) -> Result<DocumentAutosaveInfo, DocumentAutosaveError>,
{
    let captured_revision = lifecycle.revision();

    lifecycle
        .begin_autosaving()
        .map_err(DocumentAutosaveSessionError::Lifecycle)?;

    match autosave(
        document,
        captured_revision,
        recovery_directory,
        options,
        lifecycle,
    ) {
        Ok(info) => {
            if let Err(error) = lifecycle.complete_autosaving() {
                return Err(DocumentAutosaveSessionError::CommittedButLifecycle {
                    info: Box::new(info),
                    lifecycle: error,
                });
            }

            Ok(info)
        }

        Err(error @ DocumentAutosaveError::CommittedButDurabilityUncertain { .. })
        | Err(error @ DocumentAutosaveError::CommittedButRetentionFailed { .. }) => {
            let info = match &error {
                DocumentAutosaveError::CommittedButDurabilityUncertain { info, .. }
                | DocumentAutosaveError::CommittedButRetentionFailed { info, .. } => {
                    info.as_ref().clone()
                }
                _ => unreachable!(),
            };

            if let Err(lifecycle) = lifecycle.complete_autosaving() {
                return Err(DocumentAutosaveSessionError::CommittedButLifecycle {
                    info: Box::new(info),
                    lifecycle,
                });
            }

            Err(
                DocumentAutosaveSessionError::CommittedButSnapshotUncertain {
                    info: Box::new(info),
                    source: Box::new(error),
                },
            )
        }

        Err(autosave_error) => match lifecycle.fail_operation() {
            Ok(()) => Err(DocumentAutosaveSessionError::Autosave(Box::new(
                autosave_error,
            ))),
            Err(lifecycle_error) => Err(DocumentAutosaveSessionError::AutosaveAndLifecycle {
                autosave: Box::new(autosave_error),
                lifecycle: lifecycle_error,
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{LifecycleState, autosave::DocumentAutosaveInfo};

    use std::time::SystemTime;

    fn temporary_directory(label: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!(
            "morivis-session-autosave-{label}-{}",
            uuid::Uuid::new_v4()
        ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    fn fake_info(path: &Path, revision: u64) -> DocumentAutosaveInfo {
        DocumentAutosaveInfo {
            path: path.join("test.recovery"),
            revision,
            size: 1,
            created_at: SystemTime::now(),
        }
    }

    #[test]
    fn successful_autosave_records_revision_without_marking_document_clean() {
        let directory = temporary_directory("success");
        let document = Document::new("Autosave session success");

        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();

        let info = autosave_document_with_lifecycle(
            &document,
            &mut lifecycle,
            &directory,
            &DocumentAutosaveOptions::default(),
        )
        .unwrap();

        assert_eq!(info.revision, 1);
        assert_eq!(lifecycle.autosaved_revision(), Some(1));
        assert_eq!(lifecycle.saved_revision(), 0);
        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert!(lifecycle.is_modified());

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn edits_during_autosave_remain_unautosaved() {
        let directory = temporary_directory("concurrent-edit");
        let document = Document::new("Autosave concurrent edit");

        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();

        let result = autosave_document_with_lifecycle_using(
            &document,
            &mut lifecycle,
            &directory,
            &DocumentAutosaveOptions::default(),
            |_, captured_revision, directory, _, lifecycle| {
                assert_eq!(captured_revision, 1);

                // Simulate an edit arriving while the snapshot is being created.
                lifecycle.mark_modified().unwrap();

                Ok(fake_info(directory, captured_revision))
            },
        )
        .unwrap();

        assert_eq!(result.revision, 1);
        assert_eq!(lifecycle.revision(), 2);
        assert_eq!(lifecycle.autosaved_revision(), Some(1));
        assert_eq!(lifecycle.saved_revision(), 0);
        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert!(lifecycle.is_modified());

        std::fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn failed_autosave_enters_error_and_can_restore_previous_state() {
        let directory = temporary_directory("failure");
        let document = Document::new("Autosave failure");

        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();

        let result = autosave_document_with_lifecycle_using(
            &document,
            &mut lifecycle,
            &directory,
            &DocumentAutosaveOptions::default(),
            |_, _, _, _, _| Err(DocumentAutosaveError::InvalidRecoveryDirectory),
        );

        assert!(matches!(
            result,
            Err(DocumentAutosaveSessionError::Autosave(error))
                if matches!(
                    error.as_ref(),
                    DocumentAutosaveError::InvalidRecoveryDirectory
                )
        ));

        assert_eq!(lifecycle.state(), LifecycleState::Error);

        lifecycle.recover_from_error().unwrap();

        assert_eq!(lifecycle.state(), LifecycleState::Modified);
        assert_eq!(lifecycle.revision(), 1);
        assert_eq!(lifecycle.autosaved_revision(), None);

        std::fs::remove_dir_all(directory).unwrap();
    }
}

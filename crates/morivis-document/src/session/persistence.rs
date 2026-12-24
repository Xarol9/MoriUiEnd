//! Lifecycle-aware document persistence.

use std::fmt;
use std::path::Path;

use crate::{
    Document, DocumentLifecycle, DocumentSaveError, DocumentSaveOptions, save_document_atomically,
};

/// Errors produced while coordinating a save operation with document lifecycle.
#[derive(Debug)]
pub enum DocumentPersistenceError {
    /// The document could not be saved before the destination was committed.
    Save(DocumentSaveError),

    /// The destination was committed, but durability could not be confirmed.
    /// The lifecycle is already updated to reflect the successful save.
    CommittedButDurabilityUncertain(DocumentSaveError),

    /// A lifecycle transition failed.
    Lifecycle(&'static str),

    /// Saving failed and the lifecycle could not enter the Error state.
    SaveAndLifecycle {
        save: DocumentSaveError,
        lifecycle: &'static str,
    },
}

impl fmt::Display for DocumentPersistenceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Save(error) => write!(f, "Document persistence failed: {error}"),
            Self::CommittedButDurabilityUncertain(error) => {
                write!(
                    f,
                    "Document was saved, but durability is uncertain: {error}"
                )
            }
            Self::Lifecycle(message) => {
                write!(f, "Document lifecycle transition failed: {message}")
            }
            Self::SaveAndLifecycle { save, lifecycle } => {
                write!(
                    f,
                    "Document save failed ({save}); lifecycle transition also failed ({lifecycle})"
                )
            }
        }
    }
}

impl std::error::Error for DocumentPersistenceError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Save(error)
            | Self::CommittedButDurabilityUncertain(error)
            | Self::SaveAndLifecycle { save: error, .. } => Some(error),
            Self::Lifecycle(_) => None,
        }
    }
}

/// Saves a document atomically and updates its transient lifecycle state.
///
/// The lifecycle enters Saving before persistence begins. On success, the
/// captured revision is marked as saved.
///
/// If replacement succeeds but directory synchronization fails, the
/// lifecycle is still completed successfully because the new document
/// has already been committed.
///
/// This operation is synchronous. It does not provide concurrent editing
/// or background snapshot semantics.
pub fn save_document_with_lifecycle(
    document: &Document,
    lifecycle: &mut DocumentLifecycle,
    path: impl AsRef<Path>,
    options: &DocumentSaveOptions,
) -> Result<(), DocumentPersistenceError> {
    save_document_with_lifecycle_using(
        document,
        lifecycle,
        path.as_ref(),
        options,
        |document, path, options| save_document_atomically(document, path, options),
    )
}

fn save_document_with_lifecycle_using<F>(
    document: &Document,
    lifecycle: &mut DocumentLifecycle,
    path: &Path,
    options: &DocumentSaveOptions,
    save: F,
) -> Result<(), DocumentPersistenceError>
where
    F: FnOnce(&Document, &Path, &DocumentSaveOptions) -> Result<(), DocumentSaveError>,
{
    lifecycle
        .begin_saving()
        .map_err(DocumentPersistenceError::Lifecycle)?;

    match save(document, path, options) {
        Ok(()) => lifecycle
            .complete_saving()
            .map_err(DocumentPersistenceError::Lifecycle),

        Err(error @ DocumentSaveError::CommittedButDurabilityUncertain(_)) => {
            lifecycle
                .complete_saving()
                .map_err(DocumentPersistenceError::Lifecycle)?;

            Err(DocumentPersistenceError::CommittedButDurabilityUncertain(
                error,
            ))
        }

        Err(save_error) => match lifecycle.fail_operation() {
            Ok(()) => Err(DocumentPersistenceError::Save(save_error)),
            Err(lifecycle_error) => Err(DocumentPersistenceError::SaveAndLifecycle {
                save: save_error,
                lifecycle: lifecycle_error,
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::{LifecycleState, saving::save_document_atomically_with_sync};

    use std::{fs, io};

    #[test]
    fn committed_save_with_directory_sync_failure_keeps_lifecycle_clean() {
        let directory =
            std::env::temp_dir().join(format!("morivis-postcommit-test-{}", uuid::Uuid::new_v4()));

        fs::create_dir_all(&directory).unwrap();

        let path = directory.join("document.json");
        let document = Document::new("Post-commit durability test");

        let mut lifecycle = DocumentLifecycle::new();
        lifecycle.mark_modified().unwrap();

        let result = save_document_with_lifecycle_using(
            &document,
            &mut lifecycle,
            &path,
            &DocumentSaveOptions::default(),
            |document, path, options| {
                save_document_atomically_with_sync(document, path, options, |_| {
                    Err(io::Error::other("simulated directory sync failure"))
                })
            },
        );

        match result {
            Err(DocumentPersistenceError::CommittedButDurabilityUncertain(
                DocumentSaveError::CommittedButDurabilityUncertain(error),
            )) => {
                assert_eq!(error.to_string(), "simulated directory sync failure");
            }
            other => panic!("Expected a committed-but-durability-uncertain error, got: {other:?}"),
        }

        // The rename really happened: the new destination contains the document.
        assert!(path.is_file());

        let restored: Document = serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();

        assert_eq!(restored, document);

        // The file was committed, so the captured revision must be marked saved.
        assert_eq!(lifecycle.state(), LifecycleState::Clean);
        assert_eq!(lifecycle.revision(), 1);
        assert_eq!(lifecycle.saved_revision(), 1);
        assert!(!lifecycle.is_modified());

        fs::remove_dir_all(directory).unwrap();
    }
}

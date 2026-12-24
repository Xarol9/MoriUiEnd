//! Backup creation, discovery and validation for UI Documents.

mod error;
mod manager;
mod options;
mod restore;

pub use error::{DocumentBackupError, DocumentBackupResult};
pub use manager::{
    DocumentBackupInfo, create_document_backup, list_document_backups, load_document_backup,
};
pub use options::DocumentBackupOptions;
pub use restore::{
    DocumentRestoreError, DocumentRestoreInfo, DocumentRestoreOptions, DocumentRestoreResult,
    restore_document_backup,
};

#[cfg(test)]
pub(crate) use restore::restore_document_backup_loaded_with;
pub(crate) use restore::{RestoreCommitOutcome, restore_document_backup_loaded};

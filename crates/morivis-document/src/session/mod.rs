//! Coordination between document sessions and persistence operations.

mod autosave;
mod persistence;
mod restore;

pub use autosave::{DocumentAutosaveSessionError, autosave_document_with_lifecycle};
pub use persistence::{DocumentPersistenceError, save_document_with_lifecycle};
pub use restore::{DocumentRestoreSessionError, restore_document_backup_with_lifecycle};

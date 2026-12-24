//! Atomic autosave snapshots for editor document sessions.

mod error;
mod info;
mod manager;
mod options;
mod recovery;

pub use error::{DocumentAutosaveError, DocumentAutosaveResult};
pub use info::DocumentAutosaveInfo;
pub use manager::{
    create_autosave_snapshot, list_autosave_snapshots, load_autosave_snapshot,
    prune_autosave_snapshots,
};
pub use options::{DocumentAutosaveOptions, MAX_AUTOSAVE_SNAPSHOTS};
pub use recovery::{
    DocumentAutosaveRecoveryReport, RecoveredAutosaveSnapshot, RejectedAutosaveSnapshot,
    find_latest_valid_autosave_snapshot,
};

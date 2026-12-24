//! Autosave snapshot metadata.

use std::path::PathBuf;
use std::time::SystemTime;

/// Metadata describing one autosave snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentAutosaveInfo {
    /// Path to the serialized snapshot.
    pub path: PathBuf,

    /// Document revision represented by this snapshot.
    pub revision: u64,

    /// Snapshot size in bytes.
    pub size: u64,

    /// Timestamp encoded in the snapshot file name.
    pub created_at: SystemTime,
}

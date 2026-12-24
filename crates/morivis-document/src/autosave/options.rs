//! Autosave configuration.

use crate::loading::{ABSOLUTE_MAX_FILE_SIZE, DEFAULT_MAX_FILE_SIZE};

/// Maximum allowed autosave snapshots in one recovery directory.
pub const MAX_AUTOSAVE_SNAPSHOTS: usize = 100;

/// Options controlling autosave snapshot creation and retention.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentAutosaveOptions {
    /// Maximum serialized document size.
    pub max_file_size: u64,

    /// Number of newest snapshots to retain after pruning.
    pub max_snapshots: usize,
}

impl Default for DocumentAutosaveOptions {
    fn default() -> Self {
        Self {
            max_file_size: DEFAULT_MAX_FILE_SIZE,
            max_snapshots: 10,
        }
    }
}

impl DocumentAutosaveOptions {
    /// Validates autosave configuration.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_file_size == 0 || self.max_file_size > ABSOLUTE_MAX_FILE_SIZE {
            return Err("Maximum autosave size must be between 1 byte and 256 MiB");
        }

        if self.max_snapshots == 0 || self.max_snapshots > MAX_AUTOSAVE_SNAPSHOTS {
            return Err("Maximum autosave snapshots must be between 1 and 100");
        }

        Ok(())
    }
}

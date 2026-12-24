//! Document backup configuration.

use crate::loading::{ABSOLUTE_MAX_FILE_SIZE, DEFAULT_MAX_FILE_SIZE};

/// Options controlling the creation of document backups.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentBackupOptions {
    /// Maximum number of bytes that may be copied into one backup.
    pub max_file_size: u64,
}

impl Default for DocumentBackupOptions {
    fn default() -> Self {
        Self {
            max_file_size: DEFAULT_MAX_FILE_SIZE,
        }
    }
}

impl DocumentBackupOptions {
    /// Validates backup configuration.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_file_size == 0 || self.max_file_size > ABSOLUTE_MAX_FILE_SIZE {
            return Err("Maximum backup size must be between 1 byte and 256 MiB");
        }

        Ok(())
    }
}

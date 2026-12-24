//! Document saving configuration.

use crate::loading::{ABSOLUTE_MAX_FILE_SIZE, DEFAULT_MAX_FILE_SIZE};

/// Options controlling document serialization and saving.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentSaveOptions {
    /// Whether JSON output should be pretty-printed.
    pub pretty: bool,

    /// Maximum allowed serialized document size.
    pub max_file_size: u64,
}

impl Default for DocumentSaveOptions {
    fn default() -> Self {
        Self {
            pretty: true,
            max_file_size: DEFAULT_MAX_FILE_SIZE,
        }
    }
}

impl DocumentSaveOptions {
    /// Validates saving configuration.
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_file_size == 0 || self.max_file_size > ABSOLUTE_MAX_FILE_SIZE {
            return Err("Maximum file size must be between 1 byte and 256 MiB");
        }

        Ok(())
    }
}

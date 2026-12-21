/// Default maximum input size: 64 MiB.
pub const DEFAULT_MAX_FILE_SIZE: u64 = 64 * 1024 * 1024;

/// Absolute maximum configurable input size: 256 MiB.
pub const ABSOLUTE_MAX_FILE_SIZE: u64 = 256 * 1024 * 1024;

/// Default maximum structural JSON nesting.
pub const DEFAULT_MAX_JSON_DEPTH: usize = 512;

/// Absolute maximum configurable JSON nesting.
pub const ABSOLUTE_MAX_JSON_DEPTH: usize = 1024;

/// Initial loading limits.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentLoadOptions {
    pub max_file_size: u64,
    pub max_json_depth: usize,
}

impl Default for DocumentLoadOptions {
    fn default() -> Self {
        Self {
            max_file_size: DEFAULT_MAX_FILE_SIZE,
            max_json_depth: DEFAULT_MAX_JSON_DEPTH,
        }
    }
}

impl DocumentLoadOptions {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.max_file_size == 0 || self.max_file_size > ABSOLUTE_MAX_FILE_SIZE {
            return Err("Maximum file size must be between 1 byte and 256 MiB");
        }

        if self.max_json_depth == 0 || self.max_json_depth > ABSOLUTE_MAX_JSON_DEPTH {
            return Err("Maximum JSON depth must be between 1 and 1024");
        }

        Ok(())
    }
}

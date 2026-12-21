//! Safe loading of serialized UI Documents.

mod error;
mod limits;
mod loader;
mod preflight;

pub use error::DocumentLoadError;
pub use limits::{
    ABSOLUTE_MAX_FILE_SIZE, ABSOLUTE_MAX_JSON_DEPTH, DEFAULT_MAX_FILE_SIZE, DEFAULT_MAX_JSON_DEPTH,
    DocumentLoadOptions,
};
pub use loader::{
    DocumentLoadResult, load_document_from_bytes, load_document_from_path,
    load_document_from_reader,
};

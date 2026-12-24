//! Serialization and persistence of UI Documents.

mod atomic;
mod error;
mod options;
mod saver;

pub(crate) use atomic::save_bytes_atomically;
#[cfg(test)]
pub(crate) use atomic::save_bytes_atomically_with_sync;
pub use atomic::save_document_atomically;
#[cfg(test)]
pub(crate) use atomic::save_document_atomically_with_sync;
pub use error::{DocumentSaveError, DocumentSaveResult};
pub use options::DocumentSaveOptions;
pub use saver::{save_document_to_path, save_document_to_writer, serialize_document};

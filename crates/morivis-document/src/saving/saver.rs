//! Document serialization and saving operations.

use std::fs::File;
use std::io::{self, Write};
use std::path::Path;

use crate::document::Document;
use crate::validation::validate_document;

use super::error::{DocumentSaveError, DocumentSaveResult};
use super::options::DocumentSaveOptions;

/// A writer that refuses to exceed the configured output size.
struct LimitedWriter {
    buffer: Vec<u8>,
    limit: u64,
    exceeded: bool,
}

impl LimitedWriter {
    fn new(limit: u64) -> Self {
        Self {
            buffer: Vec::new(),
            limit,
            exceeded: false,
        }
    }

    fn into_inner(self) -> Vec<u8> {
        self.buffer
    }
}

impl Write for LimitedWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let current_size = self.buffer.len() as u64;
        let incoming_size = buffer.len() as u64;

        if incoming_size > self.limit.saturating_sub(current_size) {
            self.exceeded = true;

            return Err(io::Error::new(
                io::ErrorKind::WriteZero,
                "Serialized document exceeds configured size limit",
            ));
        }

        self.buffer.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Serializes a validated document into JSON bytes.
///
/// Validation, serialization and size-limit errors are detected before
/// any external writer or file is modified.
pub fn serialize_document(
    document: &Document,
    options: &DocumentSaveOptions,
) -> DocumentSaveResult<Vec<u8>> {
    options
        .validate()
        .map_err(DocumentSaveError::InvalidOptions)?;

    let report = validate_document(document);

    if !report.is_valid() {
        return Err(DocumentSaveError::Integrity(report));
    }

    let mut writer = LimitedWriter::new(options.max_file_size);

    let result = if options.pretty {
        serde_json::to_writer_pretty(&mut writer, document)
    } else {
        serde_json::to_writer(&mut writer, document)
    };

    if let Err(error) = result {
        if writer.exceeded {
            return Err(DocumentSaveError::FileTooLarge {
                limit: options.max_file_size,
            });
        }

        return Err(DocumentSaveError::Serialization(error));
    }

    Ok(writer.into_inner())
}

/// Serializes a document and writes it to an existing writer.
///
/// The writer is not modified if validation, serialization or size checks
/// fail. An I/O error during writing may still leave partial output.
pub fn save_document_to_writer<W: Write>(
    document: &Document,
    writer: &mut W,
    options: &DocumentSaveOptions,
) -> DocumentSaveResult<()> {
    let bytes = serialize_document(document, options)?;

    writer.write_all(&bytes)?;
    writer.flush()?;

    Ok(())
}

/// Saves a document directly to a filesystem path.
///
/// The document is fully validated and serialized before the destination
/// file is opened. However, an I/O error during writing may leave a partial
/// file. This function does not provide atomic replacement guarantees.
pub fn save_document_to_path(
    document: &Document,
    path: impl AsRef<Path>,
    options: &DocumentSaveOptions,
) -> DocumentSaveResult<()> {
    let bytes = serialize_document(document, options)?;

    let mut file = File::create(path)?;
    file.write_all(&bytes)?;
    file.flush()?;

    Ok(())
}

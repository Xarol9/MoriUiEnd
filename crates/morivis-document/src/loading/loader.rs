use std::fs::File;
use std::io::{Read, Take};
use std::path::Path;

use serde::Deserialize;

use crate::Document;
use crate::validation::validate_document;

use super::error::DocumentLoadError;
use super::limits::DocumentLoadOptions;
use super::preflight::check_json_depth;

pub type DocumentLoadResult<T = Document> = Result<T, DocumentLoadError>;

pub fn load_document_from_path(
    path: impl AsRef<Path>,
    options: &DocumentLoadOptions,
) -> DocumentLoadResult {
    let file = File::open(path)?;
    load_document_from_reader(file, options)
}

pub fn load_document_from_reader<R: Read>(
    reader: R,
    options: &DocumentLoadOptions,
) -> DocumentLoadResult {
    options
        .validate()
        .map_err(DocumentLoadError::InvalidOptions)?;

    // Read at most one byte beyond the configured limit.
    let read_limit = options.max_file_size + 1;
    let mut limited_reader: Take<R> = reader.take(read_limit);
    let mut bytes = Vec::new();

    limited_reader.read_to_end(&mut bytes)?;

    if bytes.len() as u64 > options.max_file_size {
        return Err(DocumentLoadError::FileTooLarge {
            limit: options.max_file_size,
        });
    }

    load_document_from_bytes(&bytes, options)
}

pub fn load_document_from_bytes(bytes: &[u8], options: &DocumentLoadOptions) -> DocumentLoadResult {
    options
        .validate()
        .map_err(DocumentLoadError::InvalidOptions)?;

    if bytes.len() as u64 > options.max_file_size {
        return Err(DocumentLoadError::FileTooLarge {
            limit: options.max_file_size,
        });
    }

    check_json_depth(bytes, options.max_json_depth)?;

    let mut deserializer = serde_json::Deserializer::from_slice(bytes);

    // The preflight scanner bounds structural depth before this is disabled.
    deserializer.disable_recursion_limit();

    let document = {
        let stacker = serde_stacker::Deserializer::new(&mut deserializer);

        Document::deserialize(stacker).map_err(|error| {
            if error.is_data() {
                DocumentLoadError::Deserialization(error)
            } else {
                DocumentLoadError::InvalidJson(error)
            }
        })?
    };

    deserializer.end().map_err(DocumentLoadError::InvalidJson)?;

    let report = validate_document(&document);

    if !report.is_valid() {
        return Err(DocumentLoadError::Integrity(report));
    }

    Ok(document)
}

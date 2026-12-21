use std::io::Cursor;

use morivis_document::{
    Document, DocumentLoadError, DocumentLoadOptions, load_document_from_bytes,
    load_document_from_reader,
};

#[test]
fn loads_valid_document_from_bytes() {
    let original = Document::new("Loading test");
    let bytes = serde_json::to_vec(&original).unwrap();

    let loaded = load_document_from_bytes(&bytes, &DocumentLoadOptions::default()).unwrap();

    assert_eq!(loaded, original);
}

#[test]
fn loads_valid_document_from_reader() {
    let original = Document::new("Reader test");
    let bytes = serde_json::to_vec(&original).unwrap();

    let loaded =
        load_document_from_reader(Cursor::new(bytes), &DocumentLoadOptions::default()).unwrap();

    assert_eq!(loaded, original);
}

#[test]
fn rejects_input_exceeding_file_size_limit() {
    let options = DocumentLoadOptions {
        max_file_size: 8,
        ..Default::default()
    };

    let result = load_document_from_bytes(b"123456789", &options);

    assert!(matches!(
        result,
        Err(DocumentLoadError::FileTooLarge { limit: 8 })
    ));
}

#[test]
fn rejects_json_exceeding_structural_depth_limit() {
    let options = DocumentLoadOptions {
        max_json_depth: 3,
        ..Default::default()
    };

    let result = load_document_from_bytes(b"[[[[0]]]]", &options);

    assert!(matches!(
        result,
        Err(DocumentLoadError::JsonDepthExceeded { limit: 3 })
    ));
}

#[test]
fn ignores_braces_inside_json_strings_during_preflight() {
    let options = DocumentLoadOptions {
        max_json_depth: 2,
        ..Default::default()
    };

    let result = load_document_from_bytes(br#"{"text":"[[[[{{{{"}"#, &options);

    assert!(matches!(
        result,
        Err(DocumentLoadError::Deserialization(_))
            | Err(DocumentLoadError::InvalidJson(_))
            | Err(DocumentLoadError::Integrity(_))
    ));
}

#[test]
fn rejects_invalid_json() {
    let result = load_document_from_bytes(b"{ invalid json }", &DocumentLoadOptions::default());

    assert!(matches!(result, Err(DocumentLoadError::InvalidJson(_))));
}

#[test]
fn rejects_document_with_integrity_errors() {
    let mut document = Document::new("Invalid format");
    document.format_version = 0;

    let bytes = serde_json::to_vec(&document).unwrap();

    let result = load_document_from_bytes(&bytes, &DocumentLoadOptions::default());

    assert!(matches!(result, Err(DocumentLoadError::Integrity(_))));
}

#[test]
fn rejects_invalid_loading_options() {
    let options = DocumentLoadOptions {
        max_file_size: 0,
        ..Default::default()
    };

    let result = load_document_from_bytes(b"{}", &options);

    assert!(matches!(result, Err(DocumentLoadError::InvalidOptions(_))));
}

#[test]
fn reader_rejects_input_exceeding_file_size_limit() {
    let options = DocumentLoadOptions {
        max_file_size: 8,
        ..Default::default()
    };

    let result = load_document_from_reader(Cursor::new(b"123456789".to_vec()), &options);

    assert!(matches!(
        result,
        Err(DocumentLoadError::FileTooLarge { limit: 8 })
    ));
}

#[test]
fn rejects_trailing_json_after_document() {
    let document = Document::new("Trailing data test");
    let mut bytes = serde_json::to_vec(&document).unwrap();
    bytes.extend_from_slice(b" {}");

    let result = load_document_from_bytes(&bytes, &DocumentLoadOptions::default());

    assert!(matches!(result, Err(DocumentLoadError::InvalidJson(_))));
}

#[test]
fn rejects_json_depth_option_above_absolute_limit() {
    let options = DocumentLoadOptions {
        max_json_depth: 1025,
        ..Default::default()
    };

    let result = load_document_from_bytes(b"{}", &options);

    assert!(matches!(result, Err(DocumentLoadError::InvalidOptions(_))));
}

#[test]
fn rejects_file_size_option_above_absolute_limit() {
    let options = DocumentLoadOptions {
        max_file_size: 256 * 1024 * 1024 + 1,
        ..Default::default()
    };

    let result = load_document_from_bytes(b"{}", &options);

    assert!(matches!(result, Err(DocumentLoadError::InvalidOptions(_))));
}

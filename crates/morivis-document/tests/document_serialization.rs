use morivis_document::{Document, DocumentMetadata};

#[test]
fn document_metadata_serialization_roundtrip() {
    let mut document = Document::new("MoriUiEnd Demo");

    document.metadata = DocumentMetadata {
        name: "MoriUiEnd Demo".to_string(),
        description: Some("Document Model test".to_string()),
        author: Some("Morivis".to_string()),
    };

    let json =
        serde_json::to_string_pretty(&document).expect("Document serialization should succeed");

    let restored: Document =
        serde_json::from_str(&json).expect("Document deserialization should succeed");

    assert_eq!(document, restored);
    assert_eq!(document.id, restored.id);
    assert_eq!(document.metadata.name, restored.metadata.name);
}

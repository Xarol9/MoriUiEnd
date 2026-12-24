use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use morivis_document::{
    Document, DocumentLifecycle, DocumentPersistenceError, DocumentSaveOptions, LifecycleState,
    save_document_with_lifecycle,
};

fn temporary_path(label: &str) -> PathBuf {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    std::env::temp_dir().join(format!(
        "morivis-document-{label}-{}-{nonce}.json",
        std::process::id()
    ))
}

#[test]
fn successful_save_updates_lifecycle_state() {
    let document = Document::new("Persistence Test");
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();

    let path = temporary_path("successful-save");

    let result = save_document_with_lifecycle(
        &document,
        &mut lifecycle,
        &path,
        &DocumentSaveOptions::default(),
    );

    assert!(result.is_ok());
    assert!(path.is_file());
    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert_eq!(lifecycle.saved_revision(), 1);
    assert_eq!(lifecycle.revision(), 1);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn failed_save_moves_lifecycle_into_error() {
    let document = Document::new("Persistence Test");
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.mark_modified().unwrap();

    let path = temporary_path("missing-directory").join("document.json");

    let result = save_document_with_lifecycle(
        &document,
        &mut lifecycle,
        &path,
        &DocumentSaveOptions::default(),
    );

    assert!(matches!(result, Err(DocumentPersistenceError::Save(_))));
    assert_eq!(lifecycle.state(), LifecycleState::Error);
    assert_eq!(lifecycle.saved_revision(), 0);
    assert_eq!(lifecycle.revision(), 1);

    lifecycle.recover_from_error().unwrap();

    assert_eq!(lifecycle.state(), LifecycleState::Modified);
    assert!(lifecycle.is_modified());
}

#[test]
fn save_is_rejected_when_lifecycle_operation_is_already_active() {
    let document = Document::new("Persistence Test");
    let mut lifecycle = DocumentLifecycle::new();

    lifecycle.begin_loading().unwrap();

    let path = temporary_path("invalid-transition");

    let result = save_document_with_lifecycle(
        &document,
        &mut lifecycle,
        &path,
        &DocumentSaveOptions::default(),
    );

    assert!(matches!(
        result,
        Err(DocumentPersistenceError::Lifecycle(_))
    ));

    assert_eq!(lifecycle.state(), LifecycleState::Loading);
    assert!(!path.exists());
}

#[test]
fn lifecycle_aware_save_atomically_replaces_existing_file() {
    let document = Document::new("Atomic Persistence Test");
    let mut lifecycle = DocumentLifecycle::new();
    lifecycle.mark_modified().unwrap();

    let path = temporary_path("atomic-replace");
    std::fs::write(&path, b"old contents").unwrap();

    let result = save_document_with_lifecycle(
        &document,
        &mut lifecycle,
        &path,
        &DocumentSaveOptions::default(),
    );

    assert!(result.is_ok());
    assert_eq!(lifecycle.state(), LifecycleState::Clean);
    assert_eq!(lifecycle.saved_revision(), lifecycle.revision());

    let bytes = std::fs::read(&path).unwrap();
    let restored: Document = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(restored, document);

    std::fs::remove_file(path).unwrap();
}

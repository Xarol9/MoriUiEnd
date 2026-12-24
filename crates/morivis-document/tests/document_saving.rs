use std::io::{self, Write};

use morivis_document::{
    Document, DocumentSaveError, DocumentSaveOptions, save_document_to_path,
    save_document_to_writer, serialize_document,
};

struct FailingWriter;

impl Write for FailingWriter {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::other("simulated writer failure"))
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn sample_document() -> Document {
    let mut document = Document::new("Saving API Test");
    document.add_page("Home");
    document
}

#[test]
fn serialize_document_produces_valid_json() {
    let document = sample_document();
    let options = DocumentSaveOptions::default();

    let bytes = serialize_document(&document, &options).expect("Serialization should succeed");

    let restored: Document = serde_json::from_slice(&bytes).expect("JSON should deserialize");

    assert_eq!(document, restored);
}

#[test]
fn compact_serialization_is_smaller_than_pretty_serialization() {
    let document = sample_document();

    let pretty = serialize_document(
        &document,
        &DocumentSaveOptions {
            pretty: true,
            ..Default::default()
        },
    )
    .unwrap();

    let compact = serialize_document(
        &document,
        &DocumentSaveOptions {
            pretty: false,
            ..Default::default()
        },
    )
    .unwrap();

    assert!(compact.len() < pretty.len());
}

#[test]
fn invalid_document_is_rejected() {
    let mut document = sample_document();
    document.pages.push(document.pages[0].clone());

    let result = serialize_document(&document, &DocumentSaveOptions::default());

    assert!(matches!(result, Err(DocumentSaveError::Integrity(_))));
}

#[test]
fn invalid_document_does_not_modify_writer() {
    let mut document = sample_document();
    document.pages.push(document.pages[0].clone());

    let mut output = b"existing data".to_vec();

    let result = save_document_to_writer(&document, &mut output, &DocumentSaveOptions::default());

    assert!(matches!(result, Err(DocumentSaveError::Integrity(_))));
    assert_eq!(output, b"existing data");
}

#[test]
fn serialized_size_limit_is_enforced() {
    let document = sample_document();

    let result = serialize_document(
        &document,
        &DocumentSaveOptions {
            pretty: true,
            max_file_size: 16,
        },
    );

    assert!(matches!(
        result,
        Err(DocumentSaveError::FileTooLarge { limit: 16 })
    ));
}

#[test]
fn invalid_size_limit_is_rejected() {
    let document = sample_document();

    let result = serialize_document(
        &document,
        &DocumentSaveOptions {
            pretty: true,
            max_file_size: 0,
        },
    );

    assert!(matches!(result, Err(DocumentSaveError::InvalidOptions(_))));
}

#[test]
fn writer_io_failure_is_reported() {
    let document = sample_document();
    let mut writer = FailingWriter;

    let result = save_document_to_writer(&document, &mut writer, &DocumentSaveOptions::default());

    assert!(matches!(result, Err(DocumentSaveError::Io(_))));
}

#[test]
fn save_to_path_roundtrips_document() {
    let document = sample_document();

    let path = std::env::temp_dir().join(format!(
        "morivis-document-save-{}.json",
        uuid::Uuid::new_v4()
    ));

    save_document_to_path(&document, &path, &DocumentSaveOptions::default())
        .expect("Saving to path should succeed");

    let bytes = std::fs::read(&path).expect("Saved file should be readable");
    let restored: Document = serde_json::from_slice(&bytes).expect("Saved JSON should deserialize");

    assert_eq!(document, restored);

    std::fs::remove_file(path).expect("Temporary file should be removed");
}

#[test]
fn invalid_document_does_not_truncate_existing_file() {
    let mut document = sample_document();
    document.pages.push(document.pages[0].clone());

    let path = std::env::temp_dir().join(format!(
        "morivis-document-invalid-save-{}.json",
        uuid::Uuid::new_v4()
    ));

    let original = b"preserve existing contents";
    std::fs::write(&path, original).unwrap();

    let result = save_document_to_path(&document, &path, &DocumentSaveOptions::default());

    assert!(matches!(result, Err(DocumentSaveError::Integrity(_))));
    assert_eq!(std::fs::read(&path).unwrap(), original);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn atomic_save_creates_and_roundtrips_document() {
    use morivis_document::save_document_atomically;

    let document = sample_document();
    let path = std::env::temp_dir().join(format!(
        "morivis-document-atomic-{}.json",
        uuid::Uuid::new_v4()
    ));

    save_document_atomically(&document, &path, &DocumentSaveOptions::default())
        .expect("Atomic save should succeed");

    let bytes = std::fs::read(&path).expect("Saved file should be readable");
    let restored: Document = serde_json::from_slice(&bytes).expect("Saved JSON should deserialize");

    assert_eq!(document, restored);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn atomic_save_replaces_existing_file() {
    use morivis_document::save_document_atomically;

    let document = sample_document();
    let path = std::env::temp_dir().join(format!(
        "morivis-document-atomic-replace-{}.json",
        uuid::Uuid::new_v4()
    ));

    std::fs::write(&path, b"old document").unwrap();

    save_document_atomically(&document, &path, &DocumentSaveOptions::default())
        .expect("Atomic replacement should succeed");

    let bytes = std::fs::read(&path).unwrap();
    let restored: Document = serde_json::from_slice(&bytes).unwrap();

    assert_eq!(document, restored);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn atomic_save_preserves_existing_file_when_validation_fails() {
    use morivis_document::save_document_atomically;

    let mut document = sample_document();
    document.pages.push(document.pages[0].clone());

    let path = std::env::temp_dir().join(format!(
        "morivis-document-atomic-invalid-{}.json",
        uuid::Uuid::new_v4()
    ));

    let original = b"preserve this document";
    std::fs::write(&path, original).unwrap();

    let result = save_document_atomically(&document, &path, &DocumentSaveOptions::default());

    assert!(matches!(result, Err(DocumentSaveError::Integrity(_))));
    assert_eq!(std::fs::read(&path).unwrap(), original);

    std::fs::remove_file(path).unwrap();
}

#[test]
fn atomic_save_cleans_temporary_file_when_replacement_fails() {
    use morivis_document::save_document_atomically;

    let directory = std::env::temp_dir().join(format!(
        "morivis-document-atomic-failure-{}",
        uuid::Uuid::new_v4()
    ));

    std::fs::create_dir_all(&directory).unwrap();

    // Replacing a non-empty directory with a file must fail.
    let destination = directory.join("document.json");
    std::fs::create_dir(&destination).unwrap();
    std::fs::write(destination.join("keep.txt"), b"keep").unwrap();

    let result = save_document_atomically(
        &sample_document(),
        &destination,
        &DocumentSaveOptions::default(),
    );

    assert!(matches!(result, Err(DocumentSaveError::Io(_))));
    assert!(destination.is_dir());
    assert_eq!(
        std::fs::read(destination.join("keep.txt")).unwrap(),
        b"keep"
    );

    let leftovers: Vec<_> = std::fs::read_dir(&directory)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".tmp"))
        .collect();

    assert!(leftovers.is_empty(), "Temporary files should be cleaned up");

    std::fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn atomic_save_preserves_existing_unix_permissions() {
    use morivis_document::save_document_atomically;
    use std::os::unix::fs::PermissionsExt;

    for mode in [0o600, 0o640] {
        let path = std::env::temp_dir().join(format!(
            "morivis-document-permissions-{}.json",
            uuid::Uuid::new_v4()
        ));

        std::fs::write(&path, b"old document").unwrap();

        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();

        save_document_atomically(&sample_document(), &path, &DocumentSaveOptions::default())
            .expect("Atomic save should preserve existing permissions");

        let actual_mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o7777;

        assert_eq!(actual_mode, mode);

        std::fs::remove_file(path).unwrap();
    }
}

#[cfg(unix)]
#[test]
fn atomic_save_replaces_symlink_without_modifying_its_target() {
    use morivis_document::save_document_atomically;
    use std::os::unix::fs::symlink;

    let directory =
        std::env::temp_dir().join(format!("morivis-document-symlink-{}", uuid::Uuid::new_v4()));

    std::fs::create_dir_all(&directory).unwrap();

    let target = directory.join("target.json");
    let destination = directory.join("document.json");

    let original_target = b"target must remain unchanged";
    std::fs::write(&target, original_target).unwrap();
    symlink(&target, &destination).unwrap();

    let document = sample_document();

    save_document_atomically(&document, &destination, &DocumentSaveOptions::default())
        .expect("Atomic save should replace the symlink entry");

    let destination_metadata = std::fs::symlink_metadata(&destination).unwrap();

    assert!(
        destination_metadata.file_type().is_file(),
        "Destination should now be a regular file"
    );

    assert_eq!(
        std::fs::read(&target).unwrap(),
        original_target,
        "Symlink target must remain unchanged"
    );

    let restored: Document = serde_json::from_slice(&std::fs::read(&destination).unwrap()).unwrap();

    assert_eq!(restored, document);

    std::fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn atomic_save_creates_new_file_with_default_permissions() {
    use morivis_document::save_document_atomically;

    let path = std::env::temp_dir().join(format!(
        "morivis-document-new-permissions-{}.json",
        uuid::Uuid::new_v4()
    ));

    save_document_atomically(&sample_document(), &path, &DocumentSaveOptions::default())
        .expect("Atomic save should create a new file");

    assert!(path.is_file());

    std::fs::remove_file(path).unwrap();
}

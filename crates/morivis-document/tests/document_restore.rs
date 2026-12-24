use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use morivis_document::{
    Document, DocumentBackupError, DocumentLoadError, DocumentLoadOptions, DocumentRestoreError,
    DocumentRestoreOptions, load_document_backup, restore_document_backup,
};

fn temporary_project(label: &str) -> (PathBuf, PathBuf) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let directory = std::env::temp_dir().join(format!(
        "morivis-restore-{label}-{}-{nonce}",
        std::process::id()
    ));

    std::fs::create_dir_all(&directory).unwrap();

    let document_path = directory.join("Project.morui");

    (directory, document_path)
}

fn backup_directory(document_path: &std::path::Path) -> PathBuf {
    let mut name = document_path.file_name().unwrap().to_os_string();
    name.push(".backups");
    document_path.parent().unwrap().join(name)
}

fn write_valid_backup(path: &std::path::Path, document: &Document) -> Vec<u8> {
    let mut bytes = serde_json::to_vec_pretty(document).unwrap();
    bytes.push(b'\n');
    std::fs::write(path, &bytes).unwrap();
    bytes
}

#[test]
fn restore_preserves_exact_bytes_and_backs_up_previous_destination() {
    let (directory, destination) = temporary_project("roundtrip");
    let source_backup = directory.join("selected.backup");

    let old_document = Document::new("Old document");
    let old_bytes = write_valid_backup(&destination, &old_document);

    let restored_document = Document::new("Restored document");
    let restored_bytes = write_valid_backup(&source_backup, &restored_document);

    let info = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    )
    .unwrap();

    assert_eq!(std::fs::read(&destination).unwrap(), restored_bytes);
    assert_eq!(info.restored_size, restored_bytes.len() as u64);
    assert_eq!(info.source_backup, source_backup);
    assert_eq!(info.destination, destination);

    let previous_backup = info
        .previous_backup
        .expect("Existing destination must be backed up");

    assert_eq!(std::fs::read(&previous_backup.path).unwrap(), old_bytes);

    let previous_document =
        load_document_backup(&previous_backup.path, &DocumentLoadOptions::default()).unwrap();

    assert_eq!(previous_document, old_document);

    let restored = load_document_backup(&destination, &DocumentLoadOptions::default()).unwrap();

    assert_eq!(restored, restored_document);

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn invalid_backup_does_not_modify_destination_or_create_previous_backup() {
    let (directory, destination) = temporary_project("invalid-backup");
    let source_backup = directory.join("corrupt.backup");

    let old_document = Document::new("Must remain unchanged");
    let old_bytes = serde_json::to_vec(&old_document).unwrap();

    std::fs::write(&destination, &old_bytes).unwrap();
    std::fs::write(&source_backup, b"{ invalid json }").unwrap();

    let result = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(
        result,
        Err(DocumentRestoreError::Load(DocumentLoadError::InvalidJson(
            _
        )))
    ));

    assert_eq!(std::fs::read(&destination).unwrap(), old_bytes);
    assert!(!backup_directory(&destination).exists());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn restore_aborts_if_previous_version_backup_cannot_be_created() {
    let (directory, destination) = temporary_project("backup-failure");
    let source_backup = directory.join("selected.backup");

    let old_document = Document::new("Original destination");
    let old_bytes = serde_json::to_vec(&old_document).unwrap();
    std::fs::write(&destination, &old_bytes).unwrap();

    let new_document = Document::new("Must not be restored");
    write_valid_backup(&source_backup, &new_document);

    // Prevent creation of the .backups directory.
    std::fs::write(backup_directory(&destination), b"not a directory").unwrap();

    let result = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(
        result,
        Err(DocumentRestoreError::Backup(
            DocumentBackupError::InvalidBackupDirectory
        ))
    ));

    assert_eq!(std::fs::read(&destination).unwrap(), old_bytes);

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn restore_creates_missing_destination_without_previous_backup() {
    let (directory, destination) = temporary_project("missing-destination");
    let source_backup = directory.join("selected.backup");

    let document = Document::new("New destination");
    let expected_bytes = write_valid_backup(&source_backup, &document);

    assert!(!destination.exists());

    let info = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    )
    .unwrap();

    assert_eq!(std::fs::read(&destination).unwrap(), expected_bytes);
    assert!(info.previous_backup.is_none());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn restore_rejects_backup_exceeding_loading_limit() {
    let (directory, destination) = temporary_project("size-limit");
    let source_backup = directory.join("large.backup");

    let old_document = Document::new("Original");
    let old_bytes = serde_json::to_vec(&old_document).unwrap();
    std::fs::write(&destination, &old_bytes).unwrap();

    let new_document = Document::new("Larger restored document");
    write_valid_backup(&source_backup, &new_document);

    let options = DocumentRestoreOptions {
        load_options: DocumentLoadOptions {
            max_file_size: 8,
            ..Default::default()
        },
        ..Default::default()
    };

    let result = restore_document_backup(&source_backup, &destination, &options);

    assert!(matches!(
        result,
        Err(DocumentRestoreError::Load(
            DocumentLoadError::FileTooLarge { limit: 8 }
        ))
    ));

    assert_eq!(std::fs::read(&destination).unwrap(), old_bytes);
    assert!(!backup_directory(&destination).exists());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn restore_rejects_source_and_destination_that_are_identical() {
    let (directory, destination) = temporary_project("same-path");

    let document = Document::new("Same path");
    write_valid_backup(&destination, &document);

    let result = restore_document_backup(
        &destination,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(result, Err(DocumentRestoreError::InvalidPath(_))));

    assert!(!backup_directory(&destination).exists());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn restore_rejects_document_with_integrity_errors() {
    let (directory, destination) = temporary_project("integrity");
    let source_backup = directory.join("invalid-integrity.backup");

    let mut invalid_document = Document::new("Invalid format");
    invalid_document.format_version = 0;

    write_valid_backup(&source_backup, &invalid_document);

    let result = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(
        result,
        Err(DocumentRestoreError::Load(DocumentLoadError::Integrity(_)))
    ));

    assert!(!destination.exists());

    std::fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn restore_rejects_destination_symlink_alias_of_backup() {
    use std::os::unix::fs::symlink;

    let (directory, destination) = temporary_project("symlink-alias");
    let source_backup = directory.join("selected.backup");
    let expected_bytes = write_valid_backup(
        &source_backup,
        &Document::new("Symlink alias must be rejected"),
    );
    symlink(&source_backup, &destination).unwrap();

    let result = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(result, Err(DocumentRestoreError::InvalidPath(_))));
    assert!(
        std::fs::symlink_metadata(&destination)
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(std::fs::read(&source_backup).unwrap(), expected_bytes);

    std::fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn restore_rejects_destination_hard_link_alias_of_backup() {
    let (directory, destination) = temporary_project("hard-link-alias");
    let source_backup = directory.join("selected.backup");
    let expected_bytes = write_valid_backup(
        &source_backup,
        &Document::new("Hard-link alias must be rejected"),
    );
    std::fs::hard_link(&source_backup, &destination).unwrap();

    let result = restore_document_backup(
        &source_backup,
        &destination,
        &DocumentRestoreOptions::default(),
    );

    assert!(matches!(result, Err(DocumentRestoreError::InvalidPath(_))));
    assert_eq!(std::fs::read(&source_backup).unwrap(), expected_bytes);
    assert_eq!(std::fs::read(&destination).unwrap(), expected_bytes);

    std::fs::remove_dir_all(directory).unwrap();
}

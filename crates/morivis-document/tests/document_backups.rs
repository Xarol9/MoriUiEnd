use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use morivis_document::{
    Document, DocumentBackupError, DocumentBackupOptions, DocumentLoadError, DocumentLoadOptions,
    create_document_backup, list_document_backups, load_document_backup,
};

fn temporary_project(label: &str) -> (PathBuf, PathBuf) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let directory = std::env::temp_dir().join(format!(
        "morivis-backup-{label}-{}-{nonce}",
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

#[test]
fn creates_byte_for_byte_backup_and_loads_document() {
    let (directory, document_path) = temporary_project("roundtrip");

    let document = Document::new("Backup roundtrip");
    let mut original_bytes = serde_json::to_vec_pretty(&document).unwrap();
    original_bytes.push(b'\n');

    std::fs::write(&document_path, &original_bytes).unwrap();

    let info = create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    assert_eq!(std::fs::read(&info.path).unwrap(), original_bytes);
    assert_eq!(info.size, original_bytes.len() as u64);
    assert_eq!(
        info.path.parent(),
        Some(backup_directory(&document_path).as_path())
    );
    assert!(info.created_at <= SystemTime::now());

    let restored = load_document_backup(&info.path, &DocumentLoadOptions::default()).unwrap();

    assert_eq!(restored, document);

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn lists_backups_newest_first_and_ignores_unrelated_files() {
    let (directory, document_path) = temporary_project("listing");

    let document = Document::new("Backup listing");
    std::fs::write(&document_path, serde_json::to_vec(&document).unwrap()).unwrap();

    let first = create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    let second = create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    let backup_dir = backup_directory(&document_path);
    std::fs::write(backup_dir.join("notes.txt"), b"not a backup").unwrap();
    std::fs::write(backup_dir.join("backup-invalid.backup"), b"invalid name").unwrap();
    std::fs::create_dir(backup_dir.join("unrelated-directory")).unwrap();

    let backups = list_document_backups(&document_path).unwrap();

    assert_eq!(backups.len(), 2);
    assert!(
        backups[0].created_at >= backups[1].created_at,
        "Backups should be ordered newest first"
    );

    let listed_paths: Vec<_> = backups.iter().map(|item| &item.path).collect();
    assert!(listed_paths.contains(&&first.path));
    assert!(listed_paths.contains(&&second.path));

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_backup_directory_returns_empty_list() {
    let (directory, document_path) = temporary_project("empty-list");

    let backups = list_document_backups(&document_path).unwrap();

    assert!(backups.is_empty());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rejects_source_exceeding_backup_size_limit() {
    let (directory, document_path) = temporary_project("size-limit");
    std::fs::write(&document_path, b"12345").unwrap();

    let options = DocumentBackupOptions { max_file_size: 4 };

    let result = create_document_backup(&document_path, &options);

    assert!(matches!(
        result,
        Err(DocumentBackupError::FileTooLarge { limit: 4 })
    ));

    assert!(!backup_directory(&document_path).exists());

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rejects_invalid_backup_options() {
    let (directory, document_path) = temporary_project("invalid-options");
    std::fs::write(&document_path, b"{}").unwrap();

    let options = DocumentBackupOptions { max_file_size: 0 };

    let result = create_document_backup(&document_path, &options);

    assert!(matches!(
        result,
        Err(DocumentBackupError::InvalidOptions(_))
    ));

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rejects_backup_directory_that_is_not_a_directory() {
    let (directory, document_path) = temporary_project("invalid-directory");

    let document = Document::new("Invalid backup directory");
    std::fs::write(&document_path, serde_json::to_vec(&document).unwrap()).unwrap();

    let backup_dir = backup_directory(&document_path);
    std::fs::write(&backup_dir, b"not a directory").unwrap();

    let result = create_document_backup(&document_path, &DocumentBackupOptions::default());

    assert!(matches!(
        result,
        Err(DocumentBackupError::InvalidBackupDirectory)
    ));

    std::fs::remove_dir_all(directory).unwrap();
}

#[test]
fn backup_loader_rejects_invalid_json() {
    let (directory, _) = temporary_project("invalid-json");
    let backup_path = directory.join("corrupt.backup");

    std::fs::write(&backup_path, b"{ invalid json }").unwrap();

    let result = load_document_backup(&backup_path, &DocumentLoadOptions::default());

    assert!(matches!(result, Err(DocumentLoadError::InvalidJson(_))));

    std::fs::remove_dir_all(directory).unwrap();
}

#[cfg(unix)]
#[test]
fn newly_created_backup_directory_and_files_are_private() {
    use std::os::unix::fs::PermissionsExt;

    let (directory, document_path) = temporary_project("permissions");

    let document = Document::new("Backup permissions");
    std::fs::write(&document_path, serde_json::to_vec(&document).unwrap()).unwrap();

    let info = create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    let directory_mode = std::fs::metadata(backup_directory(&document_path))
        .unwrap()
        .permissions()
        .mode()
        & 0o777;

    let file_mode = std::fs::metadata(&info.path).unwrap().permissions().mode() & 0o777;

    assert_eq!(directory_mode & 0o077, 0);
    assert_eq!(file_mode & 0o077, 0);

    std::fs::remove_dir_all(directory).unwrap();
}

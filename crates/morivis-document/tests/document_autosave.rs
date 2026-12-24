use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use morivis_document::{
    Document, DocumentAutosaveError, DocumentAutosaveOptions, DocumentLoadError,
    DocumentLoadOptions, create_autosave_snapshot, find_latest_valid_autosave_snapshot,
    list_autosave_snapshots, load_autosave_snapshot, prune_autosave_snapshots,
};

fn temporary_recovery_directory(label: &str) -> (PathBuf, PathBuf) {
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let root = std::env::temp_dir().join(format!(
        "morivis-autosave-{label}-{}-{nonce}",
        std::process::id()
    ));

    std::fs::create_dir_all(&root).unwrap();

    let recovery = root.join("recovery");

    (root, recovery)
}

#[test]
fn creates_and_loads_autosave_snapshot() {
    let (root, recovery) = temporary_recovery_directory("roundtrip");

    let document = Document::new("Autosave roundtrip");

    let info = create_autosave_snapshot(
        &document,
        42,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    assert!(info.path.is_file());
    assert_eq!(info.revision, 42);
    assert!(info.size > 0);

    let loaded = load_autosave_snapshot(&info.path, &DocumentLoadOptions::default()).unwrap();

    assert_eq!(loaded, document);

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn lists_snapshots_newest_first_and_ignores_unrelated_entries() {
    let (root, recovery) = temporary_recovery_directory("listing");

    let document = Document::new("Autosave listing");

    let first =
        create_autosave_snapshot(&document, 1, &recovery, &DocumentAutosaveOptions::default())
            .unwrap();

    std::thread::sleep(Duration::from_millis(2));

    let second =
        create_autosave_snapshot(&document, 2, &recovery, &DocumentAutosaveOptions::default())
            .unwrap();

    std::fs::write(recovery.join("notes.txt"), b"unrelated").unwrap();
    std::fs::write(recovery.join(".autosave-incomplete.tmp"), b"partial").unwrap();
    std::fs::create_dir(recovery.join("unrelated-directory")).unwrap();

    let snapshots = list_autosave_snapshots(&recovery).unwrap();

    assert_eq!(snapshots.len(), 2);
    assert_eq!(snapshots[0].path, second.path);
    assert_eq!(snapshots[1].path, first.path);

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn missing_recovery_directory_returns_empty_list() {
    let (root, recovery) = temporary_recovery_directory("empty");

    let snapshots = list_autosave_snapshots(&recovery).unwrap();

    assert!(snapshots.is_empty());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn prune_retains_only_the_newest_snapshots() {
    let (root, recovery) = temporary_recovery_directory("prune");

    let document = Document::new("Autosave retention");

    let mut created = Vec::new();

    for revision in 1..=4 {
        let info = create_autosave_snapshot(
            &document,
            revision,
            &recovery,
            &DocumentAutosaveOptions::default(),
        )
        .unwrap();

        created.push(info);
        std::thread::sleep(Duration::from_millis(2));
    }

    let removed = prune_autosave_snapshots(&recovery, 2).unwrap();

    assert_eq!(removed, 2);

    let remaining = list_autosave_snapshots(&recovery).unwrap();

    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].path, created[3].path);
    assert_eq!(remaining[1].path, created[2].path);

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_invalid_autosave_options() {
    let (root, recovery) = temporary_recovery_directory("invalid-options");

    let document = Document::new("Invalid options");

    let options = DocumentAutosaveOptions {
        max_file_size: 0,
        ..Default::default()
    };

    let result = create_autosave_snapshot(&document, 1, &recovery, &options);

    assert!(matches!(
        result,
        Err(DocumentAutosaveError::InvalidOptions(_))
    ));

    let options = DocumentAutosaveOptions {
        max_snapshots: 0,
        ..Default::default()
    };

    let result = create_autosave_snapshot(&document, 1, &recovery, &options);

    assert!(matches!(
        result,
        Err(DocumentAutosaveError::InvalidOptions(_))
    ));

    assert!(!recovery.exists());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_document_exceeding_autosave_size_limit() {
    let (root, recovery) = temporary_recovery_directory("size-limit");

    let document = Document::new("Document exceeds tiny autosave limit");

    let options = DocumentAutosaveOptions {
        max_file_size: 8,
        ..Default::default()
    };

    let result = create_autosave_snapshot(&document, 1, &recovery, &options);

    assert!(matches!(
        result,
        Err(DocumentAutosaveError::Save(error))
            if matches!(error.as_ref(), morivis_document::DocumentSaveError::FileTooLarge { limit: 8 })
    ));

    assert!(!recovery.exists());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn rejects_invalid_recovery_directory() {
    let (root, recovery) = temporary_recovery_directory("invalid-directory");

    std::fs::write(&recovery, b"not a directory").unwrap();

    let document = Document::new("Invalid directory");

    let result =
        create_autosave_snapshot(&document, 1, &recovery, &DocumentAutosaveOptions::default());

    assert!(matches!(
        result,
        Err(DocumentAutosaveError::InvalidRecoveryDirectory)
    ));

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn loader_rejects_corrupt_autosave_snapshot() {
    let (root, recovery) = temporary_recovery_directory("corrupt");

    std::fs::create_dir_all(&recovery).unwrap();

    let corrupt = recovery.join("corrupt.recovery");
    std::fs::write(&corrupt, b"{ invalid json }").unwrap();

    let result = load_autosave_snapshot(&corrupt, &DocumentLoadOptions::default());

    assert!(matches!(result, Err(DocumentLoadError::InvalidJson(_))));

    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn recovery_directory_is_private() {
    use std::os::unix::fs::PermissionsExt;

    let (root, recovery) = temporary_recovery_directory("permissions");

    let document = Document::new("Private autosave");

    create_autosave_snapshot(&document, 1, &recovery, &DocumentAutosaveOptions::default()).unwrap();

    let mode = std::fs::metadata(&recovery).unwrap().permissions().mode() & 0o777;

    assert_eq!(mode, 0o700);

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn create_snapshot_enforces_automatic_retention() {
    let (root, recovery) = temporary_recovery_directory("automatic-retention");

    let document = Document::new("Automatic autosave retention");

    let options = DocumentAutosaveOptions {
        max_snapshots: 2,
        ..Default::default()
    };

    let mut created = Vec::new();

    for revision in 1..=4 {
        let info = create_autosave_snapshot(&document, revision, &recovery, &options).unwrap();

        created.push(info);
        std::thread::sleep(Duration::from_millis(2));
    }

    let remaining = list_autosave_snapshots(&recovery).unwrap();

    assert_eq!(remaining.len(), 2);
    assert_eq!(remaining[0].revision, 4);
    assert_eq!(remaining[1].revision, 3);

    assert!(!created[0].path.exists());
    assert!(!created[1].path.exists());
    assert!(created[2].path.is_file());
    assert!(created[3].path.is_file());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_discovery_returns_empty_report_for_missing_directory() {
    let (root, recovery) = temporary_recovery_directory("discovery-empty");

    let report =
        find_latest_valid_autosave_snapshot(&recovery, &DocumentLoadOptions::default()).unwrap();

    assert!(report.recovered.is_none());
    assert!(report.rejected_snapshots.is_empty());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_discovery_returns_newest_valid_snapshot() {
    let (root, recovery) = temporary_recovery_directory("discovery-newest");

    let first_document = Document::new("First recovery");
    let second_document = Document::new("Second recovery");

    create_autosave_snapshot(
        &first_document,
        10,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::thread::sleep(Duration::from_millis(2));

    let second_info = create_autosave_snapshot(
        &second_document,
        20,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    let report =
        find_latest_valid_autosave_snapshot(&recovery, &DocumentLoadOptions::default()).unwrap();

    let recovered = report.recovered.expect("expected a valid snapshot");

    assert_eq!(recovered.info.path, second_info.path);
    assert_eq!(recovered.info.revision, 20);
    assert_eq!(recovered.document, second_document);
    assert!(report.rejected_snapshots.is_empty());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_discovery_skips_corrupt_newest_snapshot() {
    let (root, recovery) = temporary_recovery_directory("discovery-fallback");

    let older_document = Document::new("Older valid recovery");
    let newer_document = Document::new("Newer corrupt recovery");

    let older_info = create_autosave_snapshot(
        &older_document,
        10,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::thread::sleep(Duration::from_millis(2));

    let newer_info = create_autosave_snapshot(
        &newer_document,
        20,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::fs::write(&newer_info.path, b"{ invalid json }").unwrap();

    let report =
        find_latest_valid_autosave_snapshot(&recovery, &DocumentLoadOptions::default()).unwrap();

    let recovered = report.recovered.expect("expected older valid snapshot");

    assert_eq!(recovered.info.path, older_info.path);
    assert_eq!(recovered.document, older_document);

    assert_eq!(report.rejected_snapshots.len(), 1);
    assert_eq!(report.rejected_snapshots[0].info.path, newer_info.path);
    assert!(matches!(
        report.rejected_snapshots[0].error,
        DocumentLoadError::InvalidJson(_)
    ));

    // Discovery must not delete or modify either snapshot.
    assert!(older_info.path.is_file());
    assert!(newer_info.path.is_file());

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_discovery_reports_all_corrupt_snapshots() {
    let (root, recovery) = temporary_recovery_directory("discovery-all-corrupt");

    let first = create_autosave_snapshot(
        &Document::new("First corrupt"),
        1,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::thread::sleep(Duration::from_millis(2));

    let second = create_autosave_snapshot(
        &Document::new("Second corrupt"),
        2,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::fs::write(&first.path, b"{ invalid json }").unwrap();
    std::fs::write(&second.path, b"{ invalid json }").unwrap();

    let report =
        find_latest_valid_autosave_snapshot(&recovery, &DocumentLoadOptions::default()).unwrap();

    assert!(report.recovered.is_none());
    assert_eq!(report.rejected_snapshots.len(), 2);

    assert_eq!(report.rejected_snapshots[0].info.path, second.path);
    assert_eq!(report.rejected_snapshots[1].info.path, first.path);

    for rejected in &report.rejected_snapshots {
        assert!(matches!(rejected.error, DocumentLoadError::InvalidJson(_)));
        assert!(rejected.info.path.is_file());
    }

    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn recovery_discovery_does_not_remove_rejected_snapshots() {
    let (root, recovery) = temporary_recovery_directory("discovery-preserves-files");

    let info = create_autosave_snapshot(
        &Document::new("Corrupt but preserved"),
        1,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    std::fs::write(&info.path, b"not json").unwrap();

    let report =
        find_latest_valid_autosave_snapshot(&recovery, &DocumentLoadOptions::default()).unwrap();

    assert!(report.recovered.is_none());
    assert_eq!(report.rejected_snapshots.len(), 1);
    assert!(info.path.is_file());

    let remaining = list_autosave_snapshots(&recovery).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].path, info.path);

    std::fs::remove_dir_all(root).unwrap();
}

#[cfg(unix)]
#[test]
fn existing_recovery_directory_permissions_are_preserved() {
    use std::os::unix::fs::PermissionsExt;

    let (root, recovery) = temporary_recovery_directory("existing-permissions");
    std::fs::create_dir_all(&recovery).unwrap();
    std::fs::set_permissions(&recovery, std::fs::Permissions::from_mode(0o750)).unwrap();

    create_autosave_snapshot(
        &Document::new("Existing recovery directory"),
        1,
        &recovery,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    let mode = std::fs::metadata(&recovery).unwrap().permissions().mode() & 0o7777;
    assert_eq!(
        mode, 0o750,
        "Existing directory permissions must not be changed"
    );

    std::fs::remove_dir_all(root).unwrap();
}

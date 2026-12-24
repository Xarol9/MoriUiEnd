use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use morivis_document::{
    Document, DocumentAutosaveOptions, DocumentBackupOptions, DocumentLoadOptions,
    StartupRecoveryCoordinator, StartupRecoveryOptions, StartupRecoverySource,
    create_autosave_snapshot, create_document_backup,
};

static NEXT_ID: AtomicU64 = AtomicU64::new(1);

fn temporary_directory(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "mue-startup-recovery-{label}-{}-{nanos}-{id}",
        std::process::id()
    ));

    fs::create_dir_all(&path).unwrap();
    path
}

fn write_document(path: &PathBuf, document: &Document) {
    let bytes = serde_json::to_vec(document).unwrap();
    fs::write(path, bytes).unwrap();
}

#[test]
fn discovers_valid_backup_and_autosave_candidates() {
    let directory = temporary_directory("both-sources");
    let document_path = directory.join("project.morui");
    let autosave_directory = directory.join("autosaves");

    let document = Document::new("Startup recovery");
    write_document(&document_path, &document);

    create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    create_autosave_snapshot(
        &document,
        12,
        &autosave_directory,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    let coordinator = StartupRecoveryCoordinator::new(
        &document_path,
        &autosave_directory,
        StartupRecoveryOptions::default(),
    );

    let report = coordinator.discover().unwrap();

    assert_eq!(report.candidate_count(), 2);
    assert_eq!(report.rejected_count(), 0);

    assert!(
        report
            .candidates
            .iter()
            .any(|candidate| { candidate.source == StartupRecoverySource::Backup })
    );

    assert!(report.candidates.iter().any(|candidate| {
        candidate.source == StartupRecoverySource::Autosave
            && candidate.autosave_revision == Some(12)
    }));

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn preserves_valid_candidates_when_an_autosave_snapshot_is_corrupt() {
    let directory = temporary_directory("corrupt-autosave");
    let document_path = directory.join("project.morui");
    let autosave_directory = directory.join("autosaves");

    let document = Document::new("Corrupt autosave test");
    write_document(&document_path, &document);

    create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    let autosave = create_autosave_snapshot(
        &document,
        3,
        &autosave_directory,
        &DocumentAutosaveOptions::default(),
    )
    .unwrap();

    fs::write(&autosave.path, b"this is not valid document JSON").unwrap();

    let coordinator = StartupRecoveryCoordinator::new(
        &document_path,
        &autosave_directory,
        StartupRecoveryOptions::default(),
    );

    let report = coordinator.discover().unwrap();

    assert_eq!(report.candidate_count(), 1);
    assert_eq!(report.rejected_count(), 1);
    assert_eq!(report.candidates[0].source, StartupRecoverySource::Backup);
    assert_eq!(report.rejected[0].source, StartupRecoverySource::Autosave);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn source_listing_failure_does_not_block_other_recovery_sources() {
    let directory = temporary_directory("source-error");
    let document_path = directory.join("project.morui");
    let autosave_directory = directory.join("autosaves-is-a-file");

    let document = Document::new("Independent source test");
    write_document(&document_path, &document);

    create_document_backup(&document_path, &DocumentBackupOptions::default()).unwrap();

    fs::write(&autosave_directory, b"not a directory").unwrap();

    let coordinator = StartupRecoveryCoordinator::new(
        &document_path,
        &autosave_directory,
        StartupRecoveryOptions::default(),
    );

    let report = coordinator.discover().unwrap();

    assert_eq!(report.candidate_count(), 1);
    assert_eq!(report.candidates[0].source, StartupRecoverySource::Backup);
    assert_eq!(report.source_errors.len(), 1);

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_recovery_sources_produce_an_empty_report() {
    let directory = temporary_directory("missing-sources");
    let document_path = directory.join("missing-project.morui");
    let autosave_directory = directory.join("missing-autosaves");

    let coordinator = StartupRecoveryCoordinator::new(
        &document_path,
        &autosave_directory,
        StartupRecoveryOptions::default(),
    );

    let report = coordinator.discover().unwrap();

    assert!(report.is_empty());
    assert_eq!(report.candidate_count(), 0);
    assert_eq!(report.rejected_count(), 0);
    assert!(report.source_errors.is_empty());

    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn rejects_invalid_load_options() {
    let directory = temporary_directory("invalid-options");
    let document_path = directory.join("project.morui");
    let autosave_directory = directory.join("autosaves");

    let options = StartupRecoveryOptions {
        load_options: DocumentLoadOptions {
            max_file_size: 0,
            ..DocumentLoadOptions::default()
        },
    };

    let coordinator = StartupRecoveryCoordinator::new(&document_path, &autosave_directory, options);

    assert!(coordinator.discover().is_err());

    fs::remove_dir_all(directory).unwrap();
}

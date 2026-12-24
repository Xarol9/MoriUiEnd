//! Autosave snapshot creation, listing, loading and retention.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io;
use std::path::Path;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

use uuid::Uuid;

use crate::document::Document;
use crate::loading::{DocumentLoadOptions, DocumentLoadResult, load_document_from_path};
use crate::saving::{
    DocumentSaveError, DocumentSaveOptions, save_bytes_atomically, serialize_document,
};

use super::error::{DocumentAutosaveError, DocumentAutosaveResult};
use super::info::DocumentAutosaveInfo;
use super::options::DocumentAutosaveOptions;

const SNAPSHOT_PREFIX: &str = "autosave-";
const SNAPSHOT_EXTENSION: &str = ".recovery";

fn sync_directory(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        File::open(path)?.sync_all()
    }

    #[cfg(windows)]
    {
        // Snapshot publication uses the existing atomic writer with
        // MOVEFILE_WRITE_THROUGH on Windows.
        let _ = path;
        Ok(())
    }

    #[cfg(not(any(unix, windows)))]
    {
        let _ = path;
        Ok(())
    }
}

fn create_recovery_directory(path: &Path) -> io::Result<()> {
    #[cfg(unix)]
    {
        let mut builder = fs::DirBuilder::new();
        builder.mode(0o700);
        builder.create(path)
    }

    #[cfg(not(unix))]
    {
        fs::create_dir(path)
    }
}

fn ensure_recovery_directory(path: &Path) -> DocumentAutosaveResult<()> {
    let created = match create_recovery_directory(path) {
        Ok(()) => true,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };

    let metadata = fs::symlink_metadata(path)?;

    if !metadata.file_type().is_dir() {
        return Err(DocumentAutosaveError::InvalidRecoveryDirectory);
    }

    // Newly created recovery directories are private through DirBuilder::mode(0o700).
    // Existing directories are caller-owned, so their permissions are never changed here.

    if created {
        let parent = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));

        sync_directory(parent)?;
    }

    Ok(())
}

fn snapshot_name(revision: u64, created_at: SystemTime) -> DocumentAutosaveResult<String> {
    let elapsed = created_at.duration_since(UNIX_EPOCH).map_err(|_| {
        DocumentAutosaveError::InvalidOptions("System clock is before the Unix epoch")
    })?;

    Ok(format!(
        "{SNAPSHOT_PREFIX}{:020}-{:09}-{:020}-{}{SNAPSHOT_EXTENSION}",
        elapsed.as_secs(),
        elapsed.subsec_nanos(),
        revision,
        Uuid::new_v4()
    ))
}

fn parse_snapshot_name(name: &str) -> Option<(SystemTime, u64)> {
    let remainder = name.strip_prefix(SNAPSHOT_PREFIX)?;
    let mut parts = remainder.splitn(4, '-');

    let seconds = parts.next()?.parse::<u64>().ok()?;
    let nanoseconds = parts.next()?.parse::<u32>().ok()?;
    let revision = parts.next()?.parse::<u64>().ok()?;
    let uuid = parts.next()?.strip_suffix(SNAPSHOT_EXTENSION)?;

    if nanoseconds >= 1_000_000_000 {
        return None;
    }

    Uuid::parse_str(uuid).ok()?;

    let created_at = UNIX_EPOCH.checked_add(Duration::new(seconds, nanoseconds))?;

    Some((created_at, revision))
}

/// Creates an atomic autosave snapshot in an explicitly supplied recovery directory.
///
/// The caller controls the recovery directory location. This supports both
/// saved projects and untitled documents.
///
/// The snapshot contains serialized Document JSON only. Lifecycle metadata
/// remains outside the Document and is encoded in its file name.
///
/// Directory creation and serialization are performed before publication.
/// If the final directory sync fails after atomic replacement, the error
/// includes the published snapshot information.
pub fn create_autosave_snapshot(
    document: &Document,
    revision: u64,
    recovery_directory: impl AsRef<Path>,
    options: &DocumentAutosaveOptions,
) -> DocumentAutosaveResult<DocumentAutosaveInfo> {
    create_autosave_snapshot_with_pruner(
        document,
        revision,
        recovery_directory.as_ref(),
        options,
        |directory, keep| prune_autosave_snapshots(directory, keep),
    )
}

fn create_autosave_snapshot_with_pruner<F>(
    document: &Document,
    revision: u64,
    recovery_directory: &Path,
    options: &DocumentAutosaveOptions,
    prune: F,
) -> DocumentAutosaveResult<DocumentAutosaveInfo>
where
    F: FnOnce(&Path, usize) -> DocumentAutosaveResult<usize>,
{
    options
        .validate()
        .map_err(DocumentAutosaveError::InvalidOptions)?;

    let bytes = serialize_document(
        document,
        &DocumentSaveOptions {
            pretty: true,
            max_file_size: options.max_file_size,
        },
    )
    .map_err(|error| match error {
        DocumentSaveError::CommittedButDurabilityUncertain(source) => {
            DocumentAutosaveError::Io(source)
        }
        other => DocumentAutosaveError::Save(Box::new(other)),
    })?;

    let directory = recovery_directory;
    ensure_recovery_directory(directory)?;

    let created_at = SystemTime::now();
    let name = snapshot_name(revision, created_at)?;
    let destination = directory.join(OsString::from(name));

    let info = DocumentAutosaveInfo {
        path: destination.clone(),
        revision,
        size: bytes.len() as u64,
        created_at,
    };

    match save_bytes_atomically(&destination, &bytes) {
        Ok(()) => match prune(directory, options.max_snapshots) {
            Ok(_) => Ok(info),
            Err(source) => Err(DocumentAutosaveError::CommittedButRetentionFailed {
                info: Box::new(info),
                source: Box::new(source),
            }),
        },

        Err(DocumentSaveError::CommittedButDurabilityUncertain(source)) => {
            Err(DocumentAutosaveError::CommittedButDurabilityUncertain {
                info: Box::new(info),
                source,
            })
        }

        Err(error) => Err(DocumentAutosaveError::Save(Box::new(error))),
    }
}

/// Lists recognized autosave snapshots, newest first.
///
/// Temporary files, symlinks and unrelated files are ignored.
/// A missing recovery directory is treated as an empty list.
pub fn list_autosave_snapshots(
    recovery_directory: impl AsRef<Path>,
) -> DocumentAutosaveResult<Vec<DocumentAutosaveInfo>> {
    let directory = recovery_directory.as_ref();

    let metadata = match fs::symlink_metadata(directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };

    if !metadata.file_type().is_dir() {
        return Err(DocumentAutosaveError::InvalidRecoveryDirectory);
    }

    let mut snapshots = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;

        if !file_type.is_file() {
            continue;
        }

        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            continue;
        };

        let Some((created_at, revision)) = parse_snapshot_name(name) else {
            continue;
        };

        let metadata = entry.metadata()?;

        snapshots.push(DocumentAutosaveInfo {
            path: entry.path(),
            revision,
            size: metadata.len(),
            created_at,
        });
    }

    snapshots.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.revision.cmp(&left.revision))
            .then_with(|| right.path.cmp(&left.path))
    });

    Ok(snapshots)
}

/// Loads and validates one autosave snapshot through the regular Loading API.
pub fn load_autosave_snapshot(
    snapshot_path: impl AsRef<Path>,
    options: &DocumentLoadOptions,
) -> DocumentLoadResult {
    load_document_from_path(snapshot_path, options)
}

/// Removes older autosave snapshots, retaining the newest `keep` entries.
///
/// Pruning must be performed only after a new snapshot has been committed.
/// If deletion succeeds but directory synchronization fails, the returned
/// error describes uncertain cleanup durability; the retained snapshots
/// remain available at their current paths.
pub fn prune_autosave_snapshots(
    recovery_directory: impl AsRef<Path>,
    keep: usize,
) -> DocumentAutosaveResult<usize> {
    if keep == 0 || keep > super::options::MAX_AUTOSAVE_SNAPSHOTS {
        return Err(DocumentAutosaveError::InvalidOptions(
            "Retention count must be between 1 and 100",
        ));
    }

    let directory = recovery_directory.as_ref();
    let snapshots = list_autosave_snapshots(directory)?;

    let mut removed = 0;

    for snapshot in snapshots.iter().skip(keep) {
        fs::remove_file(&snapshot.path)?;
        removed += 1;
    }

    if removed > 0 {
        sync_directory(directory)?;
    }

    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::Document;
    use crate::loading::DocumentLoadOptions;

    #[test]
    fn retention_failure_reports_already_committed_snapshot() {
        let root = std::env::temp_dir().join(format!(
            "morivis-autosave-retention-failure-{}",
            uuid::Uuid::new_v4()
        ));

        let recovery = root.join("recovery");
        fs::create_dir_all(&root).unwrap();

        let document = Document::new("Committed before retention failure");

        let result = create_autosave_snapshot_with_pruner(
            &document,
            17,
            &recovery,
            &DocumentAutosaveOptions::default(),
            |_, _| Err(DocumentAutosaveError::InvalidRecoveryDirectory),
        );

        match result {
            Err(DocumentAutosaveError::CommittedButRetentionFailed { info, source }) => {
                assert!(info.path.is_file());
                assert_eq!(info.revision, 17);

                assert!(matches!(
                    source.as_ref(),
                    DocumentAutosaveError::InvalidRecoveryDirectory
                ));

                let loaded =
                    load_autosave_snapshot(&info.path, &DocumentLoadOptions::default()).unwrap();

                assert_eq!(loaded, document);
            }
            other => panic!("Expected committed snapshot with retention failure, got: {other:?}"),
        }

        fs::remove_dir_all(root).unwrap();
    }
}

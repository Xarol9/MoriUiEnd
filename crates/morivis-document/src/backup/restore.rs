//! Safe restoration of document backups.

use std::fmt;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use crate::Document;
use crate::loading::{DocumentLoadError, DocumentLoadOptions, load_document_from_bytes};
use crate::saving::{DocumentSaveError, save_bytes_atomically};

use super::{
    DocumentBackupError, DocumentBackupInfo, DocumentBackupOptions, create_document_backup,
};

/// Options controlling backup validation and protection of the current file.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct DocumentRestoreOptions {
    /// Loading limits and validation settings for the selected backup.
    pub load_options: DocumentLoadOptions,

    /// Limits for the backup created from the current destination.
    pub backup_options: DocumentBackupOptions,
}

/// Information about a completed or committed restoration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentRestoreInfo {
    /// The backup file used as the restoration source.
    pub source_backup: PathBuf,

    /// The destination path that was replaced or created.
    pub destination: PathBuf,

    /// Backup of the previous destination, if it existed.
    pub previous_backup: Option<DocumentBackupInfo>,

    /// Number of bytes written to the destination.
    pub restored_size: u64,
}

/// Errors produced while restoring a document backup.
#[derive(Debug)]
pub enum DocumentRestoreError {
    Io(io::Error),
    InvalidOptions(&'static str),
    InvalidPath(&'static str),
    Load(DocumentLoadError),
    Backup(DocumentBackupError),
    Save(DocumentSaveError),

    /// The destination was replaced, but directory durability is uncertain.
    /// The restoration is already committed.
    CommittedButDurabilityUncertain {
        info: DocumentRestoreInfo,
        source: io::Error,
    },
}

pub type DocumentRestoreResult<T = DocumentRestoreInfo> = Result<T, DocumentRestoreError>;

impl fmt::Display for DocumentRestoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "Document restore I/O error: {error}"),
            Self::InvalidOptions(message) => {
                write!(f, "Invalid restore options: {message}")
            }
            Self::InvalidPath(message) => {
                write!(f, "Invalid restore path: {message}")
            }
            Self::Load(error) => {
                write!(f, "Backup validation failed: {error}")
            }
            Self::Backup(error) => {
                write!(
                    f,
                    "Could not protect the current document before restore: {error}"
                )
            }
            Self::Save(error) => {
                write!(f, "Could not atomically restore the document: {error}")
            }
            Self::CommittedButDurabilityUncertain { source, .. } => {
                write!(
                    f,
                    "Document was restored, but durability could not be confirmed: {source}"
                )
            }
        }
    }
}

impl std::error::Error for DocumentRestoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Load(error) => Some(error),
            Self::Backup(error) => Some(error),
            Self::Save(error) => Some(error),
            Self::CommittedButDurabilityUncertain { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<io::Error> for DocumentRestoreError {
    fn from(value: io::Error) -> Self {
        Self::Io(value)
    }
}

/// Result of restoring bytes to disk, including the already-committed document.
///
/// This internal representation allows the session layer to update its active
/// Document even when directory synchronization fails after replacement.
pub(crate) enum RestoreCommitOutcome {
    Committed {
        document: Document,
        info: DocumentRestoreInfo,
    },
    CommittedButDurabilityUncertain {
        document: Document,
        info: DocumentRestoreInfo,
        source: io::Error,
    },
}

fn ensure_backup_source_differs_from_destination(
    backup_file: &File,
    backup_path: &Path,
    destination: &Path,
) -> Result<(), DocumentRestoreError> {
    let _destination_metadata = match fs::metadata(destination) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(DocumentRestoreError::Io(error)),
    };

    // Canonical paths catch relative-path and symlink aliases.
    let same_canonical_path = fs::canonicalize(backup_path)? == fs::canonicalize(destination)?;

    // On Unix, device/inode identity also catches hard links, whose canonical
    // pathnames are different even though they refer to the same file.
    #[cfg(unix)]
    let same_file = {
        use std::os::unix::fs::MetadataExt;

        let source_metadata = backup_file.metadata()?;
        same_canonical_path
            || (source_metadata.dev() == _destination_metadata.dev()
                && source_metadata.ino() == _destination_metadata.ino())
    };

    #[cfg(not(unix))]
    let same_file = {
        let _ = backup_file;
        same_canonical_path
    };

    if same_file {
        return Err(DocumentRestoreError::InvalidPath(
            "Backup source and destination must refer to different files",
        ));
    }

    Ok(())
}

/// Restores a backup and returns the validated Document alongside commit status.
pub(crate) fn restore_document_backup_loaded(
    backup_path: &Path,
    destination: &Path,
    options: &DocumentRestoreOptions,
) -> Result<RestoreCommitOutcome, DocumentRestoreError> {
    restore_document_backup_loaded_with(backup_path, destination, options, save_bytes_atomically)
}

/// Internal restore implementation with an injectable atomic byte writer.
pub(crate) fn restore_document_backup_loaded_with<F>(
    backup_path: &Path,
    destination: &Path,
    options: &DocumentRestoreOptions,
    save: F,
) -> Result<RestoreCommitOutcome, DocumentRestoreError>
where
    F: FnOnce(&Path, &[u8]) -> Result<(), DocumentSaveError>,
{
    if backup_path == destination {
        return Err(DocumentRestoreError::InvalidPath(
            "Backup source and destination must be different paths",
        ));
    }

    options
        .load_options
        .validate()
        .map_err(DocumentRestoreError::InvalidOptions)?;

    let mut backup_file = File::open(backup_path)?;
    let metadata = backup_file.metadata()?;

    if !metadata.is_file() {
        return Err(DocumentRestoreError::InvalidPath(
            "Backup source must be a regular file",
        ));
    }

    ensure_backup_source_differs_from_destination(&backup_file, backup_path, destination)?;

    let limit = options.load_options.max_file_size;

    if metadata.len() > limit {
        return Err(DocumentRestoreError::Load(
            DocumentLoadError::FileTooLarge { limit },
        ));
    }

    // Read at most one byte over the configured limit.
    let mut bytes = Vec::new();
    backup_file
        .by_ref()
        .take(limit + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 > limit {
        return Err(DocumentRestoreError::Load(
            DocumentLoadError::FileTooLarge { limit },
        ));
    }

    // Validate and retain the exact Document represented by the bytes
    // that will be atomically written to the destination.
    let document = load_document_from_bytes(&bytes, &options.load_options)
        .map_err(DocumentRestoreError::Load)?;

    // Protect the persisted destination before replacing it.
    let previous_backup = match fs::symlink_metadata(destination) {
        Ok(_) => Some(
            create_document_backup(destination, &options.backup_options)
                .map_err(DocumentRestoreError::Backup)?,
        ),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(DocumentRestoreError::Io(error)),
    };

    let info = DocumentRestoreInfo {
        source_backup: backup_path.to_path_buf(),
        destination: destination.to_path_buf(),
        previous_backup,
        restored_size: bytes.len() as u64,
    };

    match save(destination, &bytes) {
        Ok(()) => Ok(RestoreCommitOutcome::Committed { document, info }),

        Err(DocumentSaveError::CommittedButDurabilityUncertain(source)) => {
            Ok(RestoreCommitOutcome::CommittedButDurabilityUncertain {
                document,
                info,
                source,
            })
        }

        Err(error) => Err(DocumentRestoreError::Save(error)),
    }
}

/// Restores a validated backup to a document path.
///
/// The selected backup is read once and validated through the regular
/// Loading API. Its original bytes are retained for atomic replacement.
///
/// If the destination already exists, a byte-for-byte backup of its current
/// contents is published before replacement. If that backup cannot be
/// created, the destination is not modified.
///
/// A missing destination does not require a previous-version backup.
///
/// If replacement succeeds but directory synchronization fails,
/// `CommittedButDurabilityUncertain` is returned. The caller must treat
/// the destination as already replaced.
///
/// This function operates on disk. It does not mutate an in-memory Document
/// or its DocumentLifecycle.
pub fn restore_document_backup(
    backup_path: impl AsRef<Path>,
    destination: impl AsRef<Path>,
    options: &DocumentRestoreOptions,
) -> DocumentRestoreResult {
    match restore_document_backup_loaded(backup_path.as_ref(), destination.as_ref(), options)? {
        RestoreCommitOutcome::Committed { info, .. } => Ok(info),

        RestoreCommitOutcome::CommittedButDurabilityUncertain { info, source, .. } => {
            Err(DocumentRestoreError::CommittedButDurabilityUncertain { info, source })
        }
    }
}

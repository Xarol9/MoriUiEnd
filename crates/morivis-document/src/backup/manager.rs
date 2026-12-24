//! Backup creation, discovery and validation.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[cfg(unix)]
use std::os::unix::fs::DirBuilderExt;

use uuid::Uuid;

use crate::loading::{DocumentLoadOptions, DocumentLoadResult, load_document_from_path};

use super::error::{DocumentBackupError, DocumentBackupResult};
use super::options::DocumentBackupOptions;

const TEMP_FILE_ATTEMPTS: usize = 32;
const BACKUP_PREFIX: &str = "backup-";
const BACKUP_EXTENSION: &str = ".backup";

/// Metadata describing one discovered document backup.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocumentBackupInfo {
    /// Full path to the backup file.
    pub path: PathBuf,

    /// Size of the backup in bytes.
    pub size: u64,

    /// Creation timestamp encoded in the backup file name.
    pub created_at: SystemTime,
}

/// Returns the parent directory, treating an empty parent as the current directory.
fn parent_directory(path: &Path) -> &Path {
    path.parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."))
}

/// Derives the backup directory by appending `.backups` to the document file name.
fn backup_directory_path(document_path: &Path) -> DocumentBackupResult<PathBuf> {
    let file_name = document_path
        .file_name()
        .ok_or(DocumentBackupError::InvalidPath(
            "Document path must contain a file name",
        ))?;

    let mut directory_name = file_name.to_os_string();
    directory_name.push(".backups");

    Ok(parent_directory(document_path).join(directory_name))
}

fn create_backup_directory(path: &Path) -> io::Result<()> {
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

fn ensure_backup_directory(path: &Path) -> DocumentBackupResult<()> {
    let created = match create_backup_directory(path) {
        Ok(()) => true,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => false,
        Err(error) => return Err(error.into()),
    };

    let metadata = fs::symlink_metadata(path)?;

    if !metadata.file_type().is_dir() {
        return Err(DocumentBackupError::InvalidBackupDirectory);
    }

    if created {
        sync_directory(parent_directory(path))?;
    }

    Ok(())
}

#[cfg(unix)]
fn sync_directory(path: &Path) -> io::Result<()> {
    File::open(path)?.sync_all()
}

#[cfg(windows)]
fn sync_directory(_: &Path) -> io::Result<()> {
    // Backup publication uses MOVEFILE_WRITE_THROUGH on Windows.
    // Directory handles are not synchronized by this implementation.
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn sync_directory(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Removes an unpublished temporary backup when the operation exits.
struct TemporaryFile {
    path: PathBuf,
    armed: bool,
}

impl TemporaryFile {
    fn new(path: PathBuf) -> Self {
        Self { path, armed: true }
    }

    fn disarm(&mut self) {
        self.armed = false;
    }
}

impl Drop for TemporaryFile {
    fn drop(&mut self) {
        if self.armed {
            let _ = fs::remove_file(&self.path);
        }
    }
}

fn create_temporary_file(directory: &Path) -> io::Result<(PathBuf, File)> {
    for _ in 0..TEMP_FILE_ATTEMPTS {
        let mut name = OsString::from(".backup-");
        name.push(Uuid::new_v4().to_string());
        name.push(".tmp");

        let path = directory.join(name);

        let mut options = OpenOptions::new();
        options.write(true).create_new(true);

        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }

        match options.open(&path) {
            Ok(file) => return Ok((path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Could not allocate a unique temporary backup file",
    ))
}

#[cfg(unix)]
fn publish_backup(temporary: &Path, destination: &Path) -> io::Result<()> {
    // Both paths are inside the same directory, so rename is atomic.
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn publish_backup(temporary: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_WRITE_THROUGH: u32 = 0x00000008;

    unsafe extern "system" {
        fn MoveFileExW(
            existing_file_name: *const u16,
            new_file_name: *const u16,
            flags: u32,
        ) -> i32;
    }

    let existing: Vec<u16> = temporary
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    let destination: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect();

    // No REPLACE_EXISTING flag: backup names must be unique.
    let result = unsafe {
        MoveFileExW(
            existing.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_WRITE_THROUGH,
        )
    };

    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(any(unix, windows)))]
fn publish_backup(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Atomic backup publication is not implemented for this platform",
    ))
}

fn backup_file_name() -> DocumentBackupResult<(String, SystemTime)> {
    let created_at = SystemTime::now();

    let elapsed = created_at
        .duration_since(UNIX_EPOCH)
        .map_err(|_| DocumentBackupError::InvalidPath("System clock is before the Unix epoch"))?;

    let name = format!(
        "{BACKUP_PREFIX}{:020}-{:09}-{}{BACKUP_EXTENSION}",
        elapsed.as_secs(),
        elapsed.subsec_nanos(),
        Uuid::new_v4()
    );

    Ok((name, created_at))
}

fn parse_backup_timestamp(file_name: &str) -> Option<SystemTime> {
    let remainder = file_name.strip_prefix(BACKUP_PREFIX)?;
    let (seconds, remainder) = remainder.split_once('-')?;
    let (nanoseconds, uuid) = remainder.split_once('-')?;
    let uuid = uuid.strip_suffix(BACKUP_EXTENSION)?;

    Uuid::parse_str(uuid).ok()?;

    let seconds = seconds.parse::<u64>().ok()?;
    let nanoseconds = nanoseconds.parse::<u32>().ok()?;

    if nanoseconds >= 1_000_000_000 {
        return None;
    }

    UNIX_EPOCH.checked_add(Duration::new(seconds, nanoseconds))
}

/// Creates a byte-for-byte backup of an existing document.
///
/// The source is opened before the backup directory is created. Symlink source
/// paths are followed when opening the source file. The backup itself is a
/// regular file inside the derived `.backups` directory.
///
/// A temporary file is written and synchronized before it is published.
pub fn create_document_backup(
    document_path: impl AsRef<Path>,
    options: &DocumentBackupOptions,
) -> DocumentBackupResult<DocumentBackupInfo> {
    options
        .validate()
        .map_err(DocumentBackupError::InvalidOptions)?;

    let document_path = document_path.as_ref();
    let mut source = File::open(document_path)?;
    let initial_metadata = source.metadata()?;

    if !initial_metadata.is_file() {
        return Err(DocumentBackupError::InvalidPath(
            "Source path must refer to a regular file",
        ));
    }

    if initial_metadata.len() > options.max_file_size {
        return Err(DocumentBackupError::FileTooLarge {
            limit: options.max_file_size,
        });
    }

    let directory = backup_directory_path(document_path)?;
    ensure_backup_directory(&directory)?;

    let (temporary_path, mut temporary_file) = create_temporary_file(&directory)?;
    let mut temporary_guard = TemporaryFile::new(temporary_path.clone());

    // Read at most one byte beyond the configured limit.
    let copied = {
        let mut limited_source = (&mut source).take(options.max_file_size + 1);
        io::copy(&mut limited_source, &mut temporary_file)?
    };

    if copied > options.max_file_size {
        return Err(DocumentBackupError::FileTooLarge {
            limit: options.max_file_size,
        });
    }

    let final_metadata = source.metadata()?;

    // Detect source truncation or size changes during the copy.
    if copied != initial_metadata.len() || final_metadata.len() != initial_metadata.len() {
        return Err(DocumentBackupError::SourceChanged);
    }

    temporary_file.flush()?;
    temporary_file.sync_all()?;
    drop(temporary_file);

    let (file_name, created_at) = backup_file_name()?;
    let destination = directory.join(file_name);

    publish_backup(&temporary_path, &destination)?;

    // The backup is now published. Do not remove it if directory sync fails.
    temporary_guard.disarm();

    if let Err(error) = sync_directory(&directory) {
        return Err(DocumentBackupError::CommittedButDurabilityUncertain(error));
    }

    Ok(DocumentBackupInfo {
        path: destination,
        size: copied,
        created_at,
    })
}

/// Lists recognized backups for a document, newest first.
///
/// Temporary files and unrelated files are ignored. A missing backup
/// directory is treated as an empty list. Symlink entries are not followed.
pub fn list_document_backups(
    document_path: impl AsRef<Path>,
) -> DocumentBackupResult<Vec<DocumentBackupInfo>> {
    let directory = backup_directory_path(document_path.as_ref())?;

    let directory_metadata = match fs::symlink_metadata(&directory) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };

    if !directory_metadata.file_type().is_dir() {
        return Err(DocumentBackupError::InvalidBackupDirectory);
    }

    let mut backups = Vec::new();

    for entry in fs::read_dir(&directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;

        if !file_type.is_file() {
            continue;
        }

        let file_name = entry.file_name();
        let Some(file_name) = file_name.to_str() else {
            continue;
        };

        let Some(created_at) = parse_backup_timestamp(file_name) else {
            continue;
        };

        let metadata = entry.metadata()?;

        backups.push(DocumentBackupInfo {
            path: entry.path(),
            size: metadata.len(),
            created_at,
        });
    }

    backups.sort_by(|left, right| {
        right
            .created_at
            .cmp(&left.created_at)
            .then_with(|| right.path.cmp(&left.path))
    });

    Ok(backups)
}

/// Loads and validates a backup using the regular Document Loading API.
///
/// The loader enforces file-size and JSON-depth limits, deserializes the
/// document, and validates its integrity.
pub fn load_document_backup(
    backup_path: impl AsRef<Path>,
    options: &DocumentLoadOptions,
) -> DocumentLoadResult {
    load_document_from_path(backup_path, options)
}

//! Atomic document persistence.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;

use crate::document::Document;

use super::error::{DocumentSaveError, DocumentSaveResult};
use super::options::DocumentSaveOptions;
use super::saver::serialize_document;

const TEMP_FILE_ATTEMPTS: usize = 32;

/// Removes an uncommitted temporary file when the operation exits.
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

fn create_temporary_file(destination: &Path) -> io::Result<(PathBuf, File)> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    let file_name = destination.file_name().ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Destination path must contain a file name",
        )
    })?;

    for _ in 0..TEMP_FILE_ATTEMPTS {
        let mut temporary_name = OsString::from(".");
        temporary_name.push(file_name);
        temporary_name.push(".");
        temporary_name.push(uuid::Uuid::new_v4().to_string());
        temporary_name.push(".tmp");

        let temporary_path = parent.join(temporary_name);

        match OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary_path)
        {
            Ok(file) => return Ok((temporary_path, file)),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }

    Err(io::Error::new(
        io::ErrorKind::AlreadyExists,
        "Could not allocate a unique temporary document file",
    ))
}

/// Copies permissions from an existing regular destination file.
///
/// Symlinks are deliberately not followed: atomic replacement replaces
/// the symlink entry itself, not its target.
#[cfg(unix)]
fn preserve_destination_permissions(temporary_file: &File, destination: &Path) -> io::Result<()> {
    let metadata = match fs::symlink_metadata(destination) {
        Ok(metadata) => metadata,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(error),
    };

    if !metadata.file_type().is_file() {
        return Ok(());
    }

    let mut permissions = metadata.permissions();
    permissions.set_mode(permissions.mode() & 0o7777);

    temporary_file.set_permissions(permissions)
}

#[cfg(unix)]
fn replace_destination(temporary: &Path, destination: &Path) -> io::Result<()> {
    fs::rename(temporary, destination)
}

#[cfg(windows)]
fn replace_destination(temporary: &Path, destination: &Path) -> io::Result<()> {
    use std::os::windows::ffi::OsStrExt;

    const MOVEFILE_REPLACE_EXISTING: u32 = 0x00000001;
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

    let result = unsafe {
        MoveFileExW(
            existing.as_ptr(),
            destination.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };

    if result == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}

#[cfg(not(any(unix, windows)))]
fn replace_destination(_: &Path, _: &Path) -> io::Result<()> {
    Err(io::Error::new(
        io::ErrorKind::Unsupported,
        "Atomic replacement is not implemented for this platform",
    ))
}

#[cfg(unix)]
fn sync_parent_directory(destination: &Path) -> io::Result<()> {
    let parent = destination
        .parent()
        .filter(|path| !path.as_os_str().is_empty())
        .unwrap_or_else(|| Path::new("."));

    File::open(parent)?.sync_all()
}

#[cfg(windows)]
fn sync_parent_directory(_: &Path) -> io::Result<()> {
    // MoveFileExW is invoked with MOVEFILE_WRITE_THROUGH.
    Ok(())
}

#[cfg(not(any(unix, windows)))]
fn sync_parent_directory(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Atomically saves a validated document to a filesystem path.
///
/// The document is serialized before any filesystem changes are made.
/// A temporary file is created in the destination directory, written,
/// flushed and synchronized before the destination is replaced.
///
/// If replacement succeeds but parent-directory synchronization fails,
/// `CommittedButDurabilityUncertain` is returned. The new document is
/// already committed at the destination.
///
/// On Unix, permissions are copied from an existing regular destination
/// file. A destination symlink is replaced as a directory entry; its target
/// is not modified.
pub fn save_document_atomically(
    document: &Document,
    path: impl AsRef<Path>,
    options: &DocumentSaveOptions,
) -> DocumentSaveResult<()> {
    save_document_atomically_with_sync(document, path.as_ref(), options, sync_parent_directory)
}

/// Internal document-saving implementation with injectable directory sync.
pub(crate) fn save_document_atomically_with_sync(
    document: &Document,
    destination: &Path,
    options: &DocumentSaveOptions,
    sync_parent: impl FnOnce(&Path) -> io::Result<()>,
) -> DocumentSaveResult<()> {
    let bytes = serialize_document(document, options)?;
    save_bytes_atomically_with_sync(destination, &bytes, sync_parent)
}

/// Atomically writes already validated or otherwise trusted bytes.
///
/// This crate-internal primitive is used by backup restoration to preserve
/// the original serialized bytes without re-serializing the Document.
pub(crate) fn save_bytes_atomically(destination: &Path, bytes: &[u8]) -> DocumentSaveResult<()> {
    save_bytes_atomically_with_sync(destination, bytes, sync_parent_directory)
}

pub(crate) fn save_bytes_atomically_with_sync(
    destination: &Path,
    bytes: &[u8],
    sync_parent: impl FnOnce(&Path) -> io::Result<()>,
) -> DocumentSaveResult<()> {
    let (temporary_path, mut file) = create_temporary_file(destination)?;
    let mut temporary_guard = TemporaryFile::new(temporary_path.clone());

    file.write_all(bytes)?;
    file.flush()?;

    #[cfg(unix)]
    preserve_destination_permissions(&file, destination)?;

    file.sync_all()?;
    drop(file);

    replace_destination(&temporary_path, destination)?;

    // The rename has committed the new content.
    temporary_guard.disarm();

    if let Err(error) = sync_parent(destination) {
        return Err(DocumentSaveError::CommittedButDurabilityUncertain(error));
    }

    Ok(())
}

#[cfg(test)]
mod atomic_save_tests {
    use super::*;
    use crate::loading::{DocumentLoadOptions, load_document_from_bytes};

    #[test]
    fn reports_uncertain_durability_after_atomic_commit() {
        let directory = std::env::temp_dir().join(format!(
            "morivis-document-sync-failure-{}",
            uuid::Uuid::new_v4()
        ));
        fs::create_dir(&directory).unwrap();

        let destination = directory.join("document.json");
        let document = Document::new("Committed despite sync failure");

        let result = save_document_atomically_with_sync(
            &document,
            &destination,
            &DocumentSaveOptions::default(),
            |_| Err(io::Error::other("simulated parent directory sync failure")),
        );

        assert!(matches!(
            result,
            Err(DocumentSaveError::CommittedButDurabilityUncertain(_))
        ));

        let bytes = fs::read(&destination).expect("The destination must already be committed");
        let restored = load_document_from_bytes(&bytes, &DocumentLoadOptions::default()).unwrap();
        assert_eq!(restored, document);

        let entries = fs::read_dir(&directory)
            .unwrap()
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        assert_eq!(
            entries.len(),
            1,
            "The temporary file must have been renamed away"
        );
        assert_eq!(entries[0].path(), destination);

        fs::remove_dir_all(directory).unwrap();
    }
}

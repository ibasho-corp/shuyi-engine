//! The file calls a move makes ([`Disk`], [`Handle`]): [`StdDisk`] in a
//! game, and a disk that stops at any one of them in the tests.

use std::ffi::OsString;
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::Path;

/// What an entry of a folder is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    File,
    Folder,
    /// A link, or anything else a move leaves where it is.
    Other,
}

/// The calls on files by their paths.
pub(super) trait Disk {
    /// A folder's entries.
    fn entries(&self, dir: &Path) -> io::Result<Vec<(OsString, Kind)>>;
    /// How long what is at `path` is, or `None` with nothing there.
    fn len(&self, path: &Path) -> io::Result<Option<u64>>;
    /// A file's bytes.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// Opens a file that is there, to read and write.
    fn open(&self, path: &Path) -> io::Result<Box<dyn Handle>>;
    /// Makes a file where there is nothing, and opens it.
    fn create_new(&self, path: &Path) -> io::Result<Box<dyn Handle>>;
    fn remove_file(&self, path: &Path) -> io::Result<()>;
    /// Removes an empty folder.
    fn remove_folder(&self, dir: &Path) -> io::Result<()>;
    /// Makes a folder and those it is in.
    fn make_folder(&self, dir: &Path) -> io::Result<()>;
}

/// The calls on an open file, whose lock goes when it is dropped or its
/// process ends.
pub(super) trait Handle {
    /// Takes the file's lock: `false` if another handle has it. A file
    /// system that has no locks counts as not locked.
    fn try_lock(&self) -> bool;
    /// Waits until the file's lock is free, and takes it.
    fn lock(&self) -> io::Result<()>;
    /// Everything in the file.
    fn read(&mut self) -> io::Result<Vec<u8>>;
    /// Writes `bytes` after what the file holds.
    fn append(&mut self, bytes: &[u8]) -> io::Result<()>;
    /// Cuts the file to its first `len` bytes.
    fn truncate(&mut self, len: u64) -> io::Result<()>;
    /// Flushes the file to the disk.
    fn sync(&self) -> io::Result<()>;
}

/// The [`Disk`] of `std::fs`.
#[derive(Debug)]
pub(super) struct StdDisk;

impl Disk for StdDisk {
    fn entries(&self, dir: &Path) -> io::Result<Vec<(OsString, Kind)>> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let kind = if kind.is_dir() {
                Kind::Folder
            } else if kind.is_file() {
                Kind::File
            } else {
                Kind::Other
            };
            entries.push((entry.file_name(), kind));
        }
        Ok(entries)
    }

    /// A link is not followed: it is something there.
    fn len(&self, path: &Path) -> io::Result<Option<u64>> {
        match fs::symlink_metadata(path) {
            Ok(found) => Ok(Some(found.len())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn open(&self, path: &Path) -> io::Result<Box<dyn Handle>> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        Ok(Box::new(StdHandle(file)))
    }

    fn create_new(&self, path: &Path) -> io::Result<Box<dyn Handle>> {
        let mut options = OpenOptions::new();
        let file = options.read(true).write(true).create_new(true).open(path)?;
        Ok(Box::new(StdHandle(file)))
    }

    fn remove_file(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    fn remove_folder(&self, dir: &Path) -> io::Result<()> {
        fs::remove_dir(dir)
    }

    fn make_folder(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)
    }
}

/// An open file of `std::fs`.
#[derive(Debug)]
struct StdHandle(File);

impl Handle for StdHandle {
    fn try_lock(&self) -> bool {
        !matches!(self.0.try_lock(), Err(TryLockError::WouldBlock))
    }

    fn lock(&self) -> io::Result<()> {
        self.0.lock()
    }

    fn read(&mut self) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.0.seek(SeekFrom::Start(0))?;
        self.0.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn append(&mut self, bytes: &[u8]) -> io::Result<()> {
        self.0.seek(SeekFrom::End(0))?;
        self.0.write_all(bytes)
    }

    fn truncate(&mut self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }

    fn sync(&self) -> io::Result<()> {
        self.0.sync_all()
    }
}

/// Windows lets go of a closed file's lock only when it gets to it, so a
/// launch that waits is let go here.
impl Drop for StdHandle {
    fn drop(&mut self) {
        let _ = self.0.unlock();
    }
}

//! Which folder a desktop keeps the storage in ([`DesktopFolder`],
//! ADR-0109), and the move of the old storage into a new folder on the
//! first launch that uses it (ADR-0339).
//!
//! The move copies every file under the old folder into the new one, each
//! to the same place, never over a file that is there (`create_new`), and
//! flushes each copy. A marker in the new folder ([`marker`]) says where it
//! is, so a move whose process ends at any call is known at the next start:
//!
//! 1. the marker lists every file the move will make, flushed before the
//!    first copy. Cut off from here on, the next start removes the listed
//!    copies and starts again: every old file is still there;
//! 2. once every copy is flushed, the marker says *done*: the commit. Cut
//!    off from here on, the next start uses the new folder, which is whole;
//! 3. only then are the old files removed, and the marker last.
//!
//! The move holds the marker's lock all through, so a second launch waits
//! for it and looks at the folders again. The system lets go of the lock of
//! a process that ends, which tells a move cut off from one going on.
//!
//! A copy that fails removes the copies this move made and leaves the old
//! folder as it was, and that launch keeps the old folder. A removal that
//! fails leaves an old file beside its copy: the next launch finds keys in
//! the new folder and never moves again.

mod disk;
mod marker;

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use log::Level;

use self::disk::{Disk, Handle, Kind, StdDisk};
use self::marker::{DONE, MARKER, State};
use super::DesktopFolder;
use super::native::data_dir;

/// The folder of the game whose storage is called `name`, as `desktop`
/// says, without moving anything: [`data_dir`] for
/// [`DesktopFolder::Data`] and off Windows, `<Documents>\My Games\<folder>`
/// on Windows for [`DesktopFolder::MyGames`] (the system's Documents, or
/// `%USERPROFILE%\Documents` if it won't say). `None` if the system has no
/// such folder.
pub fn desktop_dir(name: &str, desktop: DesktopFolder) -> Option<PathBuf> {
    match desktop {
        DesktopFolder::MyGames(folder) if cfg!(windows) => {
            documents().map(|docs| docs.join("My Games").join(folder))
        }
        _ => data_dir(name),
    }
}

/// The folder of the game whose storage is called `name`, as `desktop`
/// says, with the storage of its [`DesktopFolder::Data`] folder moved
/// there first when that is a different folder ([`settle`]).
pub(super) fn find(name: &str, desktop: DesktopFolder) -> Option<PathBuf> {
    let new = desktop_dir(name, desktop);
    settle(data_dir(name), new, log)
}

/// The lines of the move and their levels, kept until the log's sink is
/// installed, which is after the move ([`take_move_lines`]).
static MOVE_LINES: Mutex<Vec<(Level, String)>> = Mutex::new(Vec::new());

/// Keeps a line of the move for the log.
fn log(level: Level, line: &str) {
    // check-text: not player text (a line for the log)
    let mut lines = MOVE_LINES.lock().unwrap_or_else(PoisonError::into_inner);
    lines.push((level, line.to_owned()));
}

/// The lines the moves logged since the last call, oldest first.
pub fn take_move_lines() -> Vec<(Level, String)> {
    let mut lines = MOVE_LINES.lock().unwrap_or_else(PoisonError::into_inner);
    std::mem::take(&mut *lines)
}

/// Where a move says what it did.
type Log = fn(Level, &str);

/// How often [`settle`] looks at the folders again after another launch
/// moved them: more than that is no launch, and the old folder is used.
const LOOKS: usize = 32;

/// The folder to use when the storage was in `old` and belongs in `new`:
/// `new`, once `old`'s files are moved there when `new` holds no key yet
/// ([`keys`]) or a move there was cut off; `old` if the move fails, which
/// `log` says. A `new` that holds keys, with no move cut off, is used as
/// it is and `old` left alone.
pub(super) fn settle(old: Option<PathBuf>, new: Option<PathBuf>, log: Log) -> Option<PathBuf> {
    settle_on(&StdDisk, old, new, log)
}

/// [`settle`], through `disk`.
fn settle_on(
    disk: &dyn Disk,
    old: Option<PathBuf>,
    new: Option<PathBuf>,
    log: Log,
) -> Option<PathBuf> {
    let (old, new) = match (old, new) {
        (Some(old), Some(new)) => (old, new),
        (old, new) => return new.or(old),
    };
    if old == new {
        return Some(new);
    }
    let folders = Move {
        disk,
        old: &old,
        new: &new,
        log,
    };
    for _ in 0..LOOKS {
        match folders.look() {
            Ok(Look::Settled) => return Some(new),
            Ok(Look::Again) => {}
            Err(e) => {
                log(
                    Level::Info,
                    &format!(
                        "the files of {} couldn't move to {} ({e}); keeping {} for now",
                        old.display(),
                        new.display(),
                        old.display()
                    ),
                );
                return Some(old);
            }
        }
    }
    log(
        Level::Warn,
        &format!(
            "{} keeps changing; keeping {} for now",
            new.display(),
            old.display()
        ),
    );
    Some(old)
}

/// What one look at the folders came to.
enum Look {
    /// The new folder is the one to use.
    Settled,
    /// Another launch was moving the files: look again.
    Again,
}

/// The two folders of a move.
struct Move<'a> {
    disk: &'a dyn Disk,
    old: &'a Path,
    new: &'a Path,
    log: Log,
}

impl Move<'_> {
    /// Finds which state the folders are in, and moves what is to move.
    /// An error leaves the old folder the one to use.
    fn look(&self) -> io::Result<Look> {
        let path = self.new.join(MARKER);
        let mut marker = match self.disk.open(&path) {
            Ok(marker) => marker,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                let keys = self.keys(self.new)?;
                if !keys.is_empty() {
                    // Keys a move put there since have its marker by them.
                    if self.is_there(&path)? {
                        return Ok(Look::Again);
                    }
                    self.warn_of_keys_left(&keys);
                    return Ok(Look::Settled);
                }
                match self.old_files() {
                    Ok(files) if files.is_empty() => return Ok(Look::Settled),
                    // Another launch empties the folder.
                    Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Look::Again),
                    files => files?,
                };
                self.disk.make_folder(self.new)?;
                match self.disk.create_new(&path) {
                    Err(e) if e.kind() == io::ErrorKind::AlreadyExists => return Ok(Look::Again),
                    made => made?,
                }
            }
            Err(e) => return self.without_marker(e),
        };
        if !marker.try_lock() {
            // Its move is going on in another launch, and is over, one way
            // or the other, once this has the lock.
            marker.lock()?;
            return Ok(Look::Again);
        }
        // A move that ended between the two calls above took it away.
        if !self.is_there(&path)? {
            return Ok(Look::Again);
        }
        match marker.read() {
            Ok(text) => match marker::read(&text) {
                State::Done => {
                    self.say("a move cut off after its last copy is finished");
                    let _ = self.disk.remove_file(&path);
                    return Ok(Look::Settled);
                }
                State::Copying(files) => {
                    self.say("a move cut off part way starts again");
                    self.undo(&files)?;
                }
                State::Unwritten => {
                    let keys = self.keys(self.new)?;
                    if !keys.is_empty() {
                        let _ = self.disk.remove_file(&path);
                        self.warn_of_keys_left(&keys);
                        return Ok(Look::Settled);
                    }
                }
            },
            Err(e) => return self.without_marker(e),
        }
        self.move_files(&mut *marker, &path)?;
        Ok(Look::Settled)
    }

    /// What to do with a marker that can't be opened or read, for `e`: the
    /// new folder is the one to use only if the old one has nothing.
    fn without_marker(&self, e: io::Error) -> io::Result<Look> {
        if !self.keys(self.new)?.is_empty() && self.old_files()?.is_empty() {
            return Ok(Look::Settled);
        }
        Err(e)
    }

    /// Removes the copies a move cut off had made of `files`. A copy whose
    /// old file is gone is the only one, so it stays.
    fn undo(&self, files: &[PathBuf]) -> io::Result<()> {
        for file in files {
            let copy = self.new.join(file);
            if self.is_there(&copy)? && self.is_there(&self.old.join(file))? {
                self.disk.remove_file(&copy)?;
            }
        }
        Ok(())
    }

    /// Moves every file of the old folder to the same place in the new one
    /// (module docs): all of them, or none. `marker` is the open marker at
    /// `path`, and this has its lock.
    fn move_files(&self, marker: &mut dyn Handle, path: &Path) -> io::Result<()> {
        let mut made = Vec::new();
        let (files, list) = match self.copy_all(marker, &mut made) {
            Ok(copied) => copied,
            Err(e) => {
                self.roll_back(&made, path);
                return Err(e);
            }
        };
        // The move's commit.
        if let Err(e) = marker.append(DONE).and_then(|()| marker.sync()) {
            // Not done after all, and that before any copy goes. If even
            // that fails, the copies stay: the marker says at the next
            // start which it is.
            marker.truncate(list).and_then(|()| marker.sync())?;
            self.roll_back(&made, path);
            return Err(e);
        }
        let mut left = Vec::new();
        for file in &files {
            let from = self.old.join(file);
            if let Err(e) = self.remove_old(&from, &self.new.join(file)) {
                left.push((from, e));
            }
        }
        self.remove_empty_folders(self.old);
        let _ = self.disk.remove_file(path);
        if !files.is_empty() {
            self.say(&format!(
                "moved {} files from {} to {}",
                files.len(),
                self.old.display(),
                self.new.display()
            ));
        }
        for (path, e) in left {
            self.say(&format!(
                "{} was copied but not removed: {e}",
                path.display()
            ));
        }
        Ok(())
    }

    /// Removes the copies `made`, then the marker at `path`, which lists
    /// them until all of them are gone.
    fn roll_back(&self, made: &[PathBuf], path: &Path) {
        let mut gone = true;
        for copy in made.iter().rev() {
            gone &= self.disk.remove_file(copy).is_ok();
        }
        if gone {
            let _ = self.disk.remove_file(path);
        }
    }

    /// Lists the old files in `marker`, then copies each: the files, and
    /// how long the list is. The copies it made are added to `made`, one
    /// cut short too.
    fn copy_all(
        &self,
        marker: &mut dyn Handle,
        made: &mut Vec<PathBuf>,
    ) -> io::Result<(Vec<PathBuf>, u64)> {
        let files = self.old_files()?;
        for file in &files {
            let to = self.new.join(file);
            if self.is_there(&to)? {
                let why = format!("{} is there already", to.display());
                return Err(io::Error::new(io::ErrorKind::AlreadyExists, why));
            }
        }
        let list = marker::list(&files)?;
        marker.truncate(0)?;
        marker.append(&list)?;
        marker.sync()?;
        for file in &files {
            let to = self.new.join(file);
            self.copy_new(&self.old.join(file), &to, made)
                .map_err(|e| io::Error::new(e.kind(), format!("{}: {e}", to.display())))?;
        }
        Ok((files, list.len() as u64))
    }

    /// Copies `from` to `to`, where there must be nothing yet, and flushes
    /// it.
    fn copy_new(&self, from: &Path, to: &Path, made: &mut Vec<PathBuf>) -> io::Result<()> {
        if let Some(folder) = to.parent() {
            self.disk.make_folder(folder)?;
        }
        let bytes = self.disk.read(from)?;
        let mut copy = self.disk.create_new(to)?;
        made.push(to.to_owned());
        copy.append(&bytes)?;
        copy.sync()
    }

    /// Removes the old file `from` if its copy `to` is there, as long as it
    /// is: another program may have taken the copy since.
    fn remove_old(&self, from: &Path, to: &Path) -> io::Result<()> {
        if self.disk.len(from)? != self.disk.len(to)? {
            return Err(io::Error::other("its copy changed"));
        }
        self.disk.remove_file(from)
    }

    /// Removes `dir` and the folders under it that are empty, deepest
    /// first.
    fn remove_empty_folders(&self, dir: &Path) {
        for (name, kind) in self.disk.entries(dir).unwrap_or_default() {
            if kind == Kind::Folder {
                self.remove_empty_folders(&dir.join(name));
            }
        }
        let _ = self.disk.remove_folder(dir);
    }

    /// The old folder's files, by their paths from it; none if it isn't
    /// there.
    fn old_files(&self) -> io::Result<Vec<PathBuf>> {
        let mut files = Vec::new();
        if self.is_there(self.old)? {
            list_files(self.disk, self.old, Path::new(""), &mut files)?;
        }
        Ok(files)
    }

    /// The keys of a [`FileStorage`](super::FileStorage) in `dir`: its
    /// `.ron` files and its `.ron.bak` files. A folder that isn't there
    /// holds none.
    fn keys(&self, dir: &Path) -> io::Result<BTreeSet<String>> {
        let entries = match self.disk.entries(dir) {
            Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
            entries => entries?,
        };
        let key = |(name, _): (OsString, Kind)| {
            let name = name.to_string_lossy();
            let main = name.strip_suffix(".bak").unwrap_or(&name);
            main.strip_suffix(".ron").map(str::to_owned)
        };
        Ok(entries.into_iter().filter_map(key).collect())
    }

    /// Warns when the old folder holds a key that is not in `keys`, those
    /// of the new one, which no move left so: an engine before the marker
    /// did, or the player. Neither folder can be told to be the newer, so
    /// nothing moves.
    fn warn_of_keys_left(&self, keys: &BTreeSet<String>) {
        let old = self.keys(self.old).unwrap_or_default();
        if !old.is_subset(keys) {
            (self.log)(
                Level::Warn,
                &format!(
                    "{} holds saves that aren't in {}, the folder in use",
                    self.old.display(),
                    self.new.display()
                ),
            );
        }
    }

    fn is_there(&self, path: &Path) -> io::Result<bool> {
        Ok(self.disk.len(path)?.is_some())
    }

    fn say(&self, line: &str) {
        (self.log)(Level::Info, line);
    }
}

/// Adds the files under `root.join(dir)` to `files`, by their paths from
/// `root`; links are left where they are.
fn list_files(
    disk: &dyn Disk,
    root: &Path,
    dir: &Path,
    files: &mut Vec<PathBuf>,
) -> io::Result<()> {
    for (name, kind) in disk.entries(&root.join(dir))? {
        let path = dir.join(name);
        match kind {
            Kind::Folder => list_files(disk, root, &path, files)?,
            Kind::File => files.push(path),
            Kind::Other => {}
        }
    }
    Ok(())
}

/// The user's Documents folder: the system's known folder, wherever it was
/// moved, or `%USERPROFILE%\Documents` if the system won't say.
#[cfg(windows)]
fn documents() -> Option<PathBuf> {
    known_documents().or_else(|| {
        std::env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("Documents"))
    })
}

/// Off Windows, no Documents folder is used.
#[cfg(not(windows))]
fn documents() -> Option<PathBuf> {
    None
}

/// The Documents known folder (`SHGetKnownFolderPath`).
#[cfg(windows)]
#[allow(unsafe_code)] // The one Win32 call that names the folder (ADR-0109).
fn known_documents() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt as _;

    use winapi::shared::winerror::S_OK;
    use winapi::um::combaseapi::CoTaskMemFree;
    use winapi::um::knownfolders::FOLDERID_Documents;
    use winapi::um::shlobj::SHGetKnownFolderPath;

    let mut path: *mut u16 = std::ptr::null_mut();
    // SAFETY: the folder id is a valid GUID, a null token is the current
    // user's, and `path` is a valid place for the answer.
    let result = unsafe {
        SHGetKnownFolderPath(&FOLDERID_Documents, 0, std::ptr::null_mut(), &raw mut path)
    };
    let found = if result == S_OK && !path.is_null() {
        // SAFETY: on `S_OK` `path` is a NUL-terminated wide string that
        // stays valid until it is freed below.
        let wide = unsafe {
            let mut len = 0;
            while *path.add(len) != 0 {
                len += 1;
            }
            std::slice::from_raw_parts(path, len)
        };
        Some(PathBuf::from(OsString::from_wide(wide)))
    } else {
        None
    };
    // SAFETY: the system allocated `path` (or left it null, which is
    // allowed), and it is freed once, whether the call succeeded or not.
    unsafe { CoTaskMemFree(path.cast()) };
    found.filter(|dir| !dir.as_os_str().is_empty())
}

#[cfg(test)]
mod tests;

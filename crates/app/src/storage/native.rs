//! [`FileStorage`]: one `.ron` file per key in the OS data directory.
//!
//! The data directory is resolved by hand from environment variables rather
//! than with the `directories` crate: it pulls in `dirs-sys`, which
//! unconditionally depends on `option-ext` (MPL-2.0), denied by ADR-0002 §8.

use std::fmt;
use std::fs;
use std::io::{self, Write as _};
use std::panic::{RefUnwindSafe, UnwindSafe};
use std::path::{Path, PathBuf};

use shuyi_ui::storage::{FileOps, KeyFiles, RenameFallback, Storage, StorageError};

#[cfg(test)]
mod fake_disk;

/// A [`Storage`] backed by one file per key, under the OS's per-app data
/// directory ([`data_dir`]).
///
/// The folder holds `<key>.ron`, the value, and `<key>.ron.bak`, the
/// value before it. A `<key>.ron.tmp` is there only between
/// a crash and the next write, which removes it. A sync of the folder
/// (Steam Auto-Cloud) must carry the `.bak` files with the `.ron` files:
/// a key whose `.ron` is gone reads its good `.bak`, so a save deleted on
/// one machine would come back from its backup on another.
///
/// A write puts the new value in `<key>.ron.tmp` and flushes it to the
/// disk, copies the old `<key>.ron` (when it is a good copy: not empty,
/// not all zero bytes, UTF-8) to `<key>.ron.bak` and flushes that, renames
/// the `.tmp` onto the `.ron`, and syncs the folder. A read of a `.ron`
/// that is missing, empty, all zero bytes or not UTF-8 beside a good
/// `.bak` reads the `.bak`, and logs a warning. What that promises:
///
/// - **a crash of the game**, on every OS: the key reads the old value or
///   the new one;
/// - **a power cut or a crash of the system**, on Linux (the Steam Deck)
///   and macOS: the key reads the old value or the new one, and a write
///   that returned `Ok` reads the new one, since the file and the folder
///   are flushed before it returns (`F_FULLFSYNC` on macOS). A file
///   system that can't sync a folder (it answers `Unsupported`) keeps the
///   rename only as well as it journals it;
/// - **a power cut** on Windows: `std` opens no folder for a sync, so the
///   folder isn't flushed. NTFS journals the rename, so the key reads the
///   old value or the new one, never damage; a write that returned in the
///   moments before the cut may read the old one.
///
/// A key written `""` or only `\0` characters keeps no backup, so it reads
/// back as written and not as damage.
///
/// A `.ron` whose text is damaged is read as it is: only the game can tell.
/// [`read_previous`](Storage::read_previous) then gives it the `.bak`, as
/// `shuyi_ui::storage::KeptSave` does for a save.
#[derive(Debug)]
pub struct FileStorage(KeyFiles<Folder>);

impl FileStorage {
    /// Locates (but does not create) the data directory of the game whose
    /// storage is called `name` ([`data_dir`]). Fails only if the OS has
    /// no usable home directory.
    pub fn new(name: &str) -> Result<Self, StorageError> {
        let dir = data_dir(name).ok_or_else(|| {
            StorageError::Backend("could not determine an OS data directory".to_owned())
        })?;
        Ok(Self::at(dir, Box::new(StdDisk), log_warning))
    }

    /// A storage in the folder `dir` (made on the first write).
    pub(crate) fn in_folder(dir: PathBuf) -> Self {
        Self::at(dir, Box::new(StdDisk), log_warning)
    }

    /// A storage in `dir`, through `disk`, that warns with `warn`. A
    /// failed rename is never made a remove and a rename: a desktop's file
    /// systems replace a file by a rename.
    fn at(dir: PathBuf, disk: Box<dyn Disk>, warn: fn(&str)) -> Self {
        Self(KeyFiles::new(
            Folder { dir, disk, warn },
            RenameFallback::Never,
        ))
    }
}

/// [`FileStorage`]'s [`FileOps`]: its folder, through a [`Disk`].
#[derive(Debug)]
struct Folder {
    dir: PathBuf,
    disk: Box<dyn Disk>,
    /// Where a read that falls back to a backup says so.
    warn: fn(&str),
}

impl FileOps for Folder {
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let path = self.dir.join(name);
        match self.disk.read(&path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(backend_error(&path, &e)),
        }
    }

    fn write_synced(&mut self, name: &str, bytes: &[u8]) -> Result<(), StorageError> {
        let path = self.dir.join(name);
        self.disk
            .write_synced(&path, bytes)
            .map_err(|e| backend_error(&path, &e))
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), StorageError> {
        let to = self.dir.join(to);
        self.disk
            .rename(&self.dir.join(from), &to)
            .map_err(|e| backend_error(&to, &e))
    }

    fn remove(&mut self, name: &str) -> Result<(), StorageError> {
        let path = self.dir.join(name);
        match self.disk.remove(&path) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => Err(backend_error(&path, &e)),
            _ => Ok(()),
        }
    }

    fn names(&self) -> Result<Vec<String>, StorageError> {
        self.disk
            .names(&self.dir)
            .map_err(|e| backend_error(&self.dir, &e))
    }

    /// A folder not made yet holds no keys.
    fn listed_names(&self) -> Result<Option<Vec<String>>, StorageError> {
        match self.disk.names(&self.dir) {
            Ok(names) => Ok(Some(names)),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(backend_error(&self.dir, &e)),
        }
    }

    /// At every write: a folder removed meanwhile is made again.
    fn make_folder(&mut self, _unswept: bool) -> Result<(), StorageError> {
        self.disk
            .create_dir_all(&self.dir)
            .map_err(|e| backend_error(&self.dir, &e))
    }

    fn sync_folder(&mut self, missing_ok: bool) -> Result<(), StorageError> {
        match self.disk.sync_dir(&self.dir) {
            Err(e) if missing_ok && e.kind() == io::ErrorKind::NotFound => Ok(()),
            synced => synced.map_err(|e| backend_error(&self.dir, &e)),
        }
    }

    fn error(&self, name: &str, message: &str) -> StorageError {
        StorageError::Backend(format!("{}: {message}", self.dir.join(name).display()))
    }

    fn warn(&self, key: &str, main: Option<&[u8]>) {
        // check-text: not player text (a warning for the log)
        (self.warn)(&format!("{key}: {}, read its backup instead", damage(main)));
    }
}

/// Logs a warning of [`FileStorage`]'s.
fn log_warning(message: &str) {
    // check-text: not player text (a warning for the log)
    log::warn!(target: "storage", "{message}");
}

/// The OS's per-app data directory for the game whose storage is called
/// `name`: that folder in `%APPDATA%` on Windows, in
/// `~/Library/Application Support` on macOS, in `$XDG_DATA_HOME` (or
/// `~/.local/share`) elsewhere on Unix. `None` if the relevant environment
/// variable isn't set.
pub fn data_dir(name: &str) -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        std::env::var_os("APPDATA").map(|dir| PathBuf::from(dir).join(name))
    }
    #[cfg(target_os = "macos")]
    {
        std::env::var_os("HOME").map(|home| {
            PathBuf::from(home)
                .join("Library/Application Support")
                .join(name)
        })
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        if let Some(xdg_data_home) = std::env::var_os("XDG_DATA_HOME") {
            Some(PathBuf::from(xdg_data_home).join(name))
        } else {
            std::env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share").join(name))
        }
    }
}

// It wraps a storage: a method of the trait it doesn't forward would fall
// back to the trait's own and hide what the storage under it does.
#[warn(clippy::missing_trait_methods)]
impl Storage for FileStorage {
    fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.0.read(key)
    }

    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.0.write(key, value)
    }

    fn delete(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.delete(key)
    }

    fn list(&self) -> Result<Vec<String>, StorageError> {
        self.0.list()
    }

    fn read_previous(&self, key: &str) -> Result<Option<String>, StorageError> {
        self.0.read_previous(key)
    }

    fn restore_previous(&mut self, key: &str) -> Result<(), StorageError> {
        self.0.restore_previous(key)
    }
}

/// Why a main file that is not a good copy (not empty, not all zero
/// bytes, UTF-8) isn't, for the warning.
// check-text: not player text (a warning for the log)
fn damage(main: Option<&[u8]>) -> &'static str {
    match main {
        None => "the file is missing",
        Some([]) => "the file is empty",
        Some(bytes) if bytes.iter().all(|&b| b == 0) => "the file is all zero bytes",
        Some(_) => "the file is not UTF-8",
    }
}

fn backend_error(path: &Path, e: &io::Error) -> StorageError {
    StorageError::Backend(format!("{}: {e}", path.display()))
}

/// The file calls [`FileStorage`] makes: [`StdDisk`] in the game, a fake
/// that can lose the power in the tests. `Send`, `Sync` and unwind safe,
/// as [`FileStorage`] has always been.
trait Disk: fmt::Debug + Send + Sync + UnwindSafe + RefUnwindSafe {
    /// A file's bytes.
    fn read(&self, path: &Path) -> io::Result<Vec<u8>>;
    /// Creates (or empties) a file, writes `bytes` and flushes them to the
    /// disk.
    fn write_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()>;
    fn rename(&self, from: &Path, to: &Path) -> io::Result<()>;
    fn remove(&self, path: &Path) -> io::Result<()>;
    /// Flushes a folder's names to the disk, so a rename survives the
    /// power.
    fn sync_dir(&self, dir: &Path) -> io::Result<()>;
    /// The file names in a folder.
    fn names(&self, dir: &Path) -> io::Result<Vec<String>>;
    fn create_dir_all(&self, dir: &Path) -> io::Result<()>;
}

/// The [`Disk`] of `std::fs`.
#[derive(Debug)]
struct StdDisk;

impl Disk for StdDisk {
    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        fs::read(path)
    }

    fn write_synced(&self, path: &Path, bytes: &[u8]) -> io::Result<()> {
        let mut file = fs::File::create(path)?;
        file.write_all(bytes)?;
        file.sync_all()
    }

    fn rename(&self, from: &Path, to: &Path) -> io::Result<()> {
        fs::rename(from, to)
    }

    fn remove(&self, path: &Path) -> io::Result<()> {
        fs::remove_file(path)
    }

    /// On Unix, opens the folder and syncs it; a file system that doesn't
    /// sync folders (`Unsupported`, `InvalidInput`) is not an error.
    #[cfg(unix)]
    fn sync_dir(&self, dir: &Path) -> io::Result<()> {
        match fs::File::open(dir).and_then(|folder| folder.sync_all()) {
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::Unsupported | io::ErrorKind::InvalidInput
                ) =>
            {
                Ok(())
            }
            result => result,
        }
    }

    /// On Windows, nothing: `std` opens no folder for a sync, and NTFS
    /// journals the rename.
    #[cfg(not(unix))]
    fn sync_dir(&self, _dir: &Path) -> io::Result<()> {
        Ok(())
    }

    fn names(&self, dir: &Path) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in fs::read_dir(dir)? {
            if let Ok(name) = entry?.file_name().into_string() {
                names.push(name);
            }
        }
        Ok(names)
    }

    fn create_dir_all(&self, dir: &Path) -> io::Result<()> {
        fs::create_dir_all(dir)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shuyi_ui::storage::conformance_suite;
    use std::cell::RefCell;

    thread_local! {
        static WARNINGS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    }

    /// The tests' `warn`: keeps the warning for [`warnings`].
    fn catch(message: &str) {
        WARNINGS.with(|warnings| warnings.borrow_mut().push(message.to_owned()));
    }

    /// The warnings this test's storage gave since the last call.
    fn warnings() -> Vec<String> {
        WARNINGS.with(RefCell::take)
    }

    fn storage_in(dir: PathBuf) -> FileStorage {
        FileStorage::at(dir, Box::new(StdDisk), catch)
    }

    fn storage() -> (FileStorage, tempfile::TempDir) {
        let tmp = tempfile::tempdir().unwrap();
        (storage_in(tmp.path().to_owned()), tmp)
    }

    fn files(dir: &Path) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn passes_the_conformance_suite() {
        let (mut storage, _tmp) = storage();
        conformance_suite(&mut storage);
    }

    #[test]
    fn the_storage_stays_send_sync_and_unwind_safe() {
        fn auto_traits<T: Send + Sync + UnwindSafe + RefUnwindSafe>() {}
        auto_traits::<FileStorage>();
    }

    #[test]
    fn writes_are_atomic_and_do_not_leave_tmp_files_behind() {
        let (mut storage, tmp) = storage();
        storage.write("save-slot-1", "abc").unwrap();
        assert_eq!(files(tmp.path()), ["save-slot-1.ron"]);
    }

    #[test]
    fn a_second_write_keeps_the_first_value_as_the_backup() {
        let (mut storage, tmp) = storage();
        storage.write("save-slot-1", "first").unwrap();
        storage.write("save-slot-1", "second").unwrap();
        assert_eq!(
            files(tmp.path()),
            ["save-slot-1.ron", "save-slot-1.ron.bak"]
        );
        let bak = fs::read_to_string(tmp.path().join("save-slot-1.ron.bak")).unwrap();
        assert_eq!(bak, "first");
        assert_eq!(
            storage.read("save-slot-1").unwrap(),
            Some("second".to_owned())
        );
    }

    #[test]
    fn a_damaged_main_file_reads_its_backup_and_warns_why() {
        let damages: [(&str, Option<&[u8]>); 4] = [
            ("the file is missing", None),
            ("the file is empty", Some(b"")),
            ("the file is all zero bytes", Some(b"\0\0\0\0")),
            ("the file is not UTF-8", Some(b"\xff\xfe(gold")),
        ];
        for (why, bytes) in damages {
            let (mut storage, tmp) = storage();
            storage.write("save-slot-1", "first").unwrap();
            storage.write("save-slot-1", "second").unwrap();
            let main = tmp.path().join("save-slot-1.ron");
            match bytes {
                Some(bytes) => fs::write(&main, bytes).unwrap(),
                None => fs::remove_file(&main).unwrap(),
            }
            assert_eq!(
                storage.read("save-slot-1").unwrap(),
                Some("first".to_owned()),
                "{why}"
            );
            assert_eq!(
                warnings(),
                [format!("save-slot-1: {why}, read its backup instead")]
            );
        }
    }

    #[test]
    fn without_a_backup_a_damaged_main_file_reads_as_it_is() {
        let (storage, tmp) = storage();
        let main = tmp.path().join("save-slot-1.ron");
        assert_eq!(storage.read("save-slot-1").unwrap(), None);
        fs::write(&main, b"").unwrap();
        assert_eq!(storage.read("save-slot-1").unwrap(), Some(String::new()));
        fs::write(&main, b"\0\0").unwrap();
        assert_eq!(
            storage.read("save-slot-1").unwrap(),
            Some("\0\0".to_owned())
        );
        fs::write(&main, b"\xff\xfe").unwrap();
        assert!(matches!(
            storage.read("save-slot-1"),
            Err(StorageError::Backend(_))
        ));
        assert_eq!(warnings(), Vec::<String>::new());
    }

    /// Two good saves, then a main file whose text is cut short: the first
    /// save is recovered, and the game goes on from it.
    #[test]
    fn a_save_cut_short_is_recovered_and_the_game_goes_on_from_it() {
        // The engine's own save of a `version` and a number.
        use shuyi_ui::screens::levels::LevelProgress;
        use shuyi_ui::storage::{KeepError, Kept, KeptSave};

        let (mut storage, tmp) = storage();
        let mut kept = KeptSave::new("save-slot-1");
        kept.write(&mut storage, &LevelProgress::new(1)).unwrap();
        kept.write(&mut storage, &LevelProgress::new(2)).unwrap();
        let main = tmp.path().join("save-slot-1.ron");
        fs::write(&main, "(gold: ").unwrap();

        assert_eq!(kept.read(&storage), Kept::Recovered(LevelProgress::new(1)));
        assert_eq!(
            kept.write(&mut storage, &LevelProgress::new(3)),
            Err(KeepError::WouldOverwrite)
        );
        assert_eq!(fs::read_to_string(&main).unwrap(), "(gold: ");

        kept.allow_overwrite();
        kept.write(&mut storage, &LevelProgress::new(3)).unwrap();
        assert_eq!(kept.read(&storage), Kept::Save(LevelProgress::new(3)));
        assert_eq!(
            storage.read_previous("save-slot-1").unwrap().as_deref(),
            Some("(version:1,furthest:1)")
        );
        assert_eq!(
            files(tmp.path()),
            ["save-slot-1.ron", "save-slot-1.ron.bak"]
        );
    }

    #[test]
    fn a_damaged_backup_is_not_read() {
        let (storage, tmp) = storage();
        fs::write(tmp.path().join("save-slot-1.ron"), b"").unwrap();
        fs::write(tmp.path().join("save-slot-1.ron.bak"), b"\0\0").unwrap();
        assert_eq!(storage.read("save-slot-1").unwrap(), Some(String::new()));
        assert_eq!(warnings(), Vec::<String>::new());
    }

    #[test]
    fn writing_an_empty_or_zero_value_removes_the_backup_and_reads_back() {
        for value in ["", "\0\0"] {
            let (mut storage, tmp) = storage();
            storage.write("save-slot-1", "first").unwrap();
            storage.write("save-slot-1", "second").unwrap();
            storage.write("save-slot-1", value).unwrap();
            assert_eq!(files(tmp.path()), ["save-slot-1.ron"], "{value:?}");
            assert_eq!(storage.read("save-slot-1").unwrap(), Some(value.to_owned()));
            assert_eq!(warnings(), Vec::<String>::new());
        }
    }

    #[test]
    fn a_tmp_file_a_crash_left_is_ignored_and_gone_after_the_next_write() {
        let (mut storage, tmp) = storage();
        fs::write(tmp.path().join("save-slot-1.ron.tmp"), "(gold: 2").unwrap();
        assert_eq!(storage.read("save-slot-1").unwrap(), None);
        assert_eq!(storage.list().unwrap(), Vec::<String>::new());
        storage.write("settings", "{}").unwrap();
        assert_eq!(files(tmp.path()), ["settings.ron"]);
    }

    /// A folder as the storage left it before its rules moved into
    /// `KeyFiles`: one key with a backup, one whose main file a power
    /// cut emptied, and a `.tmp` a crash left. It reads back the same.
    #[test]
    fn a_folder_written_before_key_files_reads_back_the_same() {
        let (mut storage, tmp) = storage();
        for (name, bytes) in [
            ("save-slot-1.ron", &b"(gold: 2)"[..]),
            ("save-slot-1.ron.bak", b"(gold: 1)"),
            ("settings.ron", b"\0\0\0"),
            ("settings.ron.bak", b"(volume: 80)"),
            ("save-slot-2.ron.tmp", b"(gold: "),
        ] {
            fs::write(tmp.path().join(name), bytes).unwrap();
        }
        assert_eq!(storage.list().unwrap(), ["save-slot-1", "settings"]);
        assert_eq!(
            storage.read("save-slot-1").unwrap().as_deref(),
            Some("(gold: 2)")
        );
        assert_eq!(
            storage.read("settings").unwrap().as_deref(),
            Some("(volume: 80)")
        );
        assert_eq!(storage.read("save-slot-2").unwrap(), None);
        assert_eq!(
            warnings(),
            ["settings: the file is all zero bytes, read its backup instead"]
        );
        storage.write("save-slot-1", "(gold: 3)").unwrap();
        assert_eq!(
            files(tmp.path()),
            [
                "save-slot-1.ron",
                "save-slot-1.ron.bak",
                "settings.ron",
                "settings.ron.bak"
            ]
        );
        let bak = fs::read_to_string(tmp.path().join("save-slot-1.ron.bak")).unwrap();
        assert_eq!(bak, "(gold: 2)");
    }

    #[test]
    fn delete_removes_the_backup_too() {
        let (mut storage, tmp) = storage();
        storage.write("save-slot-1", "first").unwrap();
        storage.write("save-slot-1", "second").unwrap();
        storage.delete("save-slot-1").unwrap();
        assert_eq!(files(tmp.path()), Vec::<String>::new());
        assert_eq!(storage.read("save-slot-1").unwrap(), None);
    }

    #[test]
    fn list_names_keys_and_good_lone_backups_but_never_bak_or_tmp_files() {
        let (storage, tmp) = storage();
        for (name, bytes) in [
            ("main.ron", &b"1"[..]),
            ("main.ron.bak", b"0"),
            ("lone-backup.ron.bak", b"1"),
            ("empty-backup.ron.bak", b""),
            ("left.ron.tmp", b"1"),
        ] {
            fs::write(tmp.path().join(name), bytes).unwrap();
        }
        assert_eq!(storage.list().unwrap(), ["lone-backup", "main"]);
    }

    #[test]
    fn creates_the_directory_on_first_write() {
        let tmp = tempfile::tempdir().unwrap();
        let dir = tmp.path().join("nested").join("data");
        let mut storage = storage_in(dir.clone());
        assert!(!dir.exists());
        storage.write("settings", "{}").unwrap();
        assert!(dir.exists());
        assert_eq!(storage.read("settings").unwrap(), Some("{}".to_owned()));
    }

    #[test]
    fn missing_directory_lists_as_empty_not_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let mut storage = storage_in(tmp.path().join("never-created"));
        assert_eq!(storage.list().unwrap(), Vec::<String>::new());
        storage.delete("settings").unwrap();
    }

    #[test]
    fn the_data_directory_is_the_storage_name_in_the_os_data_folder() {
        let dir = data_dir("some-game");
        assert!(
            dir.as_ref().is_some_and(|d| d.ends_with("some-game")),
            "{dir:?}"
        );
        #[cfg(target_os = "windows")]
        assert_eq!(
            dir,
            std::env::var_os("APPDATA").map(|d| PathBuf::from(d).join("some-game"))
        );
    }
}

//! [`KeyFiles`]: the crash-safe protocol of a [`Storage`] that keeps one
//! file per key in a folder, written once for every backend with files
//! (the desktop's, the Playdate's), over the few calls a backend gives in
//! a [`FileOps`].
//!
//! The folder holds `<key>.ron`, the value, and `<key>.ron.bak`, the value
//! before it. A `<key>.ron.tmp` is there only between a crash and the next
//! storage's first write, which removes it.
//!
//! A write puts the new value in `<key>.ron.tmp` and flushes it, copies the
//! old `<key>.ron` (when it is a good copy: not empty, not all zero bytes,
//! UTF-8) to `<key>.ron.bak` and flushes that, renames the `.tmp` onto the
//! `.ron`, and syncs the folder. A read of a `.ron` that is missing, empty,
//! all zero bytes or not UTF-8 beside a good `.bak` reads the `.bak`. A key
//! written `""` or only `\0` characters keeps no backup, so it reads back as
//! written and not as damage.
//!
//! A text that is all of that and still no save is for the game to tell:
//! [`Storage::read_previous`] gives it the good `.bak`, and
//! [`Storage::restore_previous`] puts it back as the `.ron`, through the
//! `.tmp` and the rename, and leaves the `.bak` as it is.

use super::{Storage, StorageError, check_key};
use crate::prelude::*;
use alloc::collections::BTreeSet;
use core::fmt;

/// The file calls [`KeyFiles`] makes, in its one folder, by file name
/// (`save-slot-1.ron`): a backend's adapter puts them on its files and
/// turns its errors into [`StorageError`]s that name the file.
pub trait FileOps: fmt::Debug {
    /// The bytes of file `name`; `None` if there is no such file.
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, StorageError>;
    /// Creates (or empties) file `name`, writes `bytes` and flushes them.
    fn write_synced(&mut self, name: &str, bytes: &[u8]) -> Result<(), StorageError>;
    /// Moves file `from` to `to`, replacing `to` where the files allow it.
    fn rename(&mut self, from: &str, to: &str) -> Result<(), StorageError>;
    /// Removes file `name`; not an error if it isn't there.
    fn remove(&mut self, name: &str) -> Result<(), StorageError>;
    /// The names in the folder, for the first write's sweep: a folder that
    /// can't be listed is an error, and the next write sweeps again.
    fn names(&self) -> Result<Vec<String>, StorageError>;
    /// The names in the folder, for [`Storage::list`]; `None` if it holds
    /// no keys because it isn't there. Without it, [`names`](Self::names).
    fn listed_names(&self) -> Result<Option<Vec<String>>, StorageError> {
        self.names().map(Some)
    }
    /// Makes the folder if it isn't there. Called before every write, with
    /// `unswept` true until a write of this storage has swept the folder:
    /// an adapter may do it only then.
    fn make_folder(&mut self, unswept: bool) -> Result<(), StorageError>;
    /// Flushes the folder's names, so a rename or a remove survives the
    /// power: after every write, and every delete with `missing_ok`, when
    /// a folder that isn't there (a delete of a key never written) is not
    /// an error. Without it, nothing.
    fn sync_folder(&mut self, _missing_ok: bool) -> Result<(), StorageError> {
        Ok(())
    }
    /// The error `message` about file `name`.
    fn error(&self, name: &str, message: &str) -> StorageError;
    /// A read of `key` gave its backup, because its main file (`None`:
    /// missing) is not a good copy. Without it, nothing.
    fn warn(&self, _key: &str, _main: Option<&[u8]>) {}
    /// Whether [`Storage::list`] names `key`, a file's name without its
    /// `.ron` or `.ron.bak`. Without it, every one.
    fn lists(&self, _key: &str) -> bool {
        true
    }
}

/// What a write does when the rename of its `.tmp` onto the `.ron` fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum RenameFallback {
    /// The write fails, and the old `.ron` stays: what a file system that
    /// replaces a file by a rename needs (every desktop).
    Never,
    /// The old `.ron` is removed, and the rename tried again; meanwhile its
    /// `.bak` holds the old value. Only for files that won't move a file
    /// onto another (the Playdate's SDK).
    RemoveThenRename,
}

/// A [`Storage`] of one file per key in a folder, crash-safe as the module
/// says, over a backend's [`FileOps`].
#[derive(Debug)]
pub struct KeyFiles<F> {
    files: F,
    fallback: RenameFallback,
    /// Whether a write has removed the `.tmp` files a crash left.
    swept: bool,
}

impl<F: FileOps> KeyFiles<F> {
    /// The storage over `files`, whose failed renames do `fallback`.
    pub const fn new(files: F, fallback: RenameFallback) -> Self {
        Self {
            files,
            fallback,
            swept: false,
        }
    }

    /// The files it writes through.
    pub const fn files(&self) -> &F {
        &self.files
    }

    /// The backup's text, if it is a good copy.
    fn backup(&self, key: &str) -> Result<Option<String>, StorageError> {
        let bytes = self.files.read(&bak_name(key))?;
        Ok(bytes
            .filter(|bytes| is_good(bytes))
            .and_then(|bytes| String::from_utf8(bytes).ok()))
    }

    /// [`backup`](Self::backup), or `None` if it can't be read.
    fn good_backup(&self, key: &str) -> Option<String> {
        self.backup(key).ok().flatten()
    }

    /// Makes the folder, and sweeps it before this storage's first write.
    fn ready_folder(&mut self) -> Result<(), StorageError> {
        self.files.make_folder(!self.swept)?;
        if !self.swept {
            self.sweep()?;
            self.swept = true;
        }
        Ok(())
    }

    /// Removes the `.tmp` files a crash left in the folder.
    fn sweep(&mut self) -> Result<(), StorageError> {
        let names = self.files.names()?;
        for name in names.iter().filter(|name| name.ends_with(".ron.tmp")) {
            self.files.remove(name)?;
        }
        Ok(())
    }

    /// Moves the `.tmp` onto the `.ron`, as [`RenameFallback`] says.
    fn replace(&mut self, tmp: &str, dest: &str) -> Result<(), StorageError> {
        match self.fallback {
            RenameFallback::Never => self.files.rename(tmp, dest),
            RenameFallback::RemoveThenRename => {
                if self.files.rename(tmp, dest).is_ok() {
                    return Ok(());
                }
                self.files.remove(dest)?;
                self.files.rename(tmp, dest)
            }
        }
    }
}

fn main_name(key: &str) -> String {
    format!("{key}.ron")
}

fn tmp_name(key: &str) -> String {
    format!("{key}.ron.tmp")
}

fn bak_name(key: &str) -> String {
    format!("{key}.ron.bak")
}

/// Whether a file's bytes are a good copy of a value: not empty, not all
/// zero bytes (what a power cut can leave), and UTF-8.
pub(super) fn is_good(bytes: &[u8]) -> bool {
    !bytes.is_empty() && bytes.iter().any(|&b| b != 0) && core::str::from_utf8(bytes).is_ok()
}

impl<F: FileOps> Storage for KeyFiles<F> {
    fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        check_key(key)?;
        let name = main_name(key);
        let main = self.files.read(&name)?;
        if !main.as_deref().is_some_and(is_good)
            && let Some(backup) = self.good_backup(key)
        {
            self.files.warn(key, main.as_deref());
            return Ok(Some(backup));
        }
        main.map(String::from_utf8)
            .transpose()
            .map_err(|e| self.files.error(&name, &format!("{e}")))
    }

    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        check_key(key)?;
        self.ready_folder()?;
        let tmp = tmp_name(key);
        self.files.write_synced(&tmp, value.as_bytes())?;
        let dest = main_name(key);
        let bak = bak_name(key);
        if is_good(value.as_bytes()) {
            if let Some(old) = self.files.read(&dest)?.filter(|old| is_good(old)) {
                self.files.write_synced(&bak, &old)?;
            }
        } else {
            self.files.remove(&bak)?;
        }
        self.replace(&tmp, &dest)?;
        self.files.sync_folder(false)
    }

    fn delete(&mut self, key: &str) -> Result<(), StorageError> {
        check_key(key)?;
        self.files.remove(&bak_name(key))?;
        self.files.remove(&main_name(key))?;
        self.files.sync_folder(true)
    }

    fn list(&self) -> Result<Vec<String>, StorageError> {
        let Some(names) = self.files.listed_names()? else {
            return Ok(Vec::new());
        };
        let mut keys = BTreeSet::new();
        for name in &names {
            if let Some(key) = name.strip_suffix(".ron") {
                if self.files.lists(key) {
                    keys.insert(key.to_owned());
                }
            } else if let Some(key) = name.strip_suffix(".ron.bak")
                && self.files.lists(key)
                && !names.contains(&main_name(key))
                && self.good_backup(key).is_some()
            {
                keys.insert(key.to_owned());
            }
        }
        Ok(keys.into_iter().collect())
    }

    fn read_previous(&self, key: &str) -> Result<Option<String>, StorageError> {
        check_key(key)?;
        self.backup(key)
    }

    fn restore_previous(&mut self, key: &str) -> Result<(), StorageError> {
        check_key(key)?;
        let Some(backup) = self.backup(key)? else {
            return Ok(());
        };
        self.ready_folder()?;
        let tmp = tmp_name(key);
        self.files.write_synced(&tmp, backup.as_bytes())?;
        self.replace(&tmp, &main_name(key))?;
        self.files.sync_folder(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::{PowerCutRig, conformance_suite, power_cut_suite};
    use alloc::collections::BTreeMap;
    use alloc::rc::Rc;
    use core::cell::RefCell;

    /// The fake's folder: what each call did, and when the power goes.
    #[derive(Debug, Default)]
    struct Folder {
        /// The files as the folder shows them now.
        files: BTreeMap<String, Vec<u8>>,
        /// The files as at its last sync: what a power cut leaves.
        durable: BTreeMap<String, Vec<u8>>,
        /// Whether a rename onto a file that's there fails.
        refuses: bool,
        /// Each change, in order: `write a`, `rename a b`, `remove a`.
        calls: Vec<String>,
        /// Operations left before the power goes, if it is going.
        ops_left: Option<u32>,
        /// What a read that gave a backup warned.
        warnings: Vec<String>,
        /// Whether a sync of the folder fails.
        sync_fails: bool,
    }

    impl Folder {
        fn op(&mut self) -> Result<(), StorageError> {
            match &mut self.ops_left {
                Some(0) => Err(StorageError::Backend("the power is off".to_owned())),
                Some(left) => {
                    *left -= 1;
                    Ok(())
                }
                None => Ok(()),
            }
        }
    }

    /// A [`FileOps`] over a shared fake folder: a clone is the same folder.
    #[derive(Debug, Clone, Default)]
    struct Fake(Rc<RefCell<Folder>>);

    impl Fake {
        fn refusing() -> Self {
            let fake = Self::default();
            fake.0.borrow_mut().refuses = true;
            fake
        }

        fn put(&self, name: &str, bytes: &[u8]) {
            let mut folder = self.0.borrow_mut();
            folder.files.insert(name.to_owned(), bytes.to_vec());
            folder.durable = folder.files.clone();
        }

        fn names(&self) -> Vec<String> {
            self.0.borrow().files.keys().cloned().collect()
        }

        fn take_calls(&self) -> Vec<String> {
            core::mem::take(&mut self.0.borrow_mut().calls)
        }

        fn take_warnings(&self) -> Vec<String> {
            core::mem::take(&mut self.0.borrow_mut().warnings)
        }
    }

    impl FileOps for Fake {
        fn read(&self, name: &str) -> Result<Option<Vec<u8>>, StorageError> {
            Ok(self.0.borrow().files.get(name).cloned())
        }

        fn write_synced(&mut self, name: &str, bytes: &[u8]) -> Result<(), StorageError> {
            let mut folder = self.0.borrow_mut();
            folder.op()?;
            folder.calls.push(format!("write {name}"));
            folder.files.insert(name.to_owned(), Vec::new());
            folder.op()?;
            folder.files.insert(name.to_owned(), bytes.to_vec());
            Ok(())
        }

        fn rename(&mut self, from: &str, to: &str) -> Result<(), StorageError> {
            let mut folder = self.0.borrow_mut();
            folder.op()?;
            if folder.refuses && folder.files.contains_key(to) {
                return Err(StorageError::Backend(format!("{to} is there")));
            }
            let bytes = folder
                .files
                .remove(from)
                .ok_or_else(|| StorageError::Backend(format!("no file {from}")))?;
            folder.files.insert(to.to_owned(), bytes);
            folder.calls.push(format!("rename {from} {to}"));
            Ok(())
        }

        fn remove(&mut self, name: &str) -> Result<(), StorageError> {
            let mut folder = self.0.borrow_mut();
            if folder.files.contains_key(name) {
                folder.op()?;
                folder.files.remove(name);
                folder.calls.push(format!("remove {name}"));
            }
            Ok(())
        }

        fn names(&self) -> Result<Vec<String>, StorageError> {
            if self.0.borrow().ops_left == Some(0) {
                return Err(StorageError::Backend("the power is off".to_owned()));
            }
            Ok(Fake::names(self))
        }

        fn make_folder(&mut self, unswept: bool) -> Result<(), StorageError> {
            if unswept {
                self.0.borrow_mut().calls.push("make folder".to_owned());
            }
            Ok(())
        }

        fn sync_folder(&mut self, _: bool) -> Result<(), StorageError> {
            let mut folder = self.0.borrow_mut();
            folder.op()?;
            folder.calls.push("sync".to_owned());
            if folder.sync_fails {
                return Err(StorageError::Backend("the sync failed".to_owned()));
            }
            folder.durable = folder.files.clone();
            Ok(())
        }

        fn error(&self, name: &str, message: &str) -> StorageError {
            StorageError::Backend(format!("{name}: {message}"))
        }

        fn warn(&self, key: &str, main: Option<&[u8]>) {
            let why = if main.is_some() { "damaged" } else { "missing" };
            self.0.borrow_mut().warnings.push(format!("{key}: {why}"));
        }

        fn lists(&self, key: &str) -> bool {
            key != "hidden"
        }
    }

    fn storage(fake: &Fake, fallback: RenameFallback) -> KeyFiles<Fake> {
        KeyFiles::new(fake.clone(), fallback)
    }

    const BOTH: [(RenameFallback, bool); 2] = [
        (RenameFallback::Never, false),
        (RenameFallback::RemoveThenRename, true),
    ];

    #[test]
    fn it_passes_the_conformance_suite_with_either_fallback() {
        conformance_suite(&mut storage(&Fake::default(), RenameFallback::Never));
        conformance_suite(&mut storage(
            &Fake::refusing(),
            RenameFallback::RemoveThenRename,
        ));
    }

    /// The fake, crashing: a crash of the game keeps every file as it
    /// was, a power cut only what the last sync made durable.
    #[derive(Debug)]
    struct Rig {
        fake: Fake,
        fallback: RenameFallback,
        storage: KeyFiles<Fake>,
        power_cut: bool,
    }

    impl PowerCutRig for Rig {
        fn storage(&mut self) -> &mut dyn Storage {
            &mut self.storage
        }

        fn cut_after(&mut self, ops: u32) {
            self.fake.0.borrow_mut().ops_left = Some(ops);
        }

        fn restart(&mut self) {
            {
                let mut folder = self.fake.0.borrow_mut();
                if self.power_cut {
                    folder.files = folder.durable.clone();
                } else {
                    folder.durable = folder.files.clone();
                }
                folder.ops_left = None;
            }
            self.storage = storage(&self.fake, self.fallback);
        }
    }

    #[test]
    fn a_crash_between_any_two_steps_reads_the_old_value_or_the_new() {
        for (fallback, refuses) in BOTH {
            for power_cut in [false, true] {
                let fake = if refuses {
                    Fake::refusing()
                } else {
                    Fake::default()
                };
                power_cut_suite(&mut Rig {
                    storage: storage(&fake, fallback),
                    fake,
                    fallback,
                    power_cut,
                });
            }
        }
    }

    #[test]
    fn the_copy_is_given_when_good_and_put_back_through_the_tmp() {
        for (fallback, refuses) in BOTH {
            let fake = if refuses {
                Fake::refusing()
            } else {
                Fake::default()
            };
            let mut files = storage(&fake, fallback);
            assert_eq!(files.read_previous("slot"), Ok(None));
            files.restore_previous("slot").unwrap();
            assert_eq!(fake.take_calls(), Vec::<String>::new());
            fake.put("slot.ron", b"(half");
            for bad in [&b""[..], b"\0", b"\xff"] {
                fake.put("slot.ron.bak", bad);
                assert_eq!(files.read_previous("slot"), Ok(None));
                files.restore_previous("slot").unwrap();
                assert_eq!(files.read("slot").unwrap().as_deref(), Some("(half"));
            }
            fake.put("slot.ron.bak", b"(a)");
            fake.put("left.ron.tmp", b"(b");
            assert_eq!(files.read_previous("slot").unwrap().as_deref(), Some("(a)"));
            files.restore_previous("slot").unwrap();
            let mut calls = vec!["make folder", "remove left.ron.tmp", "write slot.ron.tmp"];
            if refuses {
                calls.push("remove slot.ron");
            }
            calls.extend(["rename slot.ron.tmp slot.ron", "sync"]);
            assert_eq!(fake.take_calls(), calls, "{fallback:?}");
            assert_eq!(files.read("slot").unwrap().as_deref(), Some("(a)"));
            assert_eq!(files.read_previous("slot").unwrap().as_deref(), Some("(a)"));
            assert!(files.read_previous("a/b").is_err());
            assert!(files.restore_previous("a/b").is_err());
        }
    }

    /// Two good saves, the last then damaged: the game goes on from the
    /// one before it, and the power goes after each step of putting it back
    /// and of the write. There is a save that reads after every one.
    #[test]
    fn a_crash_while_going_on_from_the_copy_leaves_a_save_that_reads() {
        use crate::storage::{Kept, KeptSave};
        use shuyi_core::save::SaveFormat;

        #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        struct Toy {
            version: u32,
            gold: u32,
        }
        impl SaveFormat for Toy {
            const NAME: &'static str = "Toy";
            const VERSION: u32 = 1;
        }
        let toy = |gold| Toy { version: 1, gold };

        for (fallback, refuses) in BOTH {
            for power_cut in [false, true] {
                let mut finished = false;
                for ops in 0..50 {
                    let fake = if refuses {
                        Fake::refusing()
                    } else {
                        Fake::default()
                    };
                    let mut rig = Rig {
                        storage: storage(&fake, fallback),
                        fake: fake.clone(),
                        fallback,
                        power_cut,
                    };
                    let mut kept = KeptSave::new("slot");
                    kept.write(rig.storage(), &toy(1)).unwrap();
                    kept.write(rig.storage(), &toy(2)).unwrap();
                    fake.put("slot.ron", b"(gold: ");
                    rig.restart();
                    assert_eq!(kept.read(rig.storage()), Kept::Recovered(toy(1)));
                    kept.allow_overwrite();

                    rig.cut_after(ops);
                    let written = kept.write(rig.storage(), &toy(3));
                    rig.restart();

                    let read = KeptSave::<Toy>::new("slot").read(rig.storage());
                    let at = format!("{fallback:?}, {power_cut}, cut after {ops}: {read:?}");
                    if written.is_ok() {
                        assert_eq!(read, Kept::Save(toy(3)), "{at}");
                        finished = true;
                        break;
                    }
                    let save = read.into_save();
                    assert!(save == Some(toy(1)) || save == Some(toy(3)), "{at}");
                }
                assert!(finished);
            }
        }
    }

    #[test]
    fn a_write_goes_tmp_then_bak_then_rename() {
        for (fallback, refuses) in BOTH {
            let fake = if refuses {
                Fake::refusing()
            } else {
                Fake::default()
            };
            let mut files = storage(&fake, fallback);
            files.write("slot", "(a)").unwrap();
            fake.take_calls();
            files.write("slot", "(b)").unwrap();
            let rename = ["rename slot.ron.tmp slot.ron", "sync"];
            let calls: Vec<&str> = if refuses {
                [
                    "write slot.ron.tmp",
                    "write slot.ron.bak",
                    "remove slot.ron",
                ]
                .into_iter()
                .chain(rename)
                .collect()
            } else {
                ["write slot.ron.tmp", "write slot.ron.bak"]
                    .into_iter()
                    .chain(rename)
                    .collect()
            };
            assert_eq!(fake.take_calls(), calls, "{fallback:?}");
            assert_eq!(files.read("slot").unwrap().as_deref(), Some("(b)"));
        }
    }

    #[test]
    fn without_the_fallback_a_failed_rename_fails_and_keeps_the_old_file() {
        let fake = Fake::refusing();
        let mut files = storage(&fake, RenameFallback::Never);
        fake.put("slot.ron", b"(a)");
        assert!(matches!(
            files.write("slot", "(b)"),
            Err(StorageError::Backend(_))
        ));
        assert!(
            !fake
                .take_calls()
                .iter()
                .any(|call| call == "remove slot.ron"),
            "the main file was removed"
        );
        assert_eq!(files.read("slot").unwrap().as_deref(), Some("(a)"));
    }

    #[test]
    fn a_bad_main_file_reads_a_good_backup_and_warns() {
        for main in [None, Some(&b""[..]), Some(b"\0\0"), Some(b"\xff(")] {
            let fake = Fake::default();
            if let Some(main) = main {
                fake.put("slot.ron", main);
            }
            fake.put("slot.ron.bak", b"(a)");
            let files = storage(&fake, RenameFallback::Never);
            assert_eq!(files.read("slot").unwrap().as_deref(), Some("(a)"));
            let why = if main.is_some() { "damaged" } else { "missing" };
            assert_eq!(fake.take_warnings(), [format!("slot: {why}")]);
        }
    }

    #[test]
    fn a_bad_backup_is_never_read() {
        let fake = Fake::default();
        fake.put("slot.ron", b"");
        fake.put("slot.ron.bak", b"\0");
        let files = storage(&fake, RenameFallback::Never);
        assert_eq!(files.read("slot").unwrap().as_deref(), Some(""));
        fake.put("slot.ron", b"\xff");
        assert_eq!(
            files.read("slot"),
            Err(StorageError::Backend(
                "slot.ron: invalid utf-8 sequence of 1 bytes from index 0".to_owned()
            ))
        );
        assert_eq!(fake.take_warnings(), Vec::<String>::new());
    }

    #[test]
    fn an_empty_value_keeps_no_backup() {
        let fake = Fake::default();
        let mut files = storage(&fake, RenameFallback::Never);
        files.write("slot", "(a)").unwrap();
        files.write("slot", "(b)").unwrap();
        files.write("slot", "").unwrap();
        assert_eq!(fake.names(), ["slot.ron"]);
        assert_eq!(files.read("slot").unwrap().as_deref(), Some(""));
    }

    #[test]
    fn the_first_write_sweeps_the_tmp_files_and_no_later_one_does() {
        let fake = Fake::default();
        fake.put("left.ron.tmp", b"(half");
        let mut files = storage(&fake, RenameFallback::Never);
        assert_eq!(files.read("left").unwrap(), None);
        files.write("slot", "(a)").unwrap();
        assert_eq!(fake.names(), ["slot.ron"]);
        fake.put("late.ron.tmp", b"(half");
        files.write("slot", "(b)").unwrap();
        assert_eq!(fake.names(), ["late.ron.tmp", "slot.ron", "slot.ron.bak"]);
    }

    #[test]
    fn list_names_keys_and_good_lone_backups_the_files_list() {
        let fake = Fake::default();
        for (name, bytes) in [
            ("main.ron", &b"1"[..]),
            ("main.ron.bak", b"0"),
            ("lone-backup.ron.bak", b"1"),
            ("empty-backup.ron.bak", b""),
            ("left.ron.tmp", b"1"),
            ("hidden.ron", b"1"),
            ("notes.txt", b"1"),
        ] {
            fake.put(name, bytes);
        }
        let files = storage(&fake, RenameFallback::Never);
        assert_eq!(files.list().unwrap(), ["lone-backup", "main"]);
    }

    /// The fake with [`FileOps`]' own `warn` and `lists`.
    #[derive(Debug)]
    struct Plain(Fake);

    impl FileOps for Plain {
        fn read(&self, name: &str) -> Result<Option<Vec<u8>>, StorageError> {
            self.0.read(name)
        }
        fn write_synced(&mut self, name: &str, bytes: &[u8]) -> Result<(), StorageError> {
            self.0.write_synced(name, bytes)
        }
        fn rename(&mut self, from: &str, to: &str) -> Result<(), StorageError> {
            self.0.rename(from, to)
        }
        fn remove(&mut self, name: &str) -> Result<(), StorageError> {
            self.0.remove(name)
        }
        fn names(&self) -> Result<Vec<String>, StorageError> {
            FileOps::names(&self.0)
        }
        fn make_folder(&mut self, unswept: bool) -> Result<(), StorageError> {
            self.0.make_folder(unswept)
        }
        fn error(&self, name: &str, message: &str) -> StorageError {
            self.0.error(name, message)
        }
    }

    #[test]
    fn by_default_every_key_is_listed_and_a_backup_read_warns_nothing() {
        let fake = Fake::default();
        fake.put("hidden.ron", b"1");
        fake.put("lone.ron.bak", b"1");
        let files = KeyFiles::new(Plain(fake.clone()), RenameFallback::Never);
        assert_eq!(files.list().unwrap(), ["hidden", "lone"]);
        assert_eq!(files.read("lone").unwrap().as_deref(), Some("1"));
        assert_eq!(fake.take_warnings(), Vec::<String>::new());
    }

    #[test]
    fn delete_removes_the_backup_then_the_value() {
        let fake = Fake::default();
        let mut files = storage(&fake, RenameFallback::Never);
        files.write("slot", "(a)").unwrap();
        files.write("slot", "(b)").unwrap();
        fake.take_calls();
        files.delete("slot").unwrap();
        assert_eq!(
            fake.take_calls(),
            ["remove slot.ron.bak", "remove slot.ron", "sync"]
        );
        assert_eq!(fake.names(), Vec::<String>::new());
        files.delete("slot").unwrap();
        assert_eq!(fake.take_calls(), ["sync"]);
        for name in ["only.ron", "only.ron.bak"] {
            fake.put(name, b"(a)");
            files.delete("only").unwrap();
            assert_eq!(
                fake.take_calls(),
                [format!("remove {name}"), "sync".to_owned()]
            );
        }
    }

    /// A delete whose sync failed syncs again when it is tried again, by
    /// a storage opened again, though its files are gone.
    #[test]
    fn a_delete_tried_again_after_a_failed_sync_syncs() {
        let fake = Fake::default();
        let mut files = storage(&fake, RenameFallback::Never);
        files.write("slot", "(a)").unwrap();
        fake.take_calls();
        fake.0.borrow_mut().sync_fails = true;
        assert!(files.delete("slot").is_err());
        fake.0.borrow_mut().sync_fails = false;
        storage(&fake, RenameFallback::Never)
            .delete("slot")
            .unwrap();
        assert_eq!(fake.take_calls(), ["remove slot.ron", "sync", "sync"]);
    }

    /// A sweep that can't list the folder fails the write, and the next
    /// write sweeps.
    #[test]
    fn a_sweep_that_fails_is_tried_again_at_the_next_write() {
        let fake = Fake::default();
        fake.put("left.ron.tmp", b"(half");
        let mut files = storage(&fake, RenameFallback::Never);
        fake.0.borrow_mut().ops_left = Some(0);
        assert!(files.write("slot", "(a)").is_err());
        fake.0.borrow_mut().ops_left = None;
        files.write("slot", "(a)").unwrap();
        assert_eq!(fake.names(), ["slot.ron"]);
        assert_eq!(
            fake.take_calls(),
            [
                "make folder",
                "make folder",
                "remove left.ron.tmp",
                "write slot.ron.tmp",
                "rename slot.ron.tmp slot.ron",
                "sync"
            ]
        );
    }

    #[test]
    fn a_folder_not_there_lists_nothing() {
        #[derive(Debug)]
        struct NoFolder;
        impl FileOps for NoFolder {
            fn read(&self, _: &str) -> Result<Option<Vec<u8>>, StorageError> {
                Ok(None)
            }
            fn write_synced(&mut self, _: &str, _: &[u8]) -> Result<(), StorageError> {
                Ok(())
            }
            fn rename(&mut self, _: &str, _: &str) -> Result<(), StorageError> {
                Ok(())
            }
            fn remove(&mut self, _: &str) -> Result<(), StorageError> {
                Ok(())
            }
            fn names(&self) -> Result<Vec<String>, StorageError> {
                Ok(Vec::new())
            }
            fn listed_names(&self) -> Result<Option<Vec<String>>, StorageError> {
                Ok(None)
            }
            fn sync_folder(&mut self, missing_ok: bool) -> Result<(), StorageError> {
                if missing_ok {
                    Ok(())
                } else {
                    Err(StorageError::Backend("no folder".to_owned()))
                }
            }
            fn make_folder(&mut self, _: bool) -> Result<(), StorageError> {
                Ok(())
            }
            fn error(&self, name: &str, message: &str) -> StorageError {
                StorageError::Backend(format!("{name}: {message}"))
            }
        }
        let mut files = KeyFiles::new(NoFolder, RenameFallback::Never);
        assert_eq!(files.list(), Ok(Vec::new()));
        assert_eq!(files.delete("slot"), Ok(()));
        assert!(files.write("slot", "(a)").is_err());
        assert!(matches!(
            files.read("a/b"),
            Err(StorageError::InvalidKey(_))
        ));
    }
}

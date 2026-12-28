//! The game's [`Storage`] on the Playdate's files: `<key>.ron` per key in the
//! game's data folder (`Disk/Data/<bundle id>/` in the Simulator), kept as
//! `shuyi-app`'s `FileStorage` keeps them.
//!
//! A write puts the new value in `<key>.ron.tmp` and flushes it, copies the
//! old `<key>.ron` (when it is a good copy: not empty, not all zero bytes,
//! UTF-8) to `<key>.ron.bak` and flushes that, then renames the `.tmp` onto the
//! `.ron`. A read of a `.ron` that is missing, empty, all zero bytes or not
//! UTF-8 beside a good `.bak` reads the `.bak`. Where the SDK won't move a file
//! onto another, the old `.ron` goes first: its `.bak` holds it meanwhile. The
//! rules are `shuyi_ui`'s [`KeyFiles`]; this module puts its calls on the SDK.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;

use shuyi_ui::storage::{
    FileOps, KeyFiles, RenameFallback, Storage, StorageError, conformance_suite, is_valid_key,
};

use crate::sdk::{Sdk, backend};

/// A [`Storage`] of one file per key in the game's data folder.
#[derive(Debug)]
pub struct SdkStorage<S>(KeyFiles<DataFolder<S>>);

impl<S: Sdk> SdkStorage<S> {
    /// The game's storage on `sdk`'s files.
    pub fn new(sdk: S) -> Self {
        Self::at(sdk, String::new())
    }

    /// The storage in `folder` (a name without `/`) of the game's data
    /// folder, which a write makes.
    pub fn in_folder(sdk: S, folder: &str) -> Self {
        Self::at(sdk, format!("{folder}/"))
    }

    /// The SDK won't always move a file onto another: a failed rename
    /// removes the old `.ron` and tries again.
    fn at(sdk: S, folder: String) -> Self {
        Self(KeyFiles::new(
            DataFolder { sdk, folder },
            RenameFallback::RemoveThenRename,
        ))
    }
}

/// [`SdkStorage`]'s [`FileOps`]: a folder of the game's data folder.
#[derive(Debug)]
struct DataFolder<S> {
    sdk: S,
    /// The folder of the data folder its files are in: `""` for the data
    /// folder itself, else ending in `/`.
    folder: String,
}

impl<S: Sdk> DataFolder<S> {
    fn path(&self, name: &str) -> String {
        format!("{}{name}", self.folder)
    }
}

impl<S: Sdk> FileOps for DataFolder<S> {
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>, StorageError> {
        let path = self.path(name);
        if !self.sdk.is_file(&path) {
            return Ok(None);
        }
        self.sdk
            .read_data(&path)
            .map(Some)
            .map_err(|e| backend(&path, &e))
    }

    fn write_synced(&mut self, name: &str, bytes: &[u8]) -> Result<(), StorageError> {
        let path = self.path(name);
        self.sdk
            .write_data(&path, bytes)
            .map_err(|e| backend(&path, &e))
    }

    fn rename(&mut self, from: &str, to: &str) -> Result<(), StorageError> {
        let to = self.path(to);
        self.sdk
            .rename_data(&self.path(from), &to)
            .map_err(|e| backend(&to, &e))
    }

    fn remove(&mut self, name: &str) -> Result<(), StorageError> {
        let path = self.path(name);
        if self.sdk.is_file(&path) {
            self.sdk
                .remove_data(&path)
                .map_err(|e| backend(&path, &e))?;
        }
        Ok(())
    }

    fn names(&self) -> Result<Vec<String>, StorageError> {
        let folder = self.folder.trim_end_matches('/');
        self.sdk.data_names(folder).map_err(|e| backend(folder, &e))
    }

    /// A folder not made yet holds no keys: in a folder, one the SDK won't
    /// list is `None`.
    fn listed_names(&self) -> Result<Option<Vec<String>>, StorageError> {
        if self.folder.is_empty() {
            return self.names().map(Some);
        }
        Ok(self.names().ok())
    }

    /// Until a write has swept it, as the sweep needs it.
    fn make_folder(&mut self, unswept: bool) -> Result<(), StorageError> {
        let folder = self.folder.trim_end_matches('/');
        if unswept && !folder.is_empty() && self.sdk.data_names(folder).is_err() {
            self.sdk
                .make_data_folder(folder)
                .map_err(|e| backend(folder, &e))?;
        }
        Ok(())
    }

    fn error(&self, name: &str, message: &str) -> StorageError {
        backend(&self.path(name), message)
    }

    /// A key, and no file the game keeps beside them.
    fn lists(&self, key: &str) -> bool {
        is_valid_key(key)
    }
}

// It wraps a storage: a method of the trait it doesn't forward would fall
// back to the trait's own and hide what the storage under it does.
#[warn(clippy::missing_trait_methods)]
impl<S: Sdk> Storage for SdkStorage<S> {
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

/// The folder of the data folder [`check`] runs in, away from the game's
/// own keys.
pub const CHECK_FOLDER: &str = "storage-check";

/// Runs the engine's storage conformance suite on `sdk`'s files, in
/// [`CHECK_FOLDER`], and leaves the folder empty; panics if it fails. A debug
/// build on the device runs it at start, on the real files.
pub fn check<S: Sdk>(sdk: S) {
    let mut storage = SdkStorage::in_folder(sdk, CHECK_FOLDER);
    let clear = |storage: &mut SdkStorage<S>| {
        let keys = storage.list().unwrap_or_else(|e| panic!("{e}"));
        for key in keys {
            storage.delete(&key).unwrap_or_else(|e| panic!("{e}"));
        }
    };
    clear(&mut storage);
    conformance_suite(&mut storage);
    clear(&mut storage);
}

#[cfg(test)]
mod tests {
    use alloc::string::ToString;

    use shuyi_ui::storage::{PowerCutRig, power_cut_suite};

    use super::*;
    use crate::fake::{FakeSdk, Rename};

    /// A storage over the fake SDK's files, which can lose the power.
    #[derive(Debug)]
    struct Rig {
        sdk: FakeSdk,
        storage: SdkStorage<FakeSdk>,
    }

    impl Rig {
        fn new(rename: Rename) -> Self {
            let sdk = FakeSdk::default();
            sdk.set_rename(rename);
            Self {
                storage: SdkStorage::new(sdk.clone()),
                sdk,
            }
        }
    }

    impl PowerCutRig for Rig {
        fn storage(&mut self) -> &mut dyn Storage {
            &mut self.storage
        }

        fn cut_after(&mut self, ops: u32) {
            self.sdk.cut_power_after(ops);
        }

        fn restart(&mut self) {
            self.sdk.restore_power();
            self.storage = SdkStorage::new(self.sdk.clone());
        }
    }

    #[test]
    fn it_passes_the_conformance_suite() {
        conformance_suite(&mut SdkStorage::new(FakeSdk::default()));
    }

    #[test]
    fn it_passes_where_a_file_cannot_be_moved_onto_another() {
        let sdk = FakeSdk::default();
        sdk.set_rename(Rename::Refuses);
        conformance_suite(&mut SdkStorage::new(sdk));
    }

    #[test]
    fn it_passes_in_a_folder_and_the_check_leaves_nothing() {
        conformance_suite(&mut SdkStorage::in_folder(FakeSdk::default(), "saves"));
        let sdk = FakeSdk::default();
        sdk.put_file("settings.ron", b"(a)");
        check(sdk.clone());
        check(sdk.clone());
        assert_eq!(
            sdk.data_names("").unwrap_or_default(),
            ["settings.ron".to_string(), "storage-check/".to_string()]
        );
        assert_eq!(
            sdk.data_names(CHECK_FOLDER).unwrap_or_default(),
            [] as [String; 0]
        );
    }

    #[test]
    fn it_passes_the_power_cut_suite() {
        power_cut_suite(&mut Rig::new(Rename::Replaces));
    }

    #[test]
    fn it_passes_the_power_cut_suite_where_a_file_cannot_be_moved_onto_another() {
        power_cut_suite(&mut Rig::new(Rename::Refuses));
    }

    #[test]
    fn a_write_goes_tmp_then_bak_then_rename_each_flushed() {
        let sdk = FakeSdk::default();
        let mut storage = SdkStorage::new(sdk.clone());
        storage
            .write("slot", "(a)")
            .unwrap_or_else(|e| panic!("{e}"));
        sdk.take_file_calls();
        storage
            .write("slot", "(b)")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(
            sdk.take_file_calls(),
            [
                "write slot.ron.tmp",
                "write slot.ron.bak",
                "rename slot.ron.tmp slot.ron",
            ]
        );
        assert_eq!(sdk.file("slot.ron.bak").as_deref(), Some(&b"(a)"[..]));
        assert_eq!(
            storage.read("slot").unwrap_or_default().as_deref(),
            Some("(b)")
        );
    }

    #[test]
    fn damage_reads_the_backup() {
        let sdk = FakeSdk::default();
        let mut storage = SdkStorage::new(sdk.clone());
        storage
            .write("slot", "(a)")
            .unwrap_or_else(|e| panic!("{e}"));
        storage
            .write("slot", "(b)")
            .unwrap_or_else(|e| panic!("{e}"));
        sdk.put_file("slot.ron", &[0, 0, 0]);
        assert_eq!(
            storage.read("slot").unwrap_or_default().as_deref(),
            Some("(a)")
        );
        sdk.put_file("slot.ron", &[0xff]);
        sdk.put_file("slot.ron.bak", &[0xff]);
        assert!(matches!(
            storage.read("slot"),
            Err(StorageError::Backend(_))
        ));
    }

    #[test]
    fn only_keys_are_listed() {
        let sdk = FakeSdk::default();
        let mut storage = SdkStorage::new(sdk.clone());
        storage
            .write("settings", "()")
            .unwrap_or_else(|e| panic!("{e}"));
        sdk.put_file("load-report.txt", b"");
        sdk.put_file("Bad Name.ron", b"");
        sdk.put_file("slot.ron.tmp", b"");
        let keys = storage.list().unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(keys, ["settings".to_string()]);
    }

    #[test]
    fn the_first_write_removes_what_a_crash_left() {
        let sdk = FakeSdk::default();
        sdk.put_file("slot.ron.tmp", b"half");
        let mut storage = SdkStorage::new(sdk.clone());
        storage
            .write("other", "(a)")
            .unwrap_or_else(|e| panic!("{e}"));
        assert_eq!(sdk.file("slot.ron.tmp"), None);
    }

    #[test]
    fn a_data_folder_that_cant_be_listed_is_an_error_and_a_folder_not_made_holds_nothing() {
        let sdk = FakeSdk::default();
        assert_eq!(
            SdkStorage::in_folder(sdk.clone(), "saves").list().ok(),
            Some(Vec::new())
        );
        sdk.cut_power_after(0);
        assert!(matches!(
            SdkStorage::new(sdk).list(),
            Err(StorageError::Backend(_))
        ));
    }

    #[test]
    fn a_damaged_file_goes_back_to_the_copy_before_it() {
        let ok = |e: StorageError| panic!("{e}");
        for rename in [Rename::Replaces, Rename::Refuses] {
            let sdk = FakeSdk::default();
            sdk.set_rename(rename);
            let mut storage = SdkStorage::new(sdk.clone());
            storage.write("slot", "(a)").unwrap_or_else(ok);
            storage.write("slot", "(b)").unwrap_or_else(ok);
            sdk.put_file("slot.ron", b"(half");
            let copy = Ok(Some("(a)".to_string()));
            assert_eq!(storage.read_previous("slot"), copy);
            storage.restore_previous("slot").unwrap_or_else(ok);
            assert_eq!(storage.read("slot"), copy);
        }
    }

    #[test]
    fn a_bad_key_is_an_error() {
        let mut storage = SdkStorage::new(FakeSdk::default());
        assert!(matches!(
            storage.read("a/b"),
            Err(StorageError::InvalidKey(_))
        ));
        assert!(matches!(
            storage.write("a/b", "x"),
            Err(StorageError::InvalidKey(_))
        ));
        assert!(matches!(
            storage.delete("a/b"),
            Err(StorageError::InvalidKey(_))
        ));
    }
}

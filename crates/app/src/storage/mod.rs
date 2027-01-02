//! Platform [`Storage`] backends: files in the OS
//! data directory on native, `localStorage` or `IndexedDB` on web. Which folder a desktop
//! keeps them in is the game's [`DesktopFolder`] (ADR-0109).

#[cfg(not(target_arch = "wasm32"))]
mod desktop;
#[cfg(any(target_arch = "wasm32", test))]
mod local_storage;
#[cfg(not(target_arch = "wasm32"))]
mod native;
#[cfg(target_arch = "wasm32")]
mod web;

#[cfg(not(target_arch = "wasm32"))]
pub use native::FileStorage;
#[cfg(target_arch = "wasm32")]
pub use web::WebStorage;

#[cfg(not(target_arch = "wasm32"))]
pub use desktop::desktop_dir;
#[cfg(not(target_arch = "wasm32"))]
pub(crate) use desktop::take_move_lines;
#[cfg(not(target_arch = "wasm32"))]
pub use native::data_dir;

use std::path::PathBuf;

use shuyi_ui::StoragePlace;
use shuyi_ui::storage::Storage;

/// Which folder a desktop build keeps the storage in
/// ([`AppConfig::desktop_folder`](crate::AppConfig)). The web keeps it in the
/// browser whatever this says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum DesktopFolder {
    /// The storage's name in the OS's data folder ([`data_dir`]):
    /// `%APPDATA%` on Windows, `~/Library/Application Support` on macOS,
    /// `$XDG_DATA_HOME` (or `~/.local/share`) elsewhere.
    #[default]
    Data,
    /// On Windows, `<Documents>\My Games\<folder>`, where the player finds
    /// PC games' saves: Documents is the system's known folder, wherever it
    /// was moved (to `OneDrive`). Elsewhere, [`Data`](Self::Data): macOS and
    /// Linux have no such place. On the first launch whose folder holds no
    /// key yet, everything in the [`Data`](Self::Data) folder moves there;
    /// if the move fails, that launch keeps the old folder and logs why, and
    /// one cut off part way is finished by the next launch. Meanwhile the
    /// folder holds a `storage-move.txt`, which the move removes.
    MyGames(&'static str),
}

/// Where a game's storage is, found once as it starts
/// ([`find`](Self::find)): its name, and its folder on a desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct StorageAt {
    /// The storage's name: the `localStorage` prefix on the web.
    name: &'static str,
    /// The folder on a desktop; `None` on the web, or where the system has
    /// no data folder.
    dir: Option<PathBuf>,
}

impl StorageAt {
    /// The storage of the game whose storage is called `name`, in the
    /// folder `desktop` says, its old storage moved there first on a
    /// desktop ([`DesktopFolder::MyGames`]).
    pub(crate) fn find(name: &'static str, desktop: DesktopFolder) -> Self {
        #[cfg(not(target_arch = "wasm32"))]
        let dir = desktop::find(name, desktop);
        #[cfg(target_arch = "wasm32")]
        let dir = {
            let _ = desktop;
            None
        };
        Self { name, dir }
    }

    /// The folder on a desktop, if there is one.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn dir(&self) -> Option<&std::path::Path> {
        self.dir.as_deref()
    }

    /// The folder of the log's files, `logs` in the storage's
    /// ([`log_dir`]), if there is one.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn log_dir(&self) -> Option<PathBuf> {
        self.dir.as_ref().map(|dir| dir.join(LOGS))
    }

    /// The storage backend there ([`platform`]).
    pub(crate) fn open(&self) -> Box<dyn Storage> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            if let Some(dir) = &self.dir {
                Box::new(FileStorage::in_folder(dir.clone()))
            } else {
                log::error!(target: "storage", "could not determine an OS data directory; saves and settings will not persist"
                );
                Box::new(shuyi_ui::storage::MemoryStorage::new())
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            Box::new(WebStorage::new(self.name))
        }
    }

    /// The window's record (the `window` module's key, beside the
    /// computer's `profiles`): its text, none where there is none or no
    /// folder (the web has none), or why it can't be read.
    pub(crate) fn read_window(&self) -> Result<Option<String>, String> {
        let Some(dir) = &self.dir else {
            return Ok(None);
        };
        folder_storage(dir)
            .read(crate::window::WINDOW_KEY)
            // check-text: not player text (a warning for the log)
            .map_err(|e| format!("the window's record can't be read: {e}"))
    }

    /// Writes the window's record `text`, or says why it can't. Nothing
    /// where there is no folder (the web has none).
    pub(crate) fn write_window(&self, text: &str) -> Result<(), String> {
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        folder_storage(dir)
            .write(crate::window::WINDOW_KEY, text)
            // check-text: not player text (a warning for the log)
            .map_err(|e| format!("the window's record can't be written: {e}"))
    }

    /// Where it is, to tell the player ([`place`]).
    pub(crate) fn place(&self) -> StoragePlace {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = self.name;
            folder_place(self.dir.as_deref())
        }
        #[cfg(target_arch = "wasm32")]
        {
            browser_place(self.name)
        }
    }
}

/// The storage in the folder `dir` on a desktop. The web has no folders
/// (a [`StorageAt`] there holds none), so there it is never reached.
fn folder_storage(dir: &std::path::Path) -> Box<dyn Storage> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        Box::new(FileStorage::in_folder(dir.to_owned()))
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = dir;
        Box::new(shuyi_ui::storage::MemoryStorage::new())
    }
}

/// The storage backend for this platform, for the game whose storage is
/// called `name` ([`AppConfig::storage_name`](crate::AppConfig)), in its
/// [`DesktopFolder::Data`] folder on a desktop. Native falls back to an
/// in-memory store (nothing persists) if the OS has no usable data
/// directory (the relevant environment variable is unset, which only
/// happens on unsupported or misconfigured systems); it logs an error when
/// that happens.
pub fn platform(name: &str) -> Box<dyn Storage> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        match FileStorage::new(name) {
            Ok(storage) => Box::new(storage),
            Err(e) => {
                log::error!(target: "storage", "{e}; saves and settings will not persist");
                Box::new(shuyi_ui::storage::MemoryStorage::new())
            }
        }
    }
    #[cfg(target_arch = "wasm32")]
    {
        Box::new(WebStorage::new(name))
    }
}

/// The folder of the log's files ([`log_sink`](crate::log_sink)) of the game
/// whose storage is called `name`, kept in the folder `desktop` says on a
/// desktop: `logs` in it ([`desktop_dir`]), beside the saves and the crash
/// reports. `None` where the system has no such folder.
#[cfg(not(target_arch = "wasm32"))]
pub fn log_dir(name: &str, desktop: DesktopFolder) -> Option<PathBuf> {
    desktop_dir(name, desktop).map(|dir| dir.join(LOGS))
}

/// The name of the logs' folder in the storage's.
#[cfg(not(target_arch = "wasm32"))]
const LOGS: &str = "logs";

/// The prefix of every key the web build keeps in the browser for the
/// game whose storage is called `name`: `name/`.
pub fn web_prefix(name: &str) -> String {
    format!("{name}/")
}

/// Where the game whose storage is called `name` keeps it, to tell the
/// player (`shuyi_ui::PlatformFacts::storage_place`): its
/// [`DesktopFolder::Data`] folder on native ([`data_dir`]), unknown where
/// the system has none; the browser's
/// site storage under [`web_prefix`] on the web.
pub fn place(name: &str) -> StoragePlace {
    #[cfg(not(target_arch = "wasm32"))]
    {
        folder_place(data_dir(name).as_deref())
    }
    #[cfg(target_arch = "wasm32")]
    {
        browser_place(name)
    }
}

/// The place of storage in the folder `dir`, if there is one.
#[cfg(any(not(target_arch = "wasm32"), test))]
fn folder_place(dir: Option<&std::path::Path>) -> StoragePlace {
    dir.map_or(StoragePlace::Unknown, |dir| {
        StoragePlace::Folder(dir.display().to_string())
    })
}

/// The place of storage in the browser for the game whose storage is
/// called `name`.
#[cfg(any(target_arch = "wasm32", test))]
fn browser_place(name: &str) -> StoragePlace {
    StoragePlace::Browser {
        prefix: web_prefix(name),
    }
}

/// Has the browser asked to keep the game's storage, if the game wants it
/// (`shuyi_ui::GameData::PERSIST_STORAGE`). Nothing off the web, where no
/// system clears it.
pub(crate) fn ask_to_keep(wanted: bool) {
    #[cfg(target_arch = "wasm32")]
    if wanted {
        web::ask_to_keep();
    } else {
        log::info!(target: "storage", "the browser isn't asked to keep the saves: the game turned it off");
    }
    #[cfg(not(target_arch = "wasm32"))]
    let _ = wanted;
}

/// The bytes the storage held at the start and the most it may hold, where
/// the platform says (the web): for the game's facts, and logged.
pub(crate) fn usage() -> (Option<u64>, Option<u64>) {
    #[cfg(target_arch = "wasm32")]
    {
        let (used, quota) = web::usage();
        if let (Some(used), Some(quota)) = (used, quota) {
            log::info!(target: "storage", "the site's storage holds {used} of {quota} bytes");
        }
        (used, quota)
    }
    #[cfg(not(target_arch = "wasm32"))]
    (None, None)
}

/// A count of bytes as the browser gives it, a float: `None` below 0 (it
/// doesn't say) or past what a float counts exactly.
#[cfg(any(target_arch = "wasm32", test))]
fn whole_bytes(count: f64) -> Option<u64> {
    /// 2 to the 53rd: every whole number to it is a float.
    const EXACT: f64 = 9_007_199_254_740_992.0;
    if !(0.0..=EXACT).contains(&count) {
        return None;
    }
    format!("{:.0}", count.trunc()).parse().ok()
}

/// The key [`smoke_check`] writes and removes.
const SMOKE_TEST_KEY: &str = "smoke_test";

/// A startup check, which the backend runs in debug builds as it hands the
/// game its storage: writes and reads back a throwaway key and logs the
/// result, then removes it.
pub fn smoke_check(storage: &mut dyn Storage) {
    match run_smoke_check(storage) {
        Ok(()) => {
            log::info!(target: "storage", "smoke check passed");
        }
        Err(e) => {
            log::error!(target: "storage", "smoke check failed: {e}");
        }
    }
}

fn run_smoke_check(storage: &mut dyn Storage) -> Result<(), shuyi_ui::storage::StorageError> {
    storage.write(SMOKE_TEST_KEY, "ok")?;
    let read_back = storage.read(SMOKE_TEST_KEY)?;
    storage.delete(SMOKE_TEST_KEY)?;
    if read_back.as_deref() == Some("ok") {
        Ok(())
    } else {
        Err(shuyi_ui::storage::StorageError::Backend(format!(
            "wrote \"ok\", read back {read_back:?}"
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_web_prefix_is_the_storage_name_and_a_slash() {
        assert_eq!(web_prefix("some-game"), "some-game/");
    }

    #[test]
    fn the_place_is_the_data_folder_on_a_desktop_and_the_prefix_on_the_web() {
        let dir = std::path::Path::new("saves").join("some-game");
        assert_eq!(
            folder_place(Some(&dir)),
            StoragePlace::Folder(dir.display().to_string())
        );
        assert_eq!(folder_place(None), StoragePlace::Unknown);
        assert_eq!(
            browser_place("some-game"),
            StoragePlace::Browser {
                prefix: "some-game/".to_owned()
            }
        );
        #[cfg(not(target_arch = "wasm32"))]
        assert_eq!(
            place("some-game"),
            folder_place(data_dir("some-game").as_deref())
        );
    }

    #[test]
    fn the_browsers_count_is_whole_bytes_or_unknown() {
        assert_eq!(whole_bytes(0.0), Some(0));
        assert_eq!(whole_bytes(10_737_418_240.7), Some(10_737_418_240));
        assert_eq!(
            whole_bytes(9_007_199_254_740_992.0),
            Some(9_007_199_254_740_992)
        );
        for unknown in [-1.0, f64::NAN, f64::INFINITY, 1e300] {
            assert_eq!(whole_bytes(unknown), None, "{unknown}");
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_logs_are_a_folder_in_the_storages() {
        assert_eq!(
            log_dir("some-game", DesktopFolder::Data),
            data_dir("some-game").map(|dir| dir.join("logs"))
        );
        let dir = std::path::Path::new("saves").join("some-game");
        let at = StorageAt {
            name: "some-game",
            dir: Some(dir.clone()),
        };
        assert_eq!(at.log_dir(), Some(dir.join("logs")));
        let nowhere = StorageAt {
            name: "some-game",
            dir: None,
        };
        assert_eq!(nowhere.log_dir(), None);
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    fn the_windows_record_is_a_key_beside_the_games_and_reads_back() {
        let dir = tempfile::tempdir().unwrap();
        let at = StorageAt {
            name: "some-game",
            dir: Some(dir.path().to_owned()),
        };
        assert_eq!(at.read_window(), Ok(None));
        let record = crate::window::Record::new((1000, 700), true);
        at.write_window(&record.to_text()).unwrap();
        let text = at.read_window().unwrap().unwrap();
        assert_eq!(crate::window::Record::read(&text), Ok(record));
        assert_eq!(at.open().list().unwrap(), ["window"]);
        let nowhere = StorageAt {
            name: "some-game",
            dir: None,
        };
        assert_eq!(nowhere.read_window(), Ok(None));
        assert_eq!(nowhere.write_window("text"), Ok(()));
    }
}

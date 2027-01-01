//! Persistence: a game's saves and the player's settings go through
//! [`Storage`], so the UI stays pure. The platform supplies the real
//! implementation (files, the browser's `localStorage`, a console's own
//! files); [`MemoryStorage`] is for tests and the test harness. Some of a
//! storage's entries go to a file the player keeps, and come back from
//! one, as a save bundle ([`bundle`]). [`KeptSave`] keeps one save of a
//! game's own type there, and never writes over one it couldn't read.

use crate::prelude::*;
use alloc::collections::BTreeMap;
use core::fmt;

pub mod bundle;
pub mod export;
mod kept;
mod key_files;
pub use kept::{KeepError, Kept, KeptSave};
pub use key_files::{FileOps, KeyFiles, RenameFallback};
#[cfg(any(test, feature = "toy"))]
mod faulty;
#[cfg(any(test, feature = "toy"))]
pub use faulty::FaultyStorage;
#[cfg(any(test, feature = "storage-conformance"))]
mod power_cut;
#[cfg(any(test, feature = "storage-conformance"))]
pub use power_cut::{PowerCutRig, power_cut_suite};

/// Longest key [`Storage`] accepts, in bytes.
pub const MAX_KEY_LEN: usize = 64;

/// Saved data, like player prefs: a place to persist small named blobs of
/// text (RON documents, typically), files on native, `localStorage` on web.
///
/// Keys must match `^[a-z0-9_-]{1,64}$` ([`is_valid_key`]); implementations
/// turn a key straight into a file name, so anything else is rejected rather
/// than sanitised.
#[doc(alias = "PlayerPrefs")]
#[doc(alias = "ConfigFile")]
#[doc(alias = "cartdata")]
#[doc(alias = "SaveFile")]
pub trait Storage: fmt::Debug {
    /// The value stored at `key`, or `None` if nothing has been written
    /// there (or it was deleted).
    fn read(&self, key: &str) -> Result<Option<String>, StorageError>;
    /// Stores `value` at `key`, replacing whatever was there.
    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError>;
    /// Removes `key`. Not an error if it didn't exist.
    fn delete(&mut self, key: &str) -> Result<(), StorageError>;
    /// Every key currently stored, in no particular order.
    fn list(&self) -> Result<Vec<String>, StorageError>;
    /// The copy the storage keeps of the value at `key` before the last
    /// write, when it is a good one: what a game reads when the value
    /// itself is damaged. `None` if there is none, as in a storage that
    /// keeps no copies (the web's): what this does unless an
    /// implementation says otherwise. One that wraps another storage
    /// forwards this and [`restore_previous`](Self::restore_previous).
    fn read_previous(&self, _key: &str) -> Result<Option<String>, StorageError> {
        Ok(None)
    }
    /// Puts the copy [`read_previous`](Self::read_previous) gives back as
    /// the value at `key`, and keeps the copy, so the next
    /// [`write`](Self::write) doesn't put the damaged value over it.
    /// Nothing if there is no copy, which is what this does unless an
    /// implementation says otherwise.
    fn restore_previous(&mut self, _key: &str) -> Result<(), StorageError> {
        Ok(())
    }
}

/// Why a [`Storage`] operation failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum StorageError {
    /// The key doesn't match `^[a-z0-9_-]{1,64}$`.
    InvalidKey(String),
    /// The backend (filesystem, `localStorage`, …) reported a problem.
    Backend(String),
}

// check-text: not player text (for the log)
impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidKey(key) => write!(f, "invalid storage key {key:?}"),
            Self::Backend(message) => write!(f, "storage error: {message}"),
        }
    }
}

/// Whether `key` matches `^[a-z0-9_-]{1,64}$`: lowercase ASCII letters,
/// digits, `_` and `-`, 1 to [`MAX_KEY_LEN`] bytes.
#[must_use]
pub fn is_valid_key(key: &str) -> bool {
    !key.is_empty()
        && key.len() <= MAX_KEY_LEN
        && key
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// Returns [`StorageError::InvalidKey`] unless `key` is valid.
fn check_key(key: &str) -> Result<(), StorageError> {
    if is_valid_key(key) {
        Ok(())
    } else {
        Err(StorageError::InvalidKey(key.to_owned()))
    }
}

/// An in-memory [`Storage`], for tests and the harness. Nothing persists
/// past the process. It keeps the value before the last write as files do
/// ([`KeyFiles`]), so a test can damage a save and see it recovered.
#[derive(Debug, Clone, Default)]
pub struct MemoryStorage {
    values: BTreeMap<String, String>,
    /// The value before the last write, by key.
    previous: BTreeMap<String, String>,
}

impl MemoryStorage {
    /// An empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

impl Storage for MemoryStorage {
    fn read(&self, key: &str) -> Result<Option<String>, StorageError> {
        check_key(key)?;
        Ok(self.values.get(key).cloned())
    }

    fn write(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        check_key(key)?;
        let old = self.values.insert(key.to_owned(), value.to_owned());
        if !key_files::is_good(value.as_bytes()) {
            self.previous.remove(key);
        } else if let Some(old) = old.filter(|old| key_files::is_good(old.as_bytes())) {
            self.previous.insert(key.to_owned(), old);
        }
        Ok(())
    }

    fn delete(&mut self, key: &str) -> Result<(), StorageError> {
        check_key(key)?;
        self.values.remove(key);
        self.previous.remove(key);
        Ok(())
    }

    fn list(&self) -> Result<Vec<String>, StorageError> {
        Ok(self.values.keys().cloned().collect())
    }

    fn read_previous(&self, key: &str) -> Result<Option<String>, StorageError> {
        check_key(key)?;
        Ok(self.previous.get(key).cloned())
    }

    fn restore_previous(&mut self, key: &str) -> Result<(), StorageError> {
        check_key(key)?;
        if let Some(previous) = self.previous.get(key) {
            self.values.insert(key.to_owned(), previous.clone());
        }
        Ok(())
    }
}

/// Unwraps a storage result, panicking with the error on failure. Named
/// `expect_ok` rather than `.unwrap()`/`.expect()` so it isn't flagged by
/// `clippy::unwrap_used`/`expect_used` outside `#[cfg(test)]` (this helper
/// backs [`conformance_suite`], which the platforms' tests and debug builds
/// call through the `storage-conformance` feature, not just `cfg(test)`).
#[cfg(any(test, feature = "storage-conformance"))]
fn expect_ok<T>(result: Result<T, StorageError>) -> T {
    result.unwrap_or_else(|e| panic!("storage error: {e}"))
}

/// A conformance suite every [`Storage`] implementation must pass, shared by
/// this crate's own tests and the platforms' implementations.
#[cfg(any(test, feature = "storage-conformance"))]
pub fn conformance_suite(storage: &mut dyn Storage) {
    assert_eq!(
        expect_ok(storage.read("missing")),
        None,
        "reading an absent key returns None"
    );
    assert_eq!(expect_ok(storage.list()), Vec::<String>::new());

    expect_ok(storage.write("save-slot-1", "hello"));
    assert_eq!(
        expect_ok(storage.read("save-slot-1")),
        Some("hello".to_owned())
    );
    assert_eq!(expect_ok(storage.list()), ["save-slot-1"]);

    expect_ok(storage.write("save-slot-1", "overwritten"));
    assert_eq!(
        expect_ok(storage.read("save-slot-1")),
        Some("overwritten".to_owned())
    );

    expect_ok(storage.write("settings", "{}"));
    let mut keys = expect_ok(storage.list());
    keys.sort();
    assert_eq!(keys, ["save-slot-1", "settings"]);

    expect_ok(storage.delete("save-slot-1"));
    assert_eq!(expect_ok(storage.read("save-slot-1")), None);
    assert_eq!(expect_ok(storage.list()), ["settings"]);

    // Deleting an absent key is not an error.
    expect_ok(storage.delete("save-slot-1"));

    // check-text: not player text (storage keys)
    for bad in ["", "UPPER", "has space", "has/slash", &"x".repeat(65)] {
        assert!(
            matches!(storage.read(bad), Err(StorageError::InvalidKey(_))),
            "{bad:?} should be rejected"
        );
        assert!(matches!(
            storage.write(bad, "x"),
            Err(StorageError::InvalidKey(_))
        ));
        assert!(matches!(
            storage.delete(bad),
            Err(StorageError::InvalidKey(_))
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    #[test]
    fn memory_storage_passes_the_conformance_suite() {
        conformance_suite(&mut MemoryStorage::new());
    }

    /// The value before the last write, kept as files keep it: put back, it
    /// is the value and the copy both; an empty value and a delete drop it.
    #[test]
    fn memory_storage_keeps_the_value_before_the_last_write() {
        let mut s = MemoryStorage::new();
        s.write("slot", "(a)").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(None));
        s.restore_previous("slot").unwrap();
        assert_eq!(s.read("slot"), Ok(Some("(a)".to_owned())));
        s.write("slot", "(b)").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(Some("(a)".to_owned())));
        s.restore_previous("slot").unwrap();
        assert_eq!(s.read("slot"), Ok(Some("(a)".to_owned())));
        assert_eq!(s.read_previous("slot"), Ok(Some("(a)".to_owned())));
        s.write("slot", "").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(None));
        s.write("slot", "(c)").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(None));
        s.write("slot", "(d)").unwrap();
        s.delete("slot").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(None));
        assert!(s.read_previous("BAD").is_err());
        assert!(s.restore_previous("BAD").is_err());
    }

    /// A storage that keeps no copies answers none and restores nothing.
    #[test]
    fn a_storage_without_copies_has_none_to_give_or_put_back() {
        #[derive(Debug)]
        struct Plain(MemoryStorage);
        impl Storage for Plain {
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
        }
        let mut s = Plain(MemoryStorage::new());
        s.write("slot", "(a)").unwrap();
        s.write("slot", "(b)").unwrap();
        assert_eq!(s.read_previous("slot"), Ok(None));
        s.restore_previous("slot").unwrap();
        assert_eq!(s.read("slot"), Ok(Some("(b)".to_owned())));
    }

    /// A storage that loses its writes must fail the suite: it checks
    /// something, rather than being vacuously satisfied.
    #[test]
    #[should_panic(expected = "assertion `left == right` failed")]
    fn conformance_suite_rejects_a_broken_storage() {
        conformance_suite(&mut FaultyStorage::new().dropping_writes());
    }

    #[test]
    fn error_display() {
        assert_eq!(
            StorageError::InvalidKey("BAD".to_owned()).to_string(),
            "invalid storage key \"BAD\""
        );
        assert_eq!(
            StorageError::Backend("disk full".to_owned()).to_string(),
            "storage error: disk full"
        );
    }

    /// A definition of `^[a-z0-9_-]{1,64}$` independent of [`is_valid_key`],
    /// so the property test below checks the real implementation against a
    /// second one rather than against itself.
    fn matches_pattern(key: &str) -> bool {
        let chars: Vec<char> = key.chars().collect();
        (1..=MAX_KEY_LEN).contains(&chars.len())
            && chars
                .iter()
                .all(|c| matches!(c, 'a'..='z' | '0'..='9' | '_' | '-'))
    }

    proptest! {
        #[test]
        fn accepted_iff_pattern_matches(key in ".{0,80}") {
            prop_assert_eq!(is_valid_key(&key), matches_pattern(&key));
        }

        #[test]
        fn generated_valid_keys_are_accepted(
            key in "[a-z0-9_-]{1,64}"
        ) {
            prop_assert!(is_valid_key(&key));
        }
    }
}

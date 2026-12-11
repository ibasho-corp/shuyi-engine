//! The repository's kept `Cargo.lock` files and what they hold (ticket
//! 3921).
//!
//! A kept lock is a tracked `Cargo.lock` with a `Cargo.toml` beside it:
//! the root's, `fuzz/`'s, each tutorial step's, and the other projects'
//! that cargo resolves on their own. The locks under
//! `site/tutorial-steps/locks/` are tracked but have no manifest: they
//! are made from the steps' (`cargo xtask tutorial-steps --locks`).

use std::collections::BTreeSet;
use std::path::Path;

use serde::Deserialize;

/// A lock's file name.
pub const LOCK: &str = "Cargo.lock";
/// The manifest that makes a lock kept.
const MANIFEST: &str = "Cargo.toml";

/// One package a lock holds: its name and its version.
pub type Package = (String, String);

/// Every tracked `Cargo.lock`, `/`-separated from the root, sorted.
pub fn tracked_locks(root: &Path) -> Result<Vec<String>, String> {
    Ok(locks_among(&crate::adrs::tracked(root)?))
}

/// The `Cargo.lock` files among `tracked`, sorted.
pub fn locks_among(tracked: &[String]) -> Vec<String> {
    let mut locks: Vec<String> = tracked
        .iter()
        .filter(|path| *path == LOCK || path.ends_with(&format!("/{LOCK}")))
        .cloned()
        .collect();
    locks.sort();
    locks
}

/// The kept locks: each tracked `Cargo.lock` with a `Cargo.toml` beside
/// it, `/`-separated from the root, sorted.
pub fn kept_locks(root: &Path) -> Result<Vec<String>, String> {
    Ok(tracked_locks(root)?
        .into_iter()
        .filter(|lock| root.join(folder(lock)).join(MANIFEST).is_file())
        .collect())
}

/// The folder of `lock`, from the root: `""` for the root's.
pub fn folder(lock: &str) -> &str {
    lock.strip_suffix(LOCK)
        .map_or("", |dir| dir.trim_end_matches('/'))
}

/// A lock's text, as far as [`packages`] reads it.
#[derive(Deserialize)]
struct Lock {
    #[serde(default)]
    package: Vec<Entry>,
}

/// One `[[package]]` of a lock.
#[derive(Deserialize)]
struct Entry {
    name: String,
    version: String,
}

/// The packages the lock `text` holds, each by name and version. `path`
/// names it in an error.
pub fn packages(path: &str, text: &str) -> Result<BTreeSet<Package>, String> {
    let lock: Lock = toml::from_str(text).map_err(|e| format!("{path}: {e}"))?;
    Ok(lock
        .package
        .into_iter()
        .map(|entry| (entry.name, entry.version))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SMALL: &str = r#"
version = 4

[[package]]
name = "a"
version = "1.0.0"

[[package]]
name = "serde_json"
version = "1.0.154"
source = "registry+https://github.com/rust-lang/crates.io-index"
dependencies = ["a"]

[[package]]
name = "serde_json"
version = "0.9.0"
"#;

    fn package(name: &str, version: &str) -> Package {
        (name.to_owned(), version.to_owned())
    }

    #[test]
    fn packages_reads_each_name_and_version() {
        let read = packages("Cargo.lock", SMALL).unwrap();
        let expected: BTreeSet<Package> = [
            package("a", "1.0.0"),
            package("serde_json", "0.9.0"),
            package("serde_json", "1.0.154"),
        ]
        .into();
        assert_eq!(read, expected);
    }

    #[test]
    fn packages_of_a_lock_with_none_is_empty() {
        assert!(packages("Cargo.lock", "version = 4\n").unwrap().is_empty());
    }

    #[test]
    fn a_broken_lock_is_named() {
        let error = packages("fuzz/Cargo.lock", "[[package]\n").unwrap_err();
        assert!(error.starts_with("fuzz/Cargo.lock: "), "{error}");
    }

    #[test]
    fn locks_among_takes_only_cargo_locks() {
        let tracked = [
            "Cargo.toml",
            "Cargo.lock",
            "fuzz/Cargo.lock",
            "docs/NotCargo.lock",
            "site/tutorial/01-new/Cargo.lock",
        ]
        .map(str::to_owned);
        assert_eq!(
            locks_among(&tracked),
            [
                "Cargo.lock",
                "fuzz/Cargo.lock",
                "site/tutorial/01-new/Cargo.lock"
            ]
        );
    }

    #[test]
    fn a_locks_folder_is_its_path_without_the_file() {
        assert_eq!(folder("Cargo.lock"), "");
        assert_eq!(folder("fuzz/Cargo.lock"), "fuzz");
        assert_eq!(
            folder("site/tutorial/01-new/Cargo.lock"),
            "site/tutorial/01-new"
        );
    }

    /// The checkout's own kept locks: the root's, `fuzz/`'s and every
    /// tutorial step's, and none of the steps' source locks, which have
    /// no manifest.
    #[test]
    fn kept_locks_lists_the_root_fuzz_and_every_tutorial_step() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let kept = kept_locks(&root).unwrap();
        assert!(kept.contains(&"Cargo.lock".to_owned()), "{kept:?}");
        assert!(kept.contains(&"fuzz/Cargo.lock".to_owned()), "{kept:?}");
        let steps = crate::tutorial_steps::steps(&root).unwrap();
        assert!(!steps.is_empty());
        for step in steps {
            let lock = format!("{}/{step}/{LOCK}", crate::tutorial_steps::STEPS);
            assert!(kept.contains(&lock), "{lock} missing from {kept:?}");
        }
        assert!(
            kept.iter()
                .all(|lock| !lock.starts_with("site/tutorial-steps/")),
            "{kept:?}"
        );
    }
}

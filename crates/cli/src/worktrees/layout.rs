//! The two layouts of a cargo profile folder (`target/debug/`), as
//! [`seed`](super::seed) and [`trim`](super::trim) read them.
//!
//! - **The old layout** (cargo before 1.100): each unit's compiled output
//!   in `deps/`, its fingerprint in `.fingerprint/<package>-<hash>/`, and a
//!   build script's in `build/<package>-<hash>/`.
//! - **The build-dir layout** (cargo 1.100 and later): one folder per
//!   unit, `build/<package>/<hash>/`, holding its `fingerprint/`, its
//!   compiled output in `out/` (the `.rlib`, `.rmeta` and `.d` files, or a
//!   build script's program) and, for a build script's run, `run/` (its
//!   `stdout` and `root-output`). No `deps/` nor `.fingerprint/`.
//!
//! In both, `incremental/` and the lock files stay in the profile folder.
//! A `target/` built by both cargos holds both: the old files stay beside
//! the new ones, and the pinned cargo reads only its own.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// How many hex digits cargo's hash in a name has: a unit's folder in the
/// build-dir layout, a file of `deps/`.
pub(super) const HASH_DIGITS: usize = 16;

/// A unit's fingerprint folder in the build-dir layout, in
/// `build/<package>/<hash>/`.
pub(super) const FINGERPRINT: &str = "fingerprint";

/// Whether `name` is one of cargo's hashes: [`HASH_DIGITS`] hex digits.
pub(super) fn is_hash(name: &str) -> bool {
    name.len() == HASH_DIGITS && name.bytes().all(|byte| byte.is_ascii_hexdigit())
}

/// Whether `meta` (read without following) is a symbolic link or, on
/// Windows, any reparse point: a junction too.
pub(super) fn is_link(meta: &fs::Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
        if meta.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT != 0 {
            return true;
        }
    }
    meta.file_type().is_symlink()
}

/// The folders under `dir` that are folders, not links, sorted.
pub(super) fn subdirs(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir() && !is_link(&meta))
        })
        .collect();
    dirs.sort();
    dirs
}

/// The units of `package`, a folder of `build/` in the build-dir layout:
/// its folders named by a hash ([`is_hash`]).
pub(super) fn units(package: &Path) -> Vec<PathBuf> {
    subdirs(package)
        .into_iter()
        .filter(|unit| {
            unit.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(is_hash)
        })
        .collect()
}

/// Whether `dir`, a folder of `build/`, is a package's folder of the
/// build-dir layout: it holds a unit ([`units`]). An old layout's build
/// script folder (`<package>-<hash>/`) holds `out/` and files instead.
pub(super) fn is_package(dir: &Path) -> bool {
    !units(dir).is_empty()
}

/// The packages' folders of `profile`'s `build/` in the build-dir layout.
pub(super) fn packages(profile: &Path) -> Vec<PathBuf> {
    subdirs(&profile.join("build"))
        .into_iter()
        .filter(|dir| is_package(dir))
        .collect()
}

/// The fingerprint folders of `profile` in the old layout:
/// `.fingerprint/<unit>/`.
pub(super) fn old_fingerprints(profile: &Path) -> Vec<PathBuf> {
    subdirs(&profile.join(".fingerprint"))
}

/// The fingerprint folders of `profile` in the build-dir layout:
/// `build/<package>/<hash>/fingerprint/`.
pub(super) fn new_fingerprints(profile: &Path) -> Vec<PathBuf> {
    packages(profile)
        .iter()
        .flat_map(|package| units(package))
        .map(|unit| unit.join(FINGERPRINT))
        .filter(|dir| fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir() && !is_link(&m)))
        .collect()
}

/// Whether `dir` is a cargo profile folder, of either layout: it holds a
/// `.fingerprint/`, or a unit's `fingerprint/` in `build/`.
pub(super) fn is_profile(dir: &Path) -> bool {
    dir.join(".fingerprint").is_dir()
        || subdirs(&dir.join("build")).iter().any(|package| {
            units(package)
                .iter()
                .any(|unit| unit.join(FINGERPRINT).is_dir())
        })
}

/// The newest modification of a file directly in one of `folders`: cargo
/// rewrites a unit's fingerprint each time it builds the unit. `None` when
/// they hold none.
pub(super) fn newest_file(folders: &[PathBuf]) -> Option<SystemTime> {
    let mut newest = None;
    for folder in folders {
        let Ok(entries) = fs::read_dir(folder) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = fs::symlink_metadata(entry.path()) else {
                continue;
            };
            if meta.is_file()
                && let Ok(modified) = meta.modified()
            {
                newest = newest.max(Some(modified));
            }
        }
    }
    newest
}

/// When cargo last built a unit in `profile`, in either layout.
pub(super) fn last_build(profile: &Path) -> Option<SystemTime> {
    newest_file(&old_fingerprints(profile)).max(newest_file(&new_fingerprints(profile)))
}

/// Whether the build-dir layout is the one `profile` was last built in: it
/// has a unit of that layout, and none of the old layout built after it.
pub(super) fn built_in_build_dir(profile: &Path) -> bool {
    let new = newest_file(&new_fingerprints(profile));
    new.is_some() && new >= newest_file(&old_fingerprints(profile))
}

#[cfg(test)]
mod tests;

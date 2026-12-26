//! `--stale-hashes`: the older hashes of a crate in a profile folder that
//! no build read in days (ADR-0121), in either layout
//! ([`layout`](super::layout)).
//!
//! In the old layout cargo names each unit's output in `deps/`
//! `<crate>-<16 hex digits><kind>`; in the build-dir layout each unit is a
//! folder `build/<package>/<16 hex digits>/`. One crate can be there under
//! several hashes: most live (features, triples, Clippy, a build script),
//! some left by a build that changed them. cargo never rewrites a Fresh
//! dependency's files, so only the last access tells the stale ones, and
//! only where the system updates it ([`last_access_updates`]).

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::SystemTime;

use crate::worktrees::layout::{self, HASH_DIGITS, is_link};

/// `name`'s crate and kind, the hash between them taken out:
/// `libfoo-0123456789abcdef.rlib` is (`libfoo`, `.rlib`). The hash is the
/// first `-` followed by exactly 16 hex digits and then a `.` or the end,
/// so `my-crate-…` keeps its dash. `None` when there is none.
pub(super) fn split_hash(name: &str) -> Option<(&str, &str)> {
    let bytes = name.as_bytes();
    bytes
        .iter()
        .enumerate()
        .filter(|&(_, &b)| b == b'-')
        .find_map(|(dash, _)| {
            let start = dash + 1;
            let end = start + HASH_DIGITS;
            let digits = bytes.get(start..end)?;
            let after = bytes.get(end).copied();
            (digits.iter().all(u8::is_ascii_hexdigit) && matches!(after, None | Some(b'.')))
                .then(|| (&name[..dash], &name[end..]))
        })
}

/// A file of `deps/` the trim would delete, with its length.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Stale {
    pub path: PathBuf,
    pub len: u64,
}

/// The stale files of `deps`: in each group of files of one crate and
/// kind under more than one hash, those last accessed before `cutoff`,
/// never the most recently accessed one. Only files directly in `deps`,
/// never a folder or a link; a file whose last access can't be read is
/// kept.
pub(super) fn stale_files(deps: &Path, cutoff: SystemTime) -> Vec<Stale> {
    let Ok(entries) = fs::read_dir(deps) else {
        return Vec::new();
    };
    let mut groups: BTreeMap<(String, String), Vec<(SystemTime, Stale)>> = BTreeMap::new();
    for entry in entries.flatten() {
        let path = entry.path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let Some((krate, kind)) = split_hash(name) else {
            continue;
        };
        let Ok(meta) = fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.is_file() || is_link(&meta) {
            continue;
        }
        let Ok(accessed) = meta.accessed() else {
            continue;
        };
        let key = (krate.to_owned(), kind.to_owned());
        groups.entry(key).or_default().push((
            accessed,
            Stale {
                len: meta.len(),
                path,
            },
        ));
    }
    let mut stale = Vec::new();
    for mut group in groups.into_values().filter(|group| group.len() > 1) {
        group.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.path.cmp(&b.1.path)));
        stale.extend(
            group
                .into_iter()
                .skip(1)
                .filter(|(accessed, _)| *accessed < cutoff)
                .map(|(_, file)| file),
        );
    }
    stale.sort_by(|a, b| a.path.cmp(&b.path));
    stale
}

/// A unit's folder of the build-dir layout the trim would delete, with its
/// files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct StaleUnit {
    /// `build/<package>/<hash>/`.
    pub dir: PathBuf,
    /// Its files, at any depth: a link is never one.
    pub files: Vec<Stale>,
}

/// The stale units of `profile`'s `build/` in the build-dir layout: in each
/// package with more than one unit, those whose files were all last
/// accessed before `cutoff`, never the most recently accessed one. A
/// unit's last access is its newest file's: cargo reads every
/// fingerprint of a build's units, Fresh or not. A unit with no file, or
/// one whose last access can't be read, is kept.
pub(super) fn stale_units(profile: &Path, cutoff: SystemTime) -> Vec<StaleUnit> {
    let mut stale = Vec::new();
    for package in layout::packages(profile) {
        let mut group: Vec<(SystemTime, StaleUnit)> = layout::units(&package)
            .into_iter()
            .filter_map(|dir| {
                let mut files = Vec::new();
                let accessed = files_of(&dir, &mut files)?;
                Some((accessed, StaleUnit { dir, files }))
            })
            .collect();
        if group.len() < 2 {
            continue;
        }
        group.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.dir.cmp(&b.1.dir)));
        stale.extend(
            group
                .into_iter()
                .skip(1)
                .filter(|(accessed, _)| *accessed < cutoff)
                .map(|(_, unit)| unit),
        );
    }
    stale.sort_by(|a, b| a.dir.cmp(&b.dir));
    stale
}

/// Adds the files under `dir` to `files`, links not followed, and answers
/// the newest last access among them: `None` when there is no file, or one
/// whose last access can't be read.
fn files_of(dir: &Path, files: &mut Vec<Stale>) -> Option<SystemTime> {
    let mut newest: Option<SystemTime> = None;
    let mut unreadable = false;
    let mut folders = vec![dir.to_path_buf()];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else {
            unreadable = true;
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                unreadable = true;
                continue;
            };
            if is_link(&meta) {
                continue;
            }
            if meta.is_dir() {
                folders.push(path);
            } else if let Ok(accessed) = meta.accessed() {
                newest = newest.max(Some(accessed));
                files.push(Stale {
                    len: meta.len(),
                    path,
                });
            } else {
                unreadable = true;
            }
        }
    }
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if unreadable { None } else { newest }
}

/// Whether the system updates files' last access, so that
/// [`stale_files`] can be trusted: `Ok(())`, or why not, for the run's
/// notes. On Windows, from `fsutil behavior query disablelastaccess`;
/// elsewhere assumed on (Linux's `relatime` updates it at least daily).
pub(super) fn last_access_updates() -> Result<(), String> {
    if !cfg!(windows) {
        return Ok(());
    }
    let output = Command::new("fsutil")
        .args(["behavior", "query", "disablelastaccess"])
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .map_err(|e| format!("fsutil did not start ({e})"))?;
    if !output.status.success() {
        return Err(format!("fsutil failed ({})", output.status));
    }
    fsutil_answer(&String::from_utf8_lossy(&output.stdout))
}

/// What `fsutil behavior query disablelastaccess` said: its line reads
/// `DisableLastAccess = 2  (System Managed, Last Access Time Updates
/// ENABLED)`. The words are trusted when there; otherwise the value's low
/// bit (0 and 2 on, 1 and 3 off).
pub(super) fn fsutil_answer(text: &str) -> Result<(), String> {
    const OFF: &str = "last-access updates are off (fsutil behavior query disablelastaccess)";
    let upper = text.to_ascii_uppercase();
    if upper.contains("UPDATES DISABLED") {
        return Err(OFF.to_owned());
    }
    if upper.contains("UPDATES ENABLED") {
        return Ok(());
    }
    let value = text
        .lines()
        .find_map(|line| line.split_once("DisableLastAccess")?.1.split_once('='))
        .and_then(|(_, rest)| {
            let word = rest.split_whitespace().next()?;
            match word.strip_prefix("0x") {
                Some(hex) => u32::from_str_radix(hex, 16).ok(),
                None => word.parse().ok(),
            }
        });
    match value {
        Some(value) if value & 1 == 0 => Ok(()),
        Some(_) => Err(OFF.to_owned()),
        None => Err(format!(
            "fsutil's answer didn't say whether last-access updates are on ({})",
            text.trim()
        )),
    }
}

#[cfg(test)]
mod tests;

//! `cargo xtask set-version <X.Y.Z>` (ticket 4703): the engine's version
//! raised everywhere it is written, for a release's pull request.
//!
//! It sets the workspace's version and each exact engine pin in the root
//! `Cargo.toml`, moves each tracked template's `engine` range at a new
//! minor or major (the engine's own, and the tests' fixtures, which
//! `shuyi new` refuses as well once the engine leaves their range), has cargo refresh each kept lock that holds an engine crate,
//! then keeps the tutorial steps' source locks. A package from a registry
//! or git that was added, removed or moved in any lock fails the run, and
//! every file is written back as it was.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;
use std::process::Command;

use toml_edit::{DocumentMut, Item, Value};

use crate::locks;
use crate::update_locks::{self, After, Locks};

/// The root manifest, `/`-separated from the root.
const MANIFEST: &str = "Cargo.toml";
/// A template's manifest, tracked at any depth.
const TEMPLATES: &str = "*template.ron";
/// What is left to do once the command passed.
pub const LEFT: &str = "left to do: SHUYI_BLESS=1 cargo test -p hello-grid --test golden\n\
     (its diff may change only the two stamps of examples/hello-grid/tests/sessions/stage.session.ron: `engine` and `game`)";

/// A version of the form `X.Y.Z`, ordered by its numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version {
    major: u64,
    minor: u64,
    patch: u64,
}

impl Version {
    /// `X.Y.Z`, each a number with no leading zero; `None` for anything
    /// else, a prerelease or build metadata included.
    pub fn parse(text: &str) -> Option<Self> {
        let number = |part: &str| {
            let plain = !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0'));
            plain.then(|| part.parse::<u64>().ok()).flatten()
        };
        let mut parts = text.split('.');
        let version = Self {
            major: number(parts.next()?)?,
            minor: number(parts.next()?)?,
            patch: number(parts.next()?)?,
        };
        parts.next().is_none().then_some(version)
    }

    /// The versions of `self`'s minor, as a template's `engine` says them.
    fn minor_range(self) -> String {
        let Self { major, minor, .. } = self;
        format!(">={major}.{minor}, <{major}.{}", minor.saturating_add(1))
    }
}

impl std::fmt::Display for Version {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

/// The root manifest `text` at `new`: the workspace's version and every
/// `[workspace.dependencies]` entry with a `path` and a `version`, the
/// engine's exact pins. Comments, order and spacing stay. With it, the
/// version it was at and the pinned crates' names.
pub fn set_manifest(
    text: &str,
    new: Version,
) -> Result<(String, Version, BTreeSet<String>), String> {
    let mut document: DocumentMut = text.parse().map_err(|e| format!("{MANIFEST}: {e}"))?;
    let workspace = document
        .get_mut("workspace")
        .and_then(Item::as_table_mut)
        .ok_or_else(|| format!("{MANIFEST}: no [workspace]"))?;
    let version = workspace
        .get_mut("package")
        .and_then(|package| package.get_mut("version"))
        .and_then(Item::as_value_mut)
        .ok_or_else(|| format!("{MANIFEST}: no [workspace.package] version"))?;
    let old = version
        .as_str()
        .and_then(Version::parse)
        .ok_or_else(|| format!("{MANIFEST}: the workspace's version isn't X.Y.Z"))?;
    if new <= old {
        return Err(format!("{new} isn't above the workspace's version, {old}"));
    }
    replace(version, new.to_string());
    let dependencies = workspace
        .get_mut("dependencies")
        .and_then(Item::as_table_like_mut)
        .ok_or_else(|| format!("{MANIFEST}: no [workspace.dependencies]"))?;
    let mut pinned = BTreeSet::new();
    for (name, item) in dependencies.iter_mut() {
        let Some(entry) = item.as_table_like_mut() else {
            continue;
        };
        if !entry.contains_key("path") {
            continue;
        }
        if let Some(pin) = entry.get_mut("version").and_then(Item::as_value_mut) {
            replace(pin, format!("={new}"));
            pinned.insert(name.get().to_owned());
        }
    }
    if pinned.is_empty() {
        return Err(format!("{MANIFEST}: no engine pin"));
    }
    Ok((document.to_string(), old, pinned))
}

/// `value` as the string `text`, its spacing and comment kept.
fn replace(value: &mut Value, text: String) {
    let decor = value.decor().clone();
    *value = Value::from(text);
    *value.decor_mut() = decor;
}

/// The template `text` with its `engine` range at `new`'s minor, every
/// other byte as it was.
pub fn set_range(path: &str, text: &str, new: Version) -> Result<String, String> {
    let mut found = 0;
    let mut out = String::with_capacity(text.len());
    for line in text.split_inclusive('\n') {
        match line.split_once("engine: \"") {
            Some((indent, rest)) if indent.trim().is_empty() => {
                let (_, after) = rest
                    .split_once('"')
                    .ok_or_else(|| format!("{path}: `engine` has no closing quote"))?;
                found += 1;
                out.push_str(indent);
                out.push_str("engine: \"");
                out.push_str(&new.minor_range());
                out.push('"');
                out.push_str(after);
            }
            _ => out.push_str(line),
        }
    }
    if found == 1 {
        Ok(out)
    } else {
        Err(format!("{path}: {found} `engine:` lines, not one"))
    }
}

/// Has cargo refresh the lock of the project in a folder.
pub type Refresh<'a> = &'a dyn Fn(&Path) -> Result<(), String>;

/// The command over the checkout at `root`: what it did, or why it
/// failed (every file then as it was).
pub fn run(root: &Path, version: &str) -> Result<Vec<String>, Vec<String>> {
    let locks = locks::kept_locks(root)
        .and_then(|kept| {
            Ok(Locks {
                kept,
                all: locks::tracked_locks(root)?,
            })
        })
        .map_err(|e| vec![e])?;
    run_with(
        root,
        version,
        &locks,
        &metadata,
        &update_locks::tutorial_steps_after,
    )
}

/// [`run`] with the locks, cargo and what follows given.
pub fn run_with(
    root: &Path,
    version: &str,
    locks: &Locks,
    refresh: Refresh<'_>,
    after: After<'_>,
) -> Result<Vec<String>, Vec<String>> {
    let new = Version::parse(version)
        .ok_or_else(|| vec![format!("`{version}` isn't a version of the form X.Y.Z")])?;
    let read =
        |path: &str| fs::read_to_string(root.join(path)).map_err(|e| vec![format!("{path}: {e}")]);
    let manifest = read(MANIFEST)?;
    let (raised, old, pinned) = set_manifest(&manifest, new).map_err(|e| vec![e])?;
    let mut writes = vec![(MANIFEST.to_owned(), raised)];
    if (new.major, new.minor) != (old.major, old.minor) {
        for path in templates(root).map_err(|e| vec![e])? {
            let template = set_range(&path, &read(&path)?, new).map_err(|e| vec![e])?;
            writes.push((path, template));
        }
    }

    // Every file the run may write, as it is now.
    let mut saved = Vec::new();
    for path in writes
        .iter()
        .map(|(path, _)| path.as_str())
        .chain(locks.all.iter().map(String::as_str))
    {
        let bytes = fs::read(root.join(path)).map_err(|e| vec![format!("{path}: {e}")])?;
        saved.push((path, bytes));
    }

    let mut errors = apply(root, &writes, &locks.kept, &pinned, refresh);
    if errors.is_empty() {
        errors = after(root);
    }
    if errors.is_empty() {
        errors = outside_moved(root, &locks.all, &saved);
    }
    if errors.is_empty() {
        let mut done: Vec<String> = saved
            .iter()
            .filter(|(path, bytes)| fs::read(root.join(path)).is_ok_and(|now| now != *bytes))
            .map(|(path, _)| format!("{path}: {old} now {new}"))
            .collect();
        done.push(LEFT.to_owned());
        return Ok(done);
    }
    let mut left = Vec::new();
    for (path, bytes) in saved {
        if let Err(e) = fs::write(root.join(path), bytes) {
            errors.push(format!("{path}: not written back: {e}"));
            left.push(path);
        }
    }
    errors.push(if left.is_empty() {
        "every file is as it was before the run".to_owned()
    } else {
        format!("put back by hand: `git checkout -- {}`", left.join(" "))
    });
    Err(errors)
}

/// Every tracked template, `/`-separated from the root.
fn templates(root: &Path) -> Result<Vec<String>, String> {
    let listed = locks::git_at(root, &["ls-files", "-z", "--", TEMPLATES])?;
    let found: Vec<String> = listed
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_owned)
        .collect();
    if found.is_empty() {
        Err("no tracked template.ron".to_owned())
    } else {
        Ok(found)
    }
}

/// Writes `writes`, then refreshes each kept lock that holds one of the
/// `pinned` crates.
fn apply(
    root: &Path,
    writes: &[(String, String)],
    kept: &[String],
    pinned: &BTreeSet<String>,
    refresh: Refresh<'_>,
) -> Vec<String> {
    // Which locks, read before the manifest moves.
    let mut holding = Vec::new();
    for lock in kept {
        match engine_crates(root, lock, pinned) {
            Ok(true) => holding.push(lock),
            Ok(false) => {}
            Err(e) => return vec![e],
        }
    }
    for (path, text) in writes {
        if let Err(e) = fs::write(root.join(path), text) {
            return vec![format!("{path}: {e}")];
        }
    }
    for lock in holding {
        if let Err(e) = refresh(&root.join(locks::folder(lock))) {
            return vec![format!("{lock}: {e}")];
        }
    }
    Vec::new()
}

/// Whether the lock at `lock` holds one of the `pinned` crates.
fn engine_crates(root: &Path, lock: &str, pinned: &BTreeSet<String>) -> Result<bool, String> {
    let text = fs::read_to_string(root.join(lock)).map_err(|e| format!("{lock}: {e}"))?;
    Ok(locks::packages(lock, &text)?
        .iter()
        .any(|(name, _)| pinned.contains(name)))
}

/// An error for each lock where a package with a source, one from a
/// registry or git, was added, removed or moved since `saved`. A member or
/// a path dependency has no source, and may move.
fn outside_moved(root: &Path, all: &[String], saved: &[(&str, Vec<u8>)]) -> Vec<String> {
    let mut errors = Vec::new();
    for (path, bytes) in saved {
        if !all.iter().any(|lock| lock == path) {
            continue;
        }
        let now = match fs::read_to_string(root.join(path)) {
            Ok(now) => now,
            Err(e) => {
                errors.push(format!("{path}: {e}"));
                continue;
            }
        };
        let before = locks::outside(path, &String::from_utf8_lossy(bytes));
        match (before, locks::outside(path, &now)) {
            (Ok(before), Ok(after)) => {
                let line = |sign: char, (name, version, _): &locks::Outside| {
                    format!("{sign} {name} {version}")
                };
                let moved: Vec<String> = before
                    .difference(&after)
                    .map(|package| line('-', package))
                    .chain(after.difference(&before).map(|package| line('+', package)))
                    .collect();
                if !moved.is_empty() {
                    errors.push(format!(
                        "{path}: packages from outside the repository moved:\n  {}",
                        moved.join("\n  ")
                    ));
                }
            }
            (Err(e), _) | (_, Err(e)) => errors.push(e),
        }
    }
    errors
}

/// `cargo metadata` in `dir`, which brings its lock up to its manifests
/// and leaves what is locked from outside as it is.
fn metadata(dir: &Path) -> Result<(), String> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1"])
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cargo did not run: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "`cargo metadata` failed:\n{}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        ))
    }
}

#[cfg(test)]
mod tests;

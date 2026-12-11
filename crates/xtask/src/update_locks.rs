//! `cargo xtask update-locks -p <spec> [--precise <version>]
//! [--allow-others]` (ticket 3921): one crate moved in every kept lock
//! at once.
//!
//! It runs `cargo update -p <spec>` in each kept lock's folder
//! ([`locks::kept_locks`]) that holds the spec, then `tutorial-steps
//! --locks` (the steps' source locks from the steps) and `--check`. A
//! lock where any other package was added, removed or moved fails the
//! run, naming it, unless `--allow-others`. On a refusal or any error,
//! every tracked lock is written back as it was when the run started, so
//! a refused run leaves nothing to commit.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use crate::locks::{self, Package};
use crate::tutorial_steps;

/// What to move: `name`, or `name@version` when a lock holds two
/// versions, as cargo takes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Spec {
    /// As written, handed to cargo.
    raw: String,
    /// The package's name.
    name: String,
    /// The version after `@`, whole or partial (`1`, `1.0`, `1.0.154`).
    version: Option<String>,
}

impl Spec {
    /// `name` or `name@version`; `None` for an empty name or version.
    pub fn parse(raw: &str) -> Option<Self> {
        let (name, version) = match raw.rsplit_once('@') {
            Some((name, version)) => (name, Some(version)),
            None => (raw, None),
        };
        if name.is_empty() || version.is_some_and(str::is_empty) {
            return None;
        }
        Some(Self {
            raw: raw.to_owned(),
            name: name.to_owned(),
            version: version.map(str::to_owned),
        })
    }

    /// Whether `package` is the spec's: its name, and its version when
    /// the spec names one, by [`version_matches`].
    fn matches(&self, (name, version): &Package) -> bool {
        *name == self.name
            && self
                .version
                .as_ref()
                .is_none_or(|wanted| version_matches(wanted, version))
    }
}

/// Whether the spec's version `wanted` matches the locked `version`, as
/// cargo's partial versions do (`cargo-util-schemas`, `PartialVersion`):
/// the components `wanted` gives are equal, a prerelease is matched only
/// when `wanted` names it, and build metadata only when `wanted` has some.
pub fn version_matches(wanted: &str, version: &str) -> bool {
    let (wanted, wanted_build) = split_once_opt(wanted, '+');
    let (wanted, wanted_pre) = split_once_opt(wanted, '-');
    let (version, build) = split_once_opt(version, '+');
    let (version, pre) = split_once_opt(version, '-');
    let wanted: Vec<&str> = wanted.split('.').collect();
    let version: Vec<&str> = version.split('.').collect();
    wanted.len() <= version.len()
        && wanted.iter().zip(&version).all(|(a, b)| a == b)
        && wanted_pre.map_or(pre.is_none(), |wanted| pre == Some(wanted))
        && wanted_build.is_none_or(|wanted| build == Some(wanted))
}

/// `text` split at the first `at`: before it, and after it if it is there.
fn split_once_opt(text: &str, at: char) -> (&str, Option<&str>) {
    match text.split_once(at) {
        Some((before, after)) => (before, Some(after)),
        None => (text, None),
    }
}

/// The command's arguments.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// `-p <spec>`.
    pub spec: Spec,
    /// `--precise <version>`.
    pub precise: Option<String>,
    /// `--allow-others`: other packages may move too.
    pub allow_others: bool,
}

impl Options {
    /// `-p <spec>`, then `--precise <version>` and `--allow-others` in any
    /// order; `None` for anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut spec = None;
        let mut precise = None;
        let mut allow_others = false;
        let mut args = args.iter();
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "-p" | "--package" if spec.is_none() => spec = Some(Spec::parse(args.next()?)?),
                "--precise" if precise.is_none() => {
                    precise = Some(args.next().filter(|v| !v.is_empty())?.clone());
                }
                "--allow-others" if !allow_others => allow_others = true,
                _ => return None,
            }
        }
        Some(Self {
            spec: spec?,
            precise,
            allow_others,
        })
    }

    /// `cargo`'s arguments: `update -p <spec>`, and `--precise`.
    fn cargo_args(&self) -> Vec<String> {
        let mut args = vec!["update".to_owned(), "-p".to_owned(), self.spec.raw.clone()];
        if let Some(version) = &self.precise {
            args.extend(["--precise".to_owned(), version.clone()]);
        }
        args
    }
}

/// Whether a lock holds the spec.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Holds {
    /// It does: cargo moves it there.
    Yes,
    /// It holds the name at these other versions only: skipped, and
    /// listed.
    OtherVersions(Vec<String>),
    /// It doesn't hold the name.
    No,
}

/// Whether `packages` hold `spec`.
pub fn holds(spec: &Spec, packages: &BTreeSet<Package>) -> Holds {
    if packages.iter().any(|package| spec.matches(package)) {
        return Holds::Yes;
    }
    let versions: Vec<String> = packages
        .iter()
        .filter(|(name, _)| *name == spec.name)
        .map(|(_, version)| version.clone())
        .collect();
    if versions.is_empty() {
        Holds::No
    } else {
        Holds::OtherVersions(versions)
    }
}

/// The packages other than the spec's that moved from `before` to
/// `after`, each `+ name version` (added) or `- name version` (removed):
/// a move is one of each. The spec's own are its versions removed and any
/// version of its name added; another version of its name removed is
/// another package's move.
pub fn others_moved(
    spec: &Spec,
    before: &BTreeSet<Package>,
    after: &BTreeSet<Package>,
) -> Vec<String> {
    let removed = before
        .difference(after)
        .filter(|package| !spec.matches(package))
        .map(|(name, version)| format!("- {name} {version}"));
    let added = after
        .difference(before)
        .filter(|(name, _)| *name != spec.name)
        .map(|(name, version)| format!("+ {name} {version}"));
    removed.chain(added).collect()
}

/// What the run touches: the kept locks it may move, and every lock it
/// writes back on a failure, each `/`-separated from the root.
pub struct Locks {
    /// The kept locks ([`locks::kept_locks`]).
    pub kept: Vec<String>,
    /// Every tracked lock, the kept ones and the steps' source locks.
    pub all: Vec<String>,
}

/// Runs `cargo update` with the arguments in a folder.
pub type Update<'a> = &'a dyn Fn(&Path, &[String]) -> Result<(), String>;
/// What runs after the locks moved: its errors.
pub type After<'a> = &'a dyn Fn(&Path) -> Vec<String>;

/// The command over the checkout at `root`: what it did, or why it
/// failed (every lock then as it was).
pub fn run(root: &Path, options: &Options) -> Result<Vec<String>, Vec<String>> {
    let locks = locks::kept_locks(root)
        .and_then(|kept| Ok((kept, locks::tracked_locks(root)?)))
        .map_err(|e| vec![e])?;
    let locks = Locks {
        kept: locks.0,
        all: locks.1,
    };
    if !options.allow_others {
        let mut errors = drifted_from_head(root, &options.spec, &locks.kept)?;
        if !errors.is_empty() {
            errors.push(
                "nothing was run: commit or discard those changes, or pass --allow-others"
                    .to_owned(),
            );
            return Err(errors);
        }
    }
    run_with(root, options, &locks, &cargo, &tutorial_steps_after)
}

/// [`drifted`] over each of the `kept` locks of the checkout at `root`,
/// against its text at `HEAD`. A lock added since `HEAD` has no committed
/// text: its bytes at the run's start are its baseline, as every lock's
/// are.
pub fn drifted_from_head(
    root: &Path,
    spec: &Spec,
    kept: &[String],
) -> Result<Vec<String>, Vec<String>> {
    let mut errors = Vec::new();
    for lock in kept {
        let at_head =
            git_at(root, &["ls-tree", "--name-only", "HEAD", "--", lock]).map_err(|e| vec![e])?;
        if at_head.trim().is_empty() {
            continue;
        }
        let committed = git_at(root, &["show", &format!("HEAD:{lock}")]).map_err(|e| vec![e])?;
        let current =
            fs::read_to_string(root.join(lock)).map_err(|e| vec![format!("{lock}: {e}")])?;
        errors.extend(drifted(spec, lock, &committed, &current));
    }
    Ok(errors)
}

/// `git <args>` in the checkout at `root`, whatever repository the
/// environment points git at (`GIT_DIR` and its kin, set inside a hook):
/// its output, or its error.
fn git_at(root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_PREFIX")
        .output()
        .map_err(|e| format!("git doesn't run: {e}"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// The lock `lock` held to its committed text before the run starts: an
/// error when a package other than the spec's already moved. Cargo
/// resolves the root's lock as `cargo xtask` starts, before this command
/// reads its arguments, so a manifest edited for a requirement change can
/// move other packages there that the run's own baseline would never
/// show.
pub fn drifted(spec: &Spec, lock: &str, committed: &str, current: &str) -> Option<String> {
    if committed == current {
        return None;
    }
    let before = match locks::packages(lock, committed) {
        Ok(before) => before,
        Err(e) => return Some(format!("{e} (at HEAD)")),
    };
    let after = match locks::packages(lock, current) {
        Ok(after) => after,
        Err(e) => return Some(e),
    };
    let others = others_moved(spec, &before, &after);
    (!others.is_empty()).then(|| {
        format!(
            "{lock}: already differs from HEAD in packages other than {} (cargo resolves it as `cargo xtask` starts, after a manifest edit):\n  {}",
            spec.raw,
            others.join("\n  ")
        )
    })
}

/// [`run`] with the locks, cargo and what follows given.
pub fn run_with(
    root: &Path,
    options: &Options,
    locks: &Locks,
    update: Update<'_>,
    after: After<'_>,
) -> Result<Vec<String>, Vec<String>> {
    let mut saved = Vec::new();
    for lock in &locks.all {
        let bytes = fs::read(root.join(lock)).map_err(|e| vec![format!("{lock}: {e}")])?;
        saved.push((lock, bytes));
    }
    let outcome = move_locks(root, options, &locks.kept, update);
    let errors = match &outcome {
        Ok(_) => {
            let mut errors = after(root);
            if errors.is_empty() && !options.allow_others {
                errors = moved_elsewhere(root, &options.spec, &saved);
            }
            errors
        }
        Err(errors) => errors.clone(),
    };
    if errors.is_empty() {
        return outcome;
    }
    let mut errors = errors;
    let mut left = Vec::new();
    for (lock, bytes) in saved {
        if let Err(e) = fs::write(root.join(lock), bytes) {
            errors.push(format!("{lock}: not written back: {e}"));
            left.push(lock.as_str());
        }
    }
    if left.is_empty() {
        errors.push(format!(
            "every lock is as it was before the run{}",
            if options.allow_others {
                ""
            } else {
                "; --allow-others lets other packages move"
            }
        ));
    } else {
        errors.push(format!(
            "{} lock(s) may still hold the refused change: put them back with `git checkout -- {}`",
            left.len(),
            left.join(" ")
        ));
    }
    Err(errors)
}

/// The loop: `cargo update` in each kept lock holding the spec, and the
/// check of what else moved. What it did, or its refusals and cargo's
/// error.
fn move_locks(
    root: &Path,
    options: &Options,
    kept: &[String],
    update: Update<'_>,
) -> Result<Vec<String>, Vec<String>> {
    let spec = &options.spec;
    let args = options.cargo_args();
    let mut notes = Vec::new();
    let mut errors = Vec::new();
    let mut moved = 0;
    for lock in kept {
        let before = read_packages(root, lock).map_err(|e| vec![e])?;
        match holds(spec, &before) {
            Holds::No => continue,
            Holds::OtherVersions(versions) => {
                notes.push(format!(
                    "{lock}: skipped, it holds {} at {} only",
                    spec.name,
                    versions.join(", ")
                ));
                continue;
            }
            Holds::Yes => {}
        }
        let dir = root.join(locks::folder(lock));
        if let Err(e) = update(&dir, &args) {
            errors.push(format!("{lock}: {e}"));
            return Err(errors);
        }
        let after = read_packages(root, lock).map_err(|e| vec![e])?;
        let others = others_moved(spec, &before, &after);
        if !others.is_empty() && !options.allow_others {
            errors.push(format!(
                "{lock}: `cargo {}` moved other packages too:\n  {}",
                args.join(" "),
                others.join("\n  ")
            ));
            continue;
        }
        moved += 1;
        let now: Vec<&str> = after
            .iter()
            .filter(|(name, _)| *name == spec.name)
            .map(|(_, version)| version.as_str())
            .collect();
        let mut note = format!("{lock}: {} now {}", spec.name, now.join(", "));
        if !others.is_empty() {
            let _ = write!(note, " (and {})", others.join(", "));
        }
        notes.push(note);
    }
    if !errors.is_empty() {
        return Err(errors);
    }
    if moved == 0 {
        return Err(vec![format!("no kept lock holds {}", spec.raw)]);
    }
    Ok(notes)
}

/// Every tracked lock, the steps' source locks that `tutorial-steps
/// --locks` rewrote among them, held to its bytes from the run's start:
/// one where a package other than the spec's moved, as an error. The
/// `cargo update` loop checks the kept locks one by one; this catches a
/// lock it never ran in that changed anyway, such as a source lock
/// copied from steps that held another version.
fn moved_elsewhere(root: &Path, spec: &Spec, saved: &[(&String, Vec<u8>)]) -> Vec<String> {
    let mut errors = Vec::new();
    for (lock, bytes) in saved {
        let now = match fs::read(root.join(lock)) {
            Ok(now) if now == *bytes => continue,
            Ok(now) => now,
            Err(e) => {
                errors.push(format!("{lock}: {e}"));
                continue;
            }
        };
        let before = locks::packages(lock, &String::from_utf8_lossy(bytes));
        let after = locks::packages(lock, &String::from_utf8_lossy(&now));
        match (before, after) {
            (Ok(before), Ok(after)) => {
                let others = others_moved(spec, &before, &after);
                if !others.is_empty() {
                    errors.push(format!(
                        "{lock}: other packages moved too:\n  {}",
                        others.join("\n  ")
                    ));
                }
            }
            (Err(e), _) | (_, Err(e)) => errors.push(e),
        }
    }
    errors
}

/// The packages of the lock at `lock`, from the root.
fn read_packages(root: &Path, lock: &str) -> Result<BTreeSet<Package>, String> {
    let text = fs::read_to_string(root.join(lock)).map_err(|e| format!("{lock}: {e}"))?;
    locks::packages(lock, &text)
}

/// `cargo <args>` in `dir`, its own errors passed through.
fn cargo(dir: &Path, args: &[String]) -> Result<(), String> {
    let output = Command::new("cargo")
        .args(args)
        .current_dir(dir)
        .output()
        .map_err(|e| format!("cargo did not run: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "`cargo {}` failed:\n{}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim_end()
        ))
    }
}

/// `tutorial-steps --locks`, then `--check`.
fn tutorial_steps_after(root: &Path) -> Vec<String> {
    let errors = tutorial_steps::run(root, &tutorial_steps::Mode::Locks);
    if !errors.is_empty() {
        return errors;
    }
    tutorial_steps::run(root, &tutorial_steps::Mode::Check)
}

#[cfg(test)]
mod tests;

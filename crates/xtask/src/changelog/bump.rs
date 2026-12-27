//! Which part of a 0.x version the next release raises (ticket 4726,
//! ADR-0264): [`causes`] is the one place that works it out. A break, a raised
//! minimum Rust or a new feature makes a minor release; bug fixes alone make
//! a patch.
//!
//! `cargo xtask check-publish --bump` ([`check`]) holds the workspace's
//! version to it: a patch that holds a break is refused, and one that holds a
//! new feature is warned about, as Nick may count one as a fix
//! (`D-2026-12-26.2`).

use std::collections::HashSet;
use std::fs;
use std::path::Path;

use super::{Entry, is_release_tag, read_entry, subject_ticket, workspace_version};
use crate::tickets::read_ticket_files;

#[cfg(test)]
mod tests;

/// Runs `git` with these arguments and gives its output.
type Git<'a> = &'a dyn Fn(&[&str]) -> Result<String, String>;

/// The part of a 0.x version a release raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Level {
    /// 0.2.3 to 0.2.4.
    Patch,
    /// 0.2.3 to 0.3.0.
    Minor,
}

/// Why a release is a minor one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Why {
    /// A `Breaking:` line, or the minimum Rust raised.
    Break,
    /// A ticket of `type: feature`.
    Feature,
}

/// One thing that makes a release a minor one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Cause {
    pub why: Why,
    /// The ticket, if one is known, and what it did.
    pub what: String,
}

/// The level that `causes` make.
pub(crate) fn level(causes: &[Cause]) -> Level {
    if causes.is_empty() {
        Level::Patch
    } else {
        Level::Minor
    }
}

/// What makes the release after `last` (`X.Y.Z`) a minor one; nothing when it
/// holds bug fixes alone. `tags` are the repository's release tags.
///
/// The features are those since `last`. The breaks are those since the first
/// release of `last`'s minor, as none of its patches may hold one: a tag that
/// was refused for its break may stay, and must not hide it from the next.
pub(crate) fn causes(
    root: &Path,
    tags: &[&str],
    last: &str,
    git: Git,
) -> Result<Vec<Cause>, String> {
    let [major, minor, _] = numbers(last);
    let first = tags
        .iter()
        .filter_map(|tag| tag.strip_prefix('v'))
        .filter(|tag| numbers(tag)[..2] == [major, minor])
        .min_by_key(|tag| numbers(tag))
        .unwrap_or(last);
    let mut causes = since(root, &format!("v{first}"), git)?;
    causes.retain(|cause| cause.why == Why::Break);
    let new = since(root, &format!("v{last}"), git)?;
    causes.extend(new.into_iter().filter(|c| c.why == Why::Feature));
    Ok(causes)
}

/// The breaks and the new features of the done tickets that `tag`'s tree
/// lacks, and the minimum Rust raised since.
fn since(root: &Path, tag: &str, git: Git) -> Result<Vec<Cause>, String> {
    let listed = git(&["ls-tree", "--name-only", tag, "tickets/done/"])?;
    // By id, as a done ticket's file may be renamed.
    let before: HashSet<&str> = listed
        .lines()
        .filter_map(|path| path.trim().strip_prefix("tickets/done/")?.get(..4))
        .collect();
    let done = root.join("tickets").join("done");
    let tickets = read_ticket_files(&done).map_err(|e| format!("tickets/done: {e}"))?;
    let mut causes = Vec::new();
    for (file, content) in &tickets {
        if file.get(..4).is_some_and(|id| !before.contains(id)) {
            causes.extend(causes_of(&read_entry(file, content)?));
        }
    }
    causes.extend(raised_rust(root, tag, git)?);
    Ok(causes)
}

/// A ticket's causes: one for each `Breaking:` line, and one if it is a
/// feature.
fn causes_of(entry: &Entry) -> Vec<Cause> {
    let Entry { id, title, .. } = entry;
    let mut causes: Vec<Cause> = entry
        .breaking
        .iter()
        .map(|line| Cause {
            why: Why::Break,
            what: format!("[{id}] {line}"),
        })
        .collect();
    if entry.kind == "feature" {
        causes.push(Cause {
            why: Why::Feature,
            what: format!("[{id}] {title}"),
        });
    }
    causes
}

/// The minimum Rust raised since `tag`, with the ticket whose commit did it.
fn raised_rust(root: &Path, tag: &str, git: Git) -> Result<Option<Cause>, String> {
    let old = minimum_rust(&git(&["show", &format!("{tag}:Cargo.toml")])?)?;
    let new = minimum_rust(&read_manifest(root)?)?;
    if numbers(&new) <= numbers(&old) {
        return Ok(None);
    }
    let range = format!("{tag}..HEAD");
    // The commit that wrote the new value, not one that reformats its line.
    let value = format!("-S\"{new}\"");
    let log = git(&[
        "log",
        "--first-parent",
        &value,
        "--format=%s",
        &range,
        "--",
        "Cargo.toml",
    ])?;
    let by = log.lines().find_map(subject_ticket);
    let by = by.map_or_default(|id| format!("[{id}] "));
    Ok(Some(Cause {
        why: Why::Break,
        what: format!("{by}the minimum Rust raised from {old} to {new}"),
    }))
}

fn read_manifest(root: &Path) -> Result<String, String> {
    fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))
}

/// `[workspace.package] rust-version` of a root `Cargo.toml`'s text.
fn minimum_rust(manifest: &str) -> Result<String, String> {
    let table: toml::Table = toml::from_str(manifest).map_err(|e| format!("Cargo.toml: {e}"))?;
    table
        .get("workspace")
        .and_then(|w| w.get("package")?.get("rust-version")?.as_str())
        .map(str::to_string)
        .ok_or_else(|| "Cargo.toml: no `rust-version` in `[workspace.package]`".to_string())
}

/// `1.98` or `1.98.0` as three numbers, a missing one 0.
fn numbers(version: &str) -> [u64; 3] {
    let mut parts = version.split('.').map(|p| p.parse().unwrap_or(0));
    std::array::from_fn(|_| parts.next().unwrap_or(0))
}

/// The version after `last` that raises `level`.
pub(crate) fn next(last: &str, level: Level) -> String {
    let [major, minor, patch] = numbers(last);
    match level {
        Level::Patch => format!("{major}.{minor}.{}", patch + 1),
        Level::Minor => format!("{major}.{}.0", minor + 1),
    }
}

/// What [`check`] found.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Checked {
    /// The next version by the rule, and why.
    pub says: String,
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Holds the workspace's version to what was done since the release before
/// it: as a patch it may hold no break, and a new feature in it is a warning.
/// Any version, a new minor too, is held back by a bug an earlier release
/// named that is still open (`known_bugs`). In a `rehearsal` a break and such
/// a bug are warnings. A version that is out already
/// isn't raised yet, so nothing is wrong with it.
pub fn check(root: &Path, rehearsal: bool, git: Git) -> Result<Checked, String> {
    let version = workspace_version(&read_manifest(root)?)?;
    // The release being made: this version's tag, if it is on this commit.
    let here = git(&["tag", "--points-at", "HEAD"])?;
    let making = here
        .lines()
        .map(str::trim)
        .find(|tag| tag.strip_prefix('v') == Some(version.as_str()));
    let tags = git(&["tag", "--list", "v*"])?;
    let tags: Vec<&str> = tags
        .lines()
        .map(str::trim)
        .filter(|tag| is_release_tag(tag) && Some(*tag) != making)
        .collect();
    // The newest release up to this version.
    let last = tags
        .iter()
        .filter_map(|tag| tag.strip_prefix('v'))
        .filter(|tag| numbers(tag) <= numbers(&version))
        .max_by_key(|tag| numbers(tag))
        .ok_or_else(|| {
            format!("no release tag before {version} here: fetch them (`git fetch --tags`)")
        })?;
    let causes = causes(root, &tags, last, git)?;
    let needed = next(last, level(&causes));
    let mut says = format!("after v{last}, the next version is {needed}");
    if causes.is_empty() {
        says.push_str(": no break and no new feature since");
    }
    for cause in &causes {
        let why = match cause.why {
            Why::Break => "a break",
            Why::Feature => "a new feature",
        };
        says = format!("{says}\n  {why}: {}", cause.what);
    }
    let mut checked = Checked {
        says,
        ..Checked::default()
    };
    if version == last {
        return Ok(checked);
    }
    crate::known_bugs::check_tag(
        root,
        &version,
        rehearsal,
        &mut checked.errors,
        &mut checked.warnings,
    )?;
    let ([major, minor, _], [last_major, last_minor, _]) = (numbers(&version), numbers(last));
    if (major, minor) != (last_major, last_minor) {
        return Ok(checked);
    }
    for Cause { why, what } in &causes {
        match why {
            Why::Break if rehearsal => checked.warnings.push(format!(
                "a tag v{version} would be refused, as a patch holds no break: {what}. The next \
                 version is {needed} (ADR-0264)"
            )),
            Why::Break => checked.errors.push(format!(
                "v{version} is a patch and holds a break: {what}. Release {needed} instead \
                 (ADR-0264)"
            )),
            Why::Feature => checked.warnings.push(format!(
                "v{version} is a patch and holds a new feature: {what}. That makes it {needed}, \
                 unless Nick counts the feature as a fix (ADR-0264)"
            )),
        }
    }
    Ok(checked)
}

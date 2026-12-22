//! `cargo xtask check-license-text`: no line a branch adds holds license
//! text, but in a notice file (ticket 2847, ADR-0250).
//!
//! Coding agents write this repository, and the likely way for them to
//! infringe is to repeat code they remember, sometimes with its notice. This
//! reads the lines added since the merge base (the working tree, untracked
//! files included) and fails each that holds one of [`PHRASES`] or starts
//! with a copyright notice, outside the notice files ([`is_notice_file`])
//! and the paths of [`ALLOW`]. It can't see a snippet whose notice was
//! stripped; `cargo deny` reads the crates' licenses, not our files.

use std::path::Path;

use crate::docs_rules;
use crate::pr_size::{self, Tree};

/// The paths that may hold license text, each with why.
pub const ALLOW: &str = "tools/license-text-allow.txt";

/// What to do about the errors, printed once under them.
pub const ADVICE: &str = "License text goes in a notice file, never in code (ADR-0250): a \
    `*-LICENSE.txt` beside a third-party file, with its row in THIRD_PARTY_ASSETS.md; \
    `cargo deny` reads a crate's. Code copied under another license comes out. A file \
    that only names a license goes in tools/license-text-allow.txt, with why.";

/// What a notice starts with, as [`matches()`] names it.
const COPYRIGHT: &str = "a copyright notice";

/// The license phrases, matched in any case. The first that a line holds is
/// the one reported, so `LGPL-` and `AGPL-` come before `GPL-`.
const PHRASES: &[&str] = &[
    "GNU General Public License",
    "GNU Lesser General Public",
    "GNU Affero",
    "Mozilla Public License",
    "LGPL-",
    "AGPL-",
    "GPL-2.0",
    "GPL-3.0",
    "MPL-2.0",
    "SPDX-License-Identifier",
    "Permission is hereby granted",
    "Licensed under the Apache License",
    "All rights reserved",
];

/// A line the branch adds.
#[derive(Debug, PartialEq, Eq)]
pub struct Added {
    pub path: String,
    /// Its number in the new file, from 1.
    pub line: usize,
    pub text: String,
}

/// A line of [`ALLOW`]: a path or glob, and the one phrase it may hold
/// there, or any.
#[derive(Debug, PartialEq, Eq)]
pub struct Allow {
    glob: String,
    phrase: Option<&'static str>,
}

/// The errors of the branch in `repo_root` against `base`, one
/// `path:line: phrase` a line; empty is clean.
pub fn run(repo_root: &Path, base: Option<&str>) -> Vec<String> {
    let base = pr_size::base_of(repo_root, base);
    check(repo_root, &base).unwrap_or_else(|e| vec![e])
}

fn check(repo_root: &Path, base: &str) -> Result<Vec<String>, String> {
    let text = std::fs::read_to_string(repo_root.join(ALLOW))
        .map_err(|e| format!("{ALLOW} can't be read: {e}"))?;
    let allow = parse_allow(&text)?;
    let mut errors = Vec::new();
    for added in added_lines(repo_root, base)? {
        // Each phrase of the line, as an entry may allow only one of them.
        let refused = matches(&added.text).find(|phrase| !allowed(&added.path, phrase, &allow));
        if let Some(phrase) = refused {
            errors.push(format!("{}:{}: {phrase}", added.path, added.line));
        }
    }
    Ok(errors)
}

/// The entries of [`ALLOW`]'s `text`: `<path or glob>`, then `| <phrase>`
/// to allow that phrase alone, then `# <why>`, which each needs.
fn parse_allow(text: &str) -> Result<Vec<Allow>, String> {
    let mut entries = Vec::new();
    for (index, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let at = format!("{ALLOW}:{}", index + 1);
        let (entry, why) = line.split_once('#').unwrap_or((line, ""));
        if why.trim().is_empty() {
            return Err(format!("{at}: say why after a `#`"));
        }
        let (glob, phrase) = match entry.split_once('|') {
            None => (entry, None),
            Some((glob, name)) => {
                let name = name.trim();
                let phrase = PHRASES.iter().copied().find(|phrase| *phrase == name);
                if phrase.is_none() {
                    return Err(format!("{at}: `{name}` is no phrase this check looks for"));
                }
                (glob, phrase)
            }
        };
        entries.push(Allow {
            glob: glob.trim().to_owned(),
            phrase,
        });
    }
    Ok(entries)
}

/// Whether `path` may hold `phrase`.
fn allowed(path: &str, phrase: &str, allow: &[Allow]) -> bool {
    is_notice_file(path)
        || allow.iter().any(|entry| {
            entry.phrase.is_none_or(|only| only == phrase) && docs_rules::matches(&entry.glob, path)
        })
}

/// Whether `path` is where license text belongs (a notice, a snapshot of
/// one) or is only written about (the tickets and the docs).
fn is_notice_file(path: &str) -> bool {
    const PLACES: [&str; 6] = [
        "LICENSE-*",
        "**/*LICENSE*.txt",
        "**/*NOTICE*",
        "**/*.snap",
        "tickets/**",
        "docs/**",
    ];
    PLACES.iter().any(|glob| docs_rules::matches(glob, path))
}

/// Each license phrase `text`, one line, holds, then [`COPYRIGHT`] for a
/// notice at its start, after any comment marks.
fn matches(text: &str) -> impl Iterator<Item = &'static str> {
    let lower = text.to_lowercase();
    let notice = is_copyright_notice(&lower).then_some(COPYRIGHT);
    PHRASES
        .iter()
        .copied()
        .filter(move |phrase| lower.contains(&phrase.to_lowercase()))
        .chain(notice)
}

/// Whether `lower`, a line in lower case, starts with `copyright` and then
/// `(c)`, `©` or a year.
fn is_copyright_notice(lower: &str) -> bool {
    let start = lower.trim_start_matches(|c: char| c.is_whitespace() || "/*#;-<!%".contains(c));
    let Some(rest) = start.strip_prefix("copyright") else {
        return false;
    };
    let rest = rest.trim_start();
    let year: Vec<char> = rest.chars().take(4).collect();
    rest.starts_with("(c)")
        || rest.starts_with('©')
        || (year.len() == 4
            && year.iter().all(char::is_ascii_digit)
            && (rest.starts_with("19") || rest.starts_with("20")))
}

/// The lines the working tree of `repo_root` adds since it left `base`,
/// every line of an untracked text file among them.
pub fn added_lines(repo_root: &Path, base: &str) -> Result<Vec<Added>, String> {
    let from = crate::pr_base::pr_base(repo_root, base)?;
    let diff = pr_size::git(
        repo_root,
        &[
            "-c",
            "core.quotePath=false",
            "diff",
            "-U0",
            "--inter-hunk-context=0",
            "--no-color",
            "--no-ext-diff",
            "--no-textconv",
            "-M",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            &from,
        ],
    )?;
    let mut added = parse_diff(&diff);
    // The untracked files, which `files_of` lists beside the changed ones.
    let (files, _) = pr_size::files_of(repo_root, base, Tree::Working)?;
    let untracked = pr_size::git(
        repo_root,
        &["ls-files", "--others", "--exclude-standard", "-z"],
    )?;
    for path in untracked.split('\0').filter(|path| !path.is_empty()) {
        // A binary file isn't among them.
        if !files.iter().any(|(file, _)| file == path) {
            continue;
        }
        let bytes = std::fs::read(repo_root.join(path)).map_err(|e| format!("{path}: {e}"))?;
        let text = String::from_utf8_lossy(&bytes);
        added.extend(text.lines().zip(1..).map(|(text, line)| Added {
            path: path.to_owned(),
            line,
            text: text.to_owned(),
        }));
    }
    Ok(added)
}

/// The added lines of `diff`, made with no context. Each hunk's lines are
/// counted from its header, so an added line that reads like a header
/// (`++ b/file`) stays a line.
fn parse_diff(diff: &str) -> Vec<Added> {
    let mut out = Vec::new();
    let mut path = String::new();
    let (mut removed, mut added, mut line) = (0, 0, 0);
    for text in diff.lines() {
        if removed > 0 && text.starts_with('-') {
            removed -= 1;
        } else if added > 0 && text.starts_with('+') {
            out.push(Added {
                path: path.clone(),
                line,
                text: text[1..].to_owned(),
            });
            added -= 1;
            line += 1;
        } else if let Some(name) = text.strip_prefix("+++ ") {
            path = new_path(name);
        } else if let Some(hunk) = hunk(text) {
            (removed, line, added) = hunk;
        }
    }
    out
}

/// The path a `+++ ` line names: `b/<path>`, with a tab after one that has a
/// space, or `"b/<path>"` with a `\` before each quote and backslash.
fn new_path(name: &str) -> String {
    let name = name.trim_end_matches('\t');
    let plain = match name.strip_prefix('"').and_then(|n| n.strip_suffix('"')) {
        Some(quoted) => quoted.replace("\\\"", "\"").replace("\\\\", "\\"),
        None => name.to_owned(),
    };
    plain.strip_prefix("b/").unwrap_or(&plain).to_owned()
}

/// `@@ -a,b +c,d @@` as `(b, c, d)`; a count left out is 1.
fn hunk(header: &str) -> Option<(usize, usize, usize)> {
    let mut words = header.strip_prefix("@@ ")?.split(' ');
    let (_, removed) = range(words.next()?.strip_prefix('-')?)?;
    let (line, added) = range(words.next()?.strip_prefix('+')?)?;
    Some((removed, line, added))
}

fn range(text: &str) -> Option<(usize, usize)> {
    match text.split_once(',') {
        Some((start, count)) => Some((start.parse().ok()?, count.parse().ok()?)),
        None => Some((text.parse().ok()?, 1)),
    }
}

#[cfg(test)]
mod tests;

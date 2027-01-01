//! The one rule of every text held to a size (ticket 3989, ADR-0291):
//! the docs by topic and `llms.txt` (`llms/growth.rs`), the book's pages
//! (`book/budget.rs`) and what an agent reads whole (`context.rs`).
//!
//! No PR re-runs on its base before it merges, so two PRs that each fit can
//! go over together. A text over its cap therefore fails only the branch
//! that grew it or moved its cap ([`hold`]), never `main` or a branch that
//! left it alone; and a cap raised says why in a comment line its base's
//! copy lacks ([`raises`]).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicU32, Ordering};

use crate::adr_index;
use crate::context::thousands;

/// Reads a file, by its path from the root, as the branch's base has it;
/// `None` when it has none.
pub type Read = Box<dyn Fn(&str) -> Option<String>>;

/// What a check compares the checkout with.
pub enum Base {
    /// `main`, or a run that was given no base: no text is a branch's own.
    None,
    /// A branch whose base can't be read: it is held to every cap.
    Unknown,
    /// The branch's base.
    At(Read),
}

impl Base {
    /// The base of the checkout at `root` ([`adr_index::guard_base`]), and
    /// a warning when it can't be read.
    pub fn of(root: &Path) -> (Self, Option<String>) {
        match adr_index::guard_base(root) {
            Ok(None) => (Self::None, None),
            Ok(Some(rev)) => {
                let root = root.to_owned();
                let read = move |path: &str| {
                    adr_index::base_file(&root, &rev, path)
                        .ok()
                        .filter(|text| !text.is_empty())
                };
                (Self::At(Box::new(read)), None)
            }
            Err(e) => (
                Self::Unknown,
                Some(format!(
                    "{e}: a text over its cap fails as if this branch grew it"
                )),
            ),
        }
    }

    /// The file `path` at the base, when there is one to read.
    pub fn read(&self, path: &str) -> Option<String> {
        match self {
            Self::At(read) => read(path),
            Self::None | Self::Unknown => None,
        }
    }

    /// What [`hold`] compares with: `at` gives a text's size and its cap
    /// from the base's files.
    pub fn was(&self, at: impl FnOnce(&Read) -> (u64, Option<u64>)) -> Was {
        match self {
            Self::None => Was::NoBase,
            Self::Unknown => Was::Unknown,
            Self::At(read) => {
                let (size, cap) = at(read);
                Was::At { size, cap }
            }
        }
    }
}

/// Folders of the repository as a commit has them, written to a temporary
/// folder that goes with this value: a text made from many files is made
/// from it as it is from the checkout, and the two are compared.
pub struct Tree(PathBuf);

impl Tree {
    /// The `folders` of the checkout at `root` that the commit `rev` has.
    pub fn at(root: &Path, rev: &str, folders: &[&str]) -> Result<Self, String> {
        static MADE: AtomicU32 = AtomicU32::new(0);
        let made = MADE.fetch_add(1, Ordering::Relaxed);
        let name = format!("xtask-base-{}-{made}", std::process::id());
        let tree = Self(std::env::temp_dir().join(name));
        let _ = fs::remove_dir_all(&tree.0);
        fs::create_dir_all(&tree.0).map_err(|e| format!("{}: {e}", tree.0.display()))?;
        // An index of its own: the checkout's is left alone.
        let index = tree.0.join(".index");
        let git = |args: &[&str]| {
            let output = Command::new("git")
                .args(args)
                .current_dir(root)
                .env("GIT_INDEX_FILE", &index)
                .output()
                .map_err(|e| format!("git: {e}"))?;
            let stderr = String::from_utf8_lossy(&output.stderr);
            let failed = || format!("git {}: {}", args.join(" "), stderr.trim());
            output.status.success().then_some(()).ok_or_else(failed)
        };
        for folder in folders {
            let held = format!("{rev}:{folder}");
            if git(&["rev-parse", "--verify", "-q", &held]).is_ok() {
                git(&["read-tree", &format!("--prefix={folder}/"), &held])?;
            }
        }
        let prefix = format!("--prefix={}/", tree.0.to_string_lossy().replace('\\', "/"));
        git(&["checkout-index", "-a", &prefix])?;
        Ok(tree)
    }

    /// Its folder, laid out as the repository's root is.
    pub fn root(&self) -> &Path {
        &self.0
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        // One left behind is in the system's temporary folder.
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// A text at the branch's base.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Was {
    /// [`Base::None`].
    NoBase,
    /// [`Base::Unknown`].
    Unknown,
    /// Its size there (0 for a new text), and its cap (`None` for a text
    /// the base doesn't cap).
    At { size: u64, cap: Option<u64> },
}

/// A text and its cap, as the checkout has them.
pub struct Text<'a> {
    pub size: u64,
    pub cap: u64,
    /// What `size` counts (`bytes`).
    pub unit: &'a str,
    /// What is wrong when it is over: the text, its size and its cap.
    pub over: String,
    /// What to do about it.
    pub fix: String,
}

/// What [`hold`] found, with what to print.
#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Fine,
    Warning(String),
    Error(String),
}

/// Holds `text` to its cap. Over it is an error on a branch that grew the
/// text, lowered its cap, or moved the cap and left the text as long; a
/// warning on any other branch, one that shrank it included, and with no
/// base. `was` is asked only for a text over its cap.
pub fn hold(text: &Text, was: impl FnOnce() -> Was) -> Verdict {
    if text.size <= text.cap {
        return Verdict::Fine;
    }
    let Text { over, fix, .. } = text;
    match was() {
        Was::NoBase => Verdict::Warning(format!("{over}. The next PR that grows it fails. {fix}")),
        Was::Unknown => Verdict::Error(format!("{over}. {fix}")),
        Was::At { size, cap } => {
            let lowered = cap.is_none_or(|cap| text.cap < cap);
            let moved = cap != Some(text.cap);
            let before = format!("{} {} at this branch's base", thousands(size), text.unit);
            if text.size > size || lowered || moved && text.size == size {
                Verdict::Error(format!("{over}; it was {before}. {fix}"))
            } else {
                Verdict::Warning(format!(
                    "{over}; it was {before}, so this branch passes: the next PR that grows it \
                     fails. {fix}"
                ))
            }
        }
    }
}

/// A cap of a budget file.
pub struct Cap {
    /// Its name in an error (`actions.md`, `default`).
    pub name: String,
    /// What its line of the file holds, and no line before it but comments
    /// (`page: "actions.md"`).
    pub line: String,
    /// The cap at the base; `None` for one the base doesn't have.
    pub was: Option<u64>,
    pub now: u64,
}

/// An error for each of `caps` raised above the base's with no new reason:
/// its comment in `text`, the budget file `file`, has no line that its
/// comment in the base's text, `base`, lacks.
pub fn raises(file: &str, text: &str, base: &str, caps: &[Cap]) -> Vec<String> {
    caps.iter()
        .filter_map(|cap| {
            let was = cap.was.filter(|was| cap.now > *was)?;
            comment(text, &cap.line)
                .is_subset(&comment(base, &cap.line))
                .then(|| {
                    format!(
                        "{file}: `{}` is raised from {was} to {} with no new `//` comment line on \
                         its row saying why the text can't go elsewhere",
                        cap.name, cap.now
                    )
                })
        })
        .collect()
}

/// The comment lines of the first line of `text` that holds `needle`: the
/// `//` lines right above it, and the one at its end. Both budget files keep a
/// row on one line, so a comment past a row broken over several isn't read,
/// and its raise fails.
fn comment<'a>(text: &'a str, needle: &str) -> BTreeSet<&'a str> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let is_comment = |line: &&&str| line.starts_with("//");
    let Some(at) = lines
        .iter()
        .position(|line| !line.starts_with("//") && line.contains(needle))
    else {
        return BTreeSet::new();
    };
    lines[..at]
        .iter()
        .rev()
        .take_while(is_comment)
        .copied()
        .chain(trailing(lines[at]))
        .map(|line| line.trim_start_matches('/').trim())
        .filter(|line| !line.is_empty())
        .collect()
}

/// The `//` comment at the end of `line`, one inside a string aside.
fn trailing(line: &str) -> Option<&str> {
    let mut quoted = false;
    line.char_indices().find_map(|(at, c)| {
        quoted ^= c == '"';
        (!quoted && line[at..].starts_with("//")).then(|| &line[at..])
    })
}

#[cfg(test)]
mod tests;

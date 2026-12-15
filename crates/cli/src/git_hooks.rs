//! The one rule for a game's git hooks: when a game's
//! `scripts/git-hooks` may become git's `core.hooksPath`. Every writer of
//! the path that `shuyi new` ships or runs follows it: `shuyi repos`, the
//! game's `scripts/setup-linux.sh` (which its dev container runs), and the
//! line `shuyi doctor` gives to set it. The `shuyi-worktrees` skill's
//! *Git's hooks* says it in words.
//!
//! - `core.hooksPath` names `scripts/git-hooks`: set already.
//! - It names another folder: the developer's own hooks, left as they are.
//! - It is unset: the folder `git rev-parse --git-path hooks` names (in a
//!   linked worktree, the main checkout's) is read, hidden files too. A
//!   file there not ending in `.sample` is a hook of the developer's, and
//!   the clone is left as it is; so it is when the folder is there but
//!   can't be read. With none (or no folder), the path is set.

// Ticket 3975.

use std::fs;
use std::io;
use std::path::Path;

/// The game's folder of git hooks, from its root.
pub const HOOKS: &str = "scripts/git-hooks";

/// What a clone's hooks are, by the rule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// `core.hooksPath` names [`HOOKS`].
    Set,
    /// `core.hooksPath` names another folder: the developer's, kept.
    Elsewhere(String),
    /// `core.hooksPath` is unset, and git's own hooks folder holds hooks
    /// of the developer's (these file names): kept.
    Own(Vec<String>),
    /// `core.hooksPath` is unset, and git's own hooks folder is there but
    /// can't be read: it may hold the developer's hooks, so kept.
    Unreadable,
    /// `core.hooksPath` is unset, and nothing would be lost by setting
    /// it: the one case a writer sets it.
    Unset,
}

impl Found {
    /// What a writer that leaves the clone says: why the game's hooks
    /// don't run there, and what would make them. `None` when it doesn't
    /// leave it.
    pub fn kept(&self) -> Option<String> {
        let what = match self {
            Self::Set | Self::Unset => return None,
            Self::Elsewhere(path) => format!("core.hooksPath is {path}, the developer's"),
            Self::Own(files) => format!(
                "core.hooksPath is unset and git's hooks folder has the developer's hooks ({})",
                files.join(", ")
            ),
            Self::Unreadable => "core.hooksPath is unset and git's hooks folder can't be read, \
                                 so it may hold the developer's hooks"
                .to_owned(),
        };
        // No command to set it: that is only offered where the rule sets
        // it, never where it would lose the developer's hooks.
        Some(format!(
            "{what}: kept, so the game's hooks in {HOOKS} don't run there. To run them, copy \
             those hooks into {HOOKS}, combining any of the same name with the game's and \
             leaving the folder they came from, which other clones may share; then point \
             core.hooksPath at it"
        ))
    }
}

/// The rule, from `core.hooksPath` (`None` or empty when unset) and the
/// names of the files in the folder `git rev-parse --git-path hooks`
/// names ([`list`]: `None` when it is there but can't be read), which it
/// asks for only when the path is unset.
pub fn found(
    hooks_path: Option<&str>,
    hooks_folder: impl FnOnce() -> Option<Vec<String>>,
) -> Found {
    match hooks_path.map(str::trim).filter(|path| !path.is_empty()) {
        Some(path) if names_hooks(path) => Found::Set,
        Some(path) => Found::Elsewhere(path.to_owned()),
        None => {
            let Some(files) = hooks_folder() else {
                return Found::Unreadable;
            };
            let mut own: Vec<String> = files
                .into_iter()
                .filter(|name| !name.ends_with(".sample"))
                .collect();
            own.sort();
            if own.is_empty() {
                Found::Unset
            } else {
                Found::Own(own)
            }
        }
    }
}

/// The names of the files in `folder`, hidden ones too: none when it
/// isn't there, and `None` when it is but can't be read.
pub fn list(folder: &Path) -> Option<Vec<String>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Some(Vec::new()),
        Err(_) => return None,
    };
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.ok()?;
        // A folder listed but not searchable can't say what each name
        // is: unreadable. A name gone since (a dangling link) is skipped.
        match fs::metadata(entry.path()) {
            Ok(meta) if meta.is_file() => {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(_) => return None,
        }
    }
    Some(names)
}

/// Whether a `core.hooksPath` names [`HOOKS`]: as it is, or by a path
/// ending in it (a worktree shares its main checkout's setting, which may
/// be that checkout's folder in full).
pub fn names_hooks(path: &str) -> bool {
    let path = path.replace('\\', "/");
    let path = path.trim_end_matches('/');
    path == HOOKS || path.ends_with(&format!("/{HOOKS}"))
}

#[cfg(test)]
mod tests;

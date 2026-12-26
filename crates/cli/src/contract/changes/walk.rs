//! The game's files a migration's `find` strings are searched in: every
//! `*.rs` and `Cargo.toml` below the game's root, but `target/`, every
//! folder whose name starts with `.`, and every folder below the root whose
//! `Cargo.toml` has its own `[workspace]` (an engine checkout kept inside
//! the game).

use std::fs;
use std::path::Path;

use super::CallSite;

/// A file of the game: its path from the root, `/`-separated, and its text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Source {
    pub path: String,
    pub text: String,
}

/// Whether the `Cargo.toml` text `text` makes its folder a workspace's root.
pub fn is_workspace(text: &str) -> bool {
    text.lines().any(|line| {
        let line = line.trim();
        line == "[workspace]" || line.starts_with("[workspace.")
    })
}

/// The game's files below `root`, by path.
pub fn sources(root: &Path) -> Vec<Source> {
    let mut out = Vec::new();
    visit(root, "", &mut out);
    out.sort_by(|a, b| a.path.cmp(&b.path));
    out
}

/// The files of `dir` (at `rel` from the root, `""` for the root) into
/// `out`, and of its folders that are searched.
fn visit(dir: &Path, rel: &str, out: &mut Vec<Source>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().collect();
    entries.sort_by_key(fs::DirEntry::file_name);
    for entry in entries {
        let name = entry.file_name().to_string_lossy().into_owned();
        let path = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        // The entry's own type: a link to a folder isn't followed.
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            if name == "target" || name.starts_with('.') {
                continue;
            }
            let nested = fs::read_to_string(entry.path().join("Cargo.toml"))
                .is_ok_and(|text| is_workspace(&text));
            if !nested {
                visit(&entry.path(), &path, out);
            }
        } else if kind.is_file()
            && (name == "Cargo.toml"
                || Path::new(&name)
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("rs")))
            && let Ok(bytes) = fs::read(entry.path())
        {
            out.push(Source {
                path,
                text: String::from_utf8_lossy(&bytes).into_owned(),
            });
        }
    }
}

/// Every place `find` occurs in `sources`, in their order, then by line and
/// column: the 1-based line, and the 1-based column in characters.
pub fn call_sites(find: &str, sources: &[Source]) -> Vec<CallSite> {
    let mut out = Vec::new();
    if find.is_empty() {
        return out;
    }
    for source in sources {
        for (number, line) in source.text.split('\n').enumerate() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            for (at, _) in line.match_indices(find) {
                out.push(CallSite {
                    file: source.path.clone(),
                    line: u32::try_from(number + 1).unwrap_or(u32::MAX),
                    column: u32::try_from(line[..at].chars().count() + 1).unwrap_or(u32::MAX),
                    text: line.trim().to_owned(),
                });
            }
        }
    }
    out
}

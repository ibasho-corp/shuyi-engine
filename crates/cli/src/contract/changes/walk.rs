//! The game's files a migration's `find` strings are searched in: every
//! UTF-8 file of up to [`LARGEST`] bytes below the game's root with an
//! extension of [`EXTENSIONS`] (code, data, scripts and workflows), but
//! `target/`, every folder whose name starts with `.` except `.cargo/` and
//! `.github/`, and every folder below the root whose `Cargo.toml` has its
//! own `[workspace]` (an engine checkout kept inside the game).

use std::fs;
use std::path::Path;

use super::CallSite;

/// The extensions of the files searched. `md`, `json` and `txt` are left
/// out: ledgers, tickets and lock-like files that quote the engine's names
/// would bury the hits.
const EXTENSIONS: [&str; 11] = [
    "rs", "toml", "ron", "dlg", "map", "sh", "ps1", "yml", "yaml", "js", "html",
];

/// The dot folders searched: Cargo's settings and GitHub's workflows. The
/// others, an agent's copied skills among them, are skipped.
const DOT_FOLDERS: [&str; 2] = [".cargo", ".github"];

/// The largest file searched, in bytes.
pub const LARGEST: u64 = 1_000_000;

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
            if name == "target" || name.starts_with('.') && !DOT_FOLDERS.contains(&name.as_str()) {
                continue;
            }
            let nested = fs::read_to_string(entry.path().join("Cargo.toml"))
                .is_ok_and(|text| is_workspace(&text));
            if !nested {
                visit(&entry.path(), &path, out);
            }
        } else if kind.is_file()
            && has_extension(&name, &EXTENSIONS)
            && entry.metadata().is_ok_and(|m| m.len() <= LARGEST)
            && let Ok(text) = fs::read_to_string(entry.path())
        {
            out.push(Source { path, text });
        }
    }
}

/// Whether the file `path`'s extension is one of `extensions`, in any case.
fn has_extension(path: &str, extensions: &[&str]) -> bool {
    Path::new(path)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| extensions.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Whether `path` is code (`*.rs`, `*.toml`), whose call sites are listed
/// before the others'.
pub fn is_code(path: &str) -> bool {
    has_extension(path, &["rs", "toml"])
}

/// Whether `c` is part of an identifier.
fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Whether the `find` found in `line` at byte `at` stands as whole words: an
/// end of `find` that is part of an identifier has no such character beside
/// it in the line. An end that is punctuation matches beside anything.
fn whole(line: &str, at: usize, find: &str) -> bool {
    let before = line[..at].chars().next_back();
    let after = line[at + find.len()..].chars().next();
    let joined_before = find.starts_with(is_word) && before.is_some_and(is_word);
    let joined_after = find.ends_with(is_word) && after.is_some_and(is_word);
    !joined_before && !joined_after
}

/// Every place `find` occurs in `sources` at word boundaries, in their
/// order, then by line and column: the 1-based line, and the 1-based column
/// in characters.
pub fn call_sites(find: &str, sources: &[Source]) -> Vec<CallSite> {
    let mut out = Vec::new();
    let Some(first) = find.chars().next() else {
        return out;
    };
    for source in sources {
        for (number, line) in source.text.split('\n').enumerate() {
            let line = line.strip_suffix('\r').unwrap_or(line);
            let mut from = 0;
            while let Some(at) = line[from..].find(find).map(|i| from + i) {
                if !whole(line, at, find) {
                    // A match may start inside the one refused.
                    from = at + first.len_utf8();
                    continue;
                }
                from = at + find.len();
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

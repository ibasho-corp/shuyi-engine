//! `cargo xtask check-siblings` (ticket 3756, ADR-0210, turned to what the
//! engine ships by ticket 3771, ADR-0214): developing the engine requires
//! Shuyi Crew, and using it never does. The engine's own process (its
//! gates, CI, git hooks, tracked harness hooks and `.claude/skills/`) may
//! run Shuyi Crew; nothing a game gets from the engine names or needs it.
//! So this fails when:
//!
//! - a crate a game builds on (every one of `crates/` but
//!   [`DEVELOPMENT`]), or a template `shuyi new` writes, names Shuyi Crew
//!   or Shuyi Studio ([`SHIPPED`]), but in the one file that recommends
//!   them ([`RECOMMENDS`]): the engine names them to recommend them as a
//!   sidecar install, and never needs them (ticket 4062, ADR-0248);
//! - a skill of the pack names them in a sentence that doesn't open with
//!   the condition for each one it names ("If Shuyi Crew is installed,"),
//!   or that goes on to what to do without them ([`OPTIONAL_ONLY`]): a
//!   game's developer may take Shuyi Crew as a pass-through, offered and
//!   never needed;
//! - a `Cargo.toml` of the workspace names one of [`NO_PACKAGE`], or a
//!   `crates/work` folder holds ADR-0187's in-engine plan. Shuyi Crew's own
//!   packages ([`crate::crew::PACKAGES`]) are named by
//!   [`crate::crew::MANIFEST`] alone: it pins a release of them
//!   (ticket 3775, ADR-0214 §3), required exactly
//!   ([`crate::crew::requirement_problems`]), and any other manifest naming
//!   them fails, the root's included;
//! - the engine's `Cargo.lock` holds one of those packages, however it got
//!   there: every CI job that resolves the engine would download it from
//!   crates.io (ticket 4259, ADR-0255).
//!
//! `cargo xtask gates --fast` runs it, so the pre-push hook and CI's
//! `tickets` job both do.

use std::fs;
use std::path::{Path, PathBuf};

/// The folders a game gets from the engine, which may never name them, and
/// why.
const SHIPPED: &[(&str, &str, Scope)] = &[
    (
        "crates",
        "a game builds on the engine's crates",
        Scope::Source,
    ),
    (
        "templates",
        "`shuyi new` writes them into a game",
        Scope::Embedded,
    ),
];

/// The folders of [`SHIPPED`] that are the engine's development, not what it
/// ships, and may name them.
const DEVELOPMENT: &[&str] = &["crates/xtask"];

/// The files of [`SHIPPED`] that may name them, each exactly, to recommend
/// them as a sidecar install (ADR-0248): the text `shuyi new` ends with,
/// which the install scripts and the install docs copy, and `doctor`'s
/// optional row of it, with their tests. Any other file of a shipped folder
/// that names them still fails, the same crate's included.
const RECOMMENDS: &[&str] = &["crates/cli/src/contract/doctor/sidecar.rs"];

/// The skill pack, which a game's developer installs: a step there is one
/// every game's session follows.
const PACK: &str = "skills";

/// The openings that make a skill's sentence optional: one for each set of
/// names it may hold, by whether it names Shuyi Crew, and Shuyi Studio.
const OPENINGS: &[(bool, bool, &str)] = &[
    (true, false, "If Shuyi Crew is installed,"),
    (false, true, "If Shuyi Studio is installed,"),
    (true, true, "If Shuyi Crew and Shuyi Studio are installed,"),
];

/// Words that, after the opening, say what to do without them: the step is
/// then required after all. A word starting with one counts (`installs`).
const OPTIONAL_ONLY: &[&str] = &["otherwise", "else", "if not", "install"];

/// The package of ADR-0187's in-engine plan, which no `Cargo.toml` of the
/// workspace names, and Shuyi Crew's, which only [`crate::crew::MANIFEST`]
/// does (ADR-0214 §3).
const NO_PACKAGE: &[&str] = &["shuyi-work", "shuyi-crew", "shuyi-crew-plan"];

/// ADR-0187's crate, which stays out of the engine.
const NO_FOLDER: &str = "crates/work";

/// Folders a walk of the workspace's own files never enters: build output,
/// git's, and other worktrees. A folder `shuyi` embeds whole enters them.
const SKIPPED: &[&str] = &["target", "node_modules"];

/// Runs every check under `root`; empty means nothing the engine ships
/// names or needs them.
pub fn run(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    let pruned: Vec<PathBuf> = DEVELOPMENT.iter().map(|dev| root.join(dev)).collect();
    // Each text file of a walk, or an error for what it couldn't read.
    let texts = |walk: Walk, errors: &mut Vec<String>| -> Vec<(PathBuf, String)> {
        let mut texts = Vec::new();
        // The manifests' walk reads the shipped folders again: one error
        // for each folder it couldn't read.
        for (path, why) in walk.unread {
            let error = unread(root, &path, &why);
            if !errors.contains(&error) {
                errors.push(error);
            }
        }
        for file in walk.files {
            match read_text(&file) {
                Ok(Some(text)) => texts.push((file, text)),
                Ok(None) => {}
                Err(why) => errors.push(unread(root, &file, &why)),
            }
        }
        texts
    };
    for (path, why, scope) in SHIPPED {
        let walk = files_under(&root.join(path), *scope, &pruned);
        for (file, text) in texts(walk, &mut errors) {
            if RECOMMENDS.contains(&shown(root, &file).as_str()) {
                continue;
            }
            for (line, _) in lines_naming(&text) {
                errors.push(format!(
                    "{}:{line}: names Shuyi Crew or Shuyi Studio, and {why}: using the \
                     engine never requires them (ADR-0214)",
                    shown(root, &file)
                ));
            }
        }
    }
    let pack = files_under(&root.join(PACK), Scope::Embedded, &[]);
    for (file, text) in texts(pack, &mut errors) {
        for (line, why) in check_skill(&text) {
            errors.push(format!("{}:{line}: {why}", shown(root, &file)));
        }
    }
    if root.join(NO_FOLDER).exists() {
        errors.push(format!(
            "{NO_FOLDER}: ADR-0187's crate is Shuyi Crew's, in its own repository (ADR-0210)"
        ));
    }
    // The whole tree's manifests. A folder it couldn't read outside the
    // shipped ones (which their walks report), or a manifest it couldn't
    // read outside the workspace's members and the templates, stops
    // nothing: it is none of the workspace's.
    let mut manifests = files_under(root, Scope::Tree, &[]);
    manifests.unread.clear();
    manifests.files.retain(|f| {
        f.file_name().is_some_and(|n| n == "Cargo.toml")
            && (fs::read(f).is_ok() || in_workspace(&shown(root, f)))
    });
    for (file, text) in texts(manifests, &mut errors) {
        let shown = shown(root, &file);
        let pins = shown == crate::crew::MANIFEST;
        for (i, line) in text.lines().enumerate() {
            for name in NO_PACKAGE.iter().filter(|n| has_word(line, n)) {
                if pins && crate::crew::PACKAGES.contains(name) {
                    continue;
                }
                let why = if crate::crew::PACKAGES.contains(name) {
                    format!(
                        "only {} depends on Shuyi Crew, pinning a release for the engine's \
                         development (ADR-0214 §3)",
                        crate::crew::MANIFEST
                    )
                } else {
                    "ADR-0187's plan is Shuyi Crew's, in its own repository (ADR-0210)".to_owned()
                };
                errors.push(format!(
                    "{shown}:{}: names the package `{name}`: {why}",
                    i + 1
                ));
            }
        }
        if pins {
            for problem in crate::crew::requirement_problems(&text) {
                errors.push(format!("{shown}: {problem}"));
            }
        }
    }
    match fs::read_to_string(root.join(ENGINE_LOCK)) {
        Ok(lock) => errors.extend(engine_lock_problems(&lock)),
        // A tree with no lock at its root (a test's) has nothing to hold.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => errors.push(format!("{ENGINE_LOCK}: {e}")),
    }
    errors
}

/// The engine's lock, from the repository's root.
const ENGINE_LOCK: &str = "Cargo.lock";

/// What's wrong with the engine's lock: Shuyi Crew's packages in it.
fn engine_lock_problems(lock: &str) -> Vec<String> {
    match crate::crew::packages_in(lock) {
        Ok(held) => held
            .iter()
            .map(|name| {
                format!(
                    "{ENGINE_LOCK}: holds `{name}`, so every CI job that resolves the engine \
                     downloads it from crates.io: the pin's own workspace is {} (ADR-0255)",
                    crate::crew::MANIFEST
                )
            })
            .collect(),
        Err(e) => vec![format!("{ENGINE_LOCK}: {e}")],
    }
}

/// Each line of `text` that names them as a command or by name, counted
/// from 1, with its text lower-cased.
fn lines_naming(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .map(|(i, line)| (i + 1, line.to_lowercase()))
        .filter(|(_, line)| names(line) != (false, false))
        .collect()
}

/// Whether lower-cased `text` names Shuyi Crew, and Shuyi Studio: by name
/// (`shuyi crew`) or as a command or package (`shuyi-crew`, `shuyi-studio`).
fn names(text: &str) -> (bool, bool) {
    let flat = text.replace('-', " ");
    (flat.contains("shuyi crew"), flat.contains("shuyi studio"))
}

/// The blocks of a skill's Markdown (a list item or a paragraph of its own)
/// in which a sentence names them without opening with the condition for
/// each one it names, or that go on, after an opening, to what to do
/// without them. Each with its first line and why. Every sentence is held
/// to it, not only the block's first: a later sentence that names them
/// unconditionally would make the step required.
fn check_skill(text: &str) -> Vec<(usize, String)> {
    blocks(text)
        .into_iter()
        .filter_map(|(line, block)| skill_block(&block).map(|why| (line, why)))
        .collect()
}

/// Why a skill's block fails, or `None` when it passes.
fn skill_block(block: &str) -> Option<String> {
    let mut opened = false;
    for sentence in sentences(block) {
        let named = names(&sentence.to_lowercase());
        if named == (false, false) {
            continue;
        }
        let opening = OPENINGS
            .iter()
            .find(|(crew, studio, _)| (*crew, *studio) == named)
            .map(|(_, _, opening)| *opening)?;
        if !sentence.starts_with(opening) {
            return Some(format!(
                "names Shuyi Crew or Shuyi Studio in a sentence every game's session follows: \
                 open it with \"{opening}\" (ADR-0214)"
            ));
        }
        opened = true;
    }
    if !opened {
        return None;
    }
    // After the openings, nothing may say what to do without them.
    let mut rest = block.to_lowercase();
    for (_, _, opening) in OPENINGS {
        rest = rest.replace(&opening.to_lowercase(), " ");
    }
    let word = OPTIONAL_ONLY.iter().find(|w| starts_a_word(&rest, w))?;
    Some(format!(
        "says what to do without Shuyi Crew or Shuyi Studio (\"{word}\"), which makes the \
         step required: keep only the opening and what to do with them (ADR-0214)"
    ))
}

/// The sentences of `block`: it splits after a `.`, `?` or `!` followed by a
/// space, outside a code span (`` `a. b` ``, or one of more backticks, which
/// a run of as many closes) and not after an abbreviation (`e.g.`, `etc.`).
fn sentences(block: &str) -> Vec<&str> {
    let mut found = Vec::new();
    let mut start = 0;
    // The length of the backtick run that opened the code span we are in.
    let mut code: Option<usize> = None;
    let bytes = block.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'`' {
            let run = bytes[i..].iter().take_while(|&&c| c == b'`').count();
            code = match code {
                // A run opens a span only if a run as long closes it later;
                // an unmatched one is literal text.
                None => closes_later(&bytes[i + run..], run).then_some(run),
                Some(open) if open == run => None,
                kept => kept,
            };
            i += run;
            continue;
        }
        let ends = matches!(b, b'.' | b'?' | b'!')
            && code.is_none()
            && bytes.get(i + 1) == Some(&b' ')
            && !(b == b'.' && is_abbreviation(&block[start..i]));
        if ends {
            found.push(block[start..=i].trim());
            start = i + 1;
        }
        i += 1;
    }
    found.push(block[start..].trim());
    found.retain(|s| !s.is_empty());
    found
}

/// Whether `rest` holds a run of exactly `run` backticks.
fn closes_later(rest: &[u8], run: usize) -> bool {
    let mut i = 0;
    while i < rest.len() {
        let len = rest[i..].iter().take_while(|&&c| c == b'`').count();
        if len == run {
            return true;
        }
        i += len.max(1);
    }
    false
}

/// Whether the last word of `before` (the text up to a `.`) is an
/// abbreviation, whose `.` ends no sentence: single letters with a `.`
/// between them (`e.g`, `i.e`), or one of [`ABBREVIATIONS`]. A file name or
/// a version (`config.toml`, `1.2`) is not one.
fn is_abbreviation(before: &str) -> bool {
    let word = before
        .rsplit(|c: char| c.is_whitespace() || c == '(')
        .next()
        .unwrap_or("");
    let letters = word.contains('.')
        && word
            .split('.')
            .all(|part| part.len() == 1 && part.chars().all(char::is_alphabetic));
    letters || ABBREVIATIONS.contains(&word.to_lowercase().as_str())
}

/// Words whose `.` ends no sentence.
const ABBREVIATIONS: &[&str] = &["etc", "vs", "cf", "eg", "ie"];

/// The blocks of Markdown `text`, each with its first line: a list item
/// with its indented lines (a fenced block among them too), a heading, a
/// paragraph, or a fenced block of its own. A list item's marker is
/// stripped, and its lines are joined by spaces.
fn blocks(text: &str) -> Vec<(usize, String)> {
    let mut found: Vec<(usize, String)> = Vec::new();
    let mut current: Option<(usize, String)> = None;
    // Whether `current` is a list item, which an indented line continues
    // even after a blank line.
    let mut item = false;
    let mut blank = false;
    // The marker and length of the fence we are in: a closing fence uses
    // the same marker, at least as many, and nothing after them.
    let mut fenced: Option<(char, usize)> = None;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim();
        if let Some((marker, open)) = fenced {
            let run = trimmed.chars().take_while(|&c| c == marker).count();
            if run >= open && trimmed[run..].trim().is_empty() {
                fenced = None;
            } else if let Some((_, block)) = &mut current {
                block.push(' ');
                block.push_str(trimmed);
            }
            continue;
        }
        if trimmed.is_empty() {
            if item {
                blank = true;
            } else {
                found.extend(current.take());
            }
            continue;
        }
        let in_item = item && line.starts_with([' ', '\t']);
        if blank && !in_item {
            found.extend(current.take());
            item = false;
        }
        blank = false;
        if let Some(fence) = fence(trimmed) {
            fenced = Some(fence);
            if !in_item {
                found.extend(current.take());
                current = Some((i + 1, String::new()));
                item = false;
            }
            continue;
        }
        if let Some(item_text) = list_item(trimmed) {
            found.extend(current.take());
            current = Some((i + 1, item_text.to_string()));
            item = true;
            continue;
        }
        if trimmed.starts_with('#') {
            found.extend(current.take());
            found.push((i + 1, trimmed.to_string()));
            item = false;
            continue;
        }
        match &mut current {
            Some((_, block)) => {
                block.push(' ');
                block.push_str(trimmed);
            }
            None => current = Some((i + 1, trimmed.to_string())),
        }
    }
    found.extend(current);
    found
        .into_iter()
        .map(|(line, block)| (line, block.trim().to_string()))
        .collect()
}

/// The marker and length of the fence `line` opens, or `None`: three or
/// more backticks or tildes.
fn fence(line: &str) -> Option<(char, usize)> {
    let marker = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let run = line.chars().take_while(|&c| c == marker).count();
    (run >= 3).then_some((marker, run))
}

/// The text of a list item's first line, its marker (`-`, `*`, `1.`)
/// stripped, or `None` when `line` starts none.
fn list_item(line: &str) -> Option<&str> {
    if let Some(rest) = line.strip_prefix("- ").or_else(|| line.strip_prefix("* ")) {
        return Some(rest.trim_start());
    }
    let digits = line.find(|c: char| !c.is_ascii_digit())?;
    let rest = line[digits..].strip_prefix(". ")?;
    (digits > 0).then(|| rest.trim_start())
}

/// Whether `word` starts a word somewhere in `text`.
fn starts_a_word(text: &str, word: &str) -> bool {
    text.match_indices(word).any(|(at, _)| {
        !text[..at]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    })
}

/// Whether `word` stands whole in `line`: no letter, digit, `_` or `-`
/// next to it (`shuyi-crew` is not in `shuyi-crew-plan`).
fn has_word(line: &str, word: &str) -> bool {
    let joined = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    line.match_indices(word).any(|(at, _)| {
        !line[..at].chars().next_back().is_some_and(joined)
            && !line[at + word.len()..].chars().next().is_some_and(joined)
    })
}

/// The folders whose manifests are the workspace's members' (the root's
/// `members`) or ship (`templates/`): one of them that can't be read fails
/// the guard; any other is no manifest of the engine's.
const MEMBER_FOLDERS: &[&str] = &["crates/", "examples/", "site/snippets/", "templates/"];

/// Whether manifest `path` (from the root, with `/`) is the root's or in
/// [`MEMBER_FOLDERS`].
fn in_workspace(path: &str) -> bool {
    path == "Cargo.toml" || MEMBER_FOLDERS.iter().any(|folder| path.starts_with(folder))
}

/// Which folders a walk enters.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    /// The workspace's own files: no hidden folder, no link to a folder, and
    /// none of [`SKIPPED`] or another checkout.
    Tree,
    /// A shipped source folder: hidden folders and links to folders too
    /// (each read once), but no build output and no other checkout.
    Source,
    /// A folder `shuyi` embeds whole (`crates/cli/build.rs`: the default
    /// template and the skill pack): every folder, as the embedder reads it.
    Embedded,
}

/// What a walk found: the files, and each folder or entry it couldn't read,
/// with why. A guard that skipped those would pass what it never read.
#[derive(Default)]
struct Walk {
    files: Vec<PathBuf>,
    unread: Vec<(PathBuf, String)>,
}

/// Every file under `path` (or `path` itself; none when it doesn't exist)
/// that `scope` enters, but for the folders `pruned` names. Outside
/// [`Scope::Embedded`] it skips [`SKIPPED`] and another checkout inside it
/// (a folder with its own `.git`: a clone of Shuyi Crew beside the engine's
/// files is not the engine's). Outside [`Scope::Tree`] a hidden file still
/// ships (a template's `.mcp.json`), and a link to a folder is followed,
/// each folder read once, so a link to its own parent ends. A pruned folder
/// is left before anything under it is marked read, so a link inside it
/// can't hide the folder it points to.
fn files_under(path: &Path, scope: Scope, pruned: &[PathBuf]) -> Walk {
    let mut found = Walk::default();
    if path.exists() {
        walk(
            path,
            scope,
            pruned,
            &mut std::collections::HashSet::new(),
            &mut found,
        );
    }
    found
}

fn walk(
    path: &Path,
    scope: Scope,
    pruned: &[PathBuf],
    seen: &mut std::collections::HashSet<PathBuf>,
    found: &mut Walk,
) {
    if path.is_file() {
        found.files.push(path.to_path_buf());
        return;
    }
    let entries = match fs::read_dir(path) {
        Ok(entries) => entries,
        // Gone since its parent was listed (a build beside the walk): it
        // ships nothing, as `shuyi-embed` reads it.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return,
        Err(e) => {
            found.unread.push((path.to_path_buf(), e.to_string()));
            return;
        }
    };
    // Marked read only once it opened, so a link that vanished before its
    // read can't make the folder it named be skipped; a folder already
    // read (a link to a parent) ends the walk there.
    if !seen.insert(fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())) {
        return;
    }
    let mut kept = Vec::new();
    for entry in entries {
        match entry.and_then(|e| Ok((e.path(), e.file_type()?))) {
            Ok(entry) => kept.push(entry),
            Err(e) => found.unread.push((path.to_path_buf(), e.to_string())),
        }
    }
    kept.sort_by(|a, b| a.0.cmp(&b.0));
    for (entry, kind) in kept {
        if pruned.contains(&entry) {
            continue;
        }
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        // What is there, a link followed, as `shuyi-embed` reads it: a link
        // to nothing ships nothing, and neither does a FIFO, a socket or a
        // device, which a read could block on.
        let meta = match fs::metadata(&entry) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                found.unread.push((entry, e.to_string()));
                continue;
            }
        };
        if kind.is_symlink() && meta.is_dir() && scope == Scope::Tree {
            continue;
        }
        if meta.is_dir() {
            let skip = match scope {
                Scope::Embedded => false,
                Scope::Source => {
                    SKIPPED.contains(&name) || name == ".git" || entry.join(".git").exists()
                }
                Scope::Tree => {
                    SKIPPED.contains(&name) || name.starts_with('.') || entry.join(".git").exists()
                }
            };
            if !skip {
                walk(&entry, scope, pruned, seen, found);
            }
        } else if meta.is_file() {
            found.files.push(entry);
        }
    }
}

/// The text of `file`, `None` for one that isn't UTF-8 (a picture, a
/// font), which names nothing, or that is gone since its folder was listed;
/// or why it couldn't be read.
fn read_text(file: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(e)
            if matches!(
                e.kind(),
                std::io::ErrorKind::InvalidData | std::io::ErrorKind::NotFound
            ) =>
        {
            Ok(None)
        }
        Err(e) => Err(e.to_string()),
    }
}

/// The error for a folder, an entry or a file the guard couldn't read.
fn unread(root: &Path, path: &Path, why: &str) -> String {
    format!(
        "{}: can't be read ({why}), so check-siblings can't say it names neither Shuyi Crew nor \
         Shuyi Studio",
        shown(root, path)
    )
}

/// `file` relative to `root`, with `/`.
fn shown(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A temporary tree with `files` (path, text), removed when dropped.
    struct Tree(PathBuf);

    impl Tree {
        /// A folder of this call's own, named after `name`, holding `files`.
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            static NEXT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let root = std::env::temp_dir()
                .join(format!("shuyi-siblings-{name}-{}-{n}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for (path, text) in files {
                let file = root.join(path);
                fs::create_dir_all(file.parent().unwrap()).unwrap();
                fs::write(file, text).unwrap();
            }
            Self(root)
        }
    }

    impl Drop for Tree {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn two_trees_of_one_name_are_two_folders() {
        assert_ne!(Tree::new("twice", &[]).0, Tree::new("twice", &[]).0);
    }

    fn errors(name: &str, files: &[(&str, &str)]) -> Vec<String> {
        run(&Tree::new(name, files).0)
    }

    /// A step of a pack skill, which every game's session follows.
    fn skill(name: &str, step: &str) -> Vec<String> {
        errors(name, &[("skills/a/SKILL.md", &steps(step))])
    }

    fn steps(step: &str) -> String {
        format!("# A skill\n\nSome text.\n\n1. A step.\n2. {step}\n3. Another.\n")
    }

    /// The steps [`a_required_skill_step_fails`] holds to the pack.
    const REQUIRED_STEPS: &[(&str, &str)] = &[
        ("command", "Run `shuyi-crew status`."),
        ("helps", "Run `shuyi-crew status` (it helps if installed)."),
        ("by-name", "Run Shuyi Crew before starting a ticket."),
        (
            "otherwise",
            "If Shuyi Crew is installed, report its version; otherwise install and run \
             `shuyi-crew status`.",
        ),
        (
            "other-one",
            "If Shuyi Crew is installed, run `shuyi-studio`.",
        ),
    ];

    #[test]
    fn this_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }

    /// The engine's development may run Shuyi Crew (ADR-0214): its CI, git
    /// hooks, gates, harness settings and `.claude/skills/` steps pass,
    /// required or not (each failed under ADR-0210).
    #[test]
    fn the_engines_own_process_may_run_them() {
        let hook = r#"{"hooks": {"PreToolUse": [{"hooks": [{"command": "shuyi-crew claim"}]}]}}"#;
        let mut files = vec![
            (
                ".github/workflows/ci.yml",
                "jobs:\n  run: shuyi-crew status\n".to_owned(),
            ),
            (
                "scripts/git-hooks/pre-push",
                "#!/bin/sh\nshuyi-studio check\n".to_owned(),
            ),
            (
                ".github/actions/.prepare/action.yml",
                "run: shuyi-crew status\n".to_owned(),
            ),
            ("scripts/pr-title.sh", "shuyi-studio x\n".to_owned()),
            (
                "crates/xtask/src/gates.rs",
                "// runs shuyi-crew check\n".to_owned(),
            ),
            (".mcp.json", r#"{"shuyi-crew": {}}"#.to_owned()),
            (".codex/config.toml", "[shuyi-crew]\n".to_owned()),
            (".claude/settings.json", hook.to_owned()),
        ];
        let skills: Vec<(String, String)> = REQUIRED_STEPS
            .iter()
            .map(|(name, step)| (format!(".claude/skills/{name}/SKILL.md"), steps(step)))
            .collect();
        files.extend(skills.iter().map(|(p, t)| (p.as_str(), t.clone())));
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
        assert_eq!(errors("process", &files), Vec::<String>::new());
    }

    /// What a game gets never names them: a crate but `xtask`, and a
    /// template, hidden files included.
    #[test]
    fn a_shipped_crate_or_template_naming_them_fails() {
        let found = errors(
            "shipped",
            &[
                ("crates/cli/src/main.rs", "// then shuyi-crew status\n"),
                ("templates/grid/README.md", "Run Shuyi Studio.\n"),
                ("templates/grid/.mcp.json", r#"{"shuyi-crew": {}}"#),
                ("crates/xtask/src/crew.rs", "// runs shuyi-crew\n"),
                ("crates/xtaskish/src/lib.rs", "// shuyi-crew\n"),
            ],
        );
        assert_eq!(found.len(), 4, "{found:?}");
        assert!(
            found[0].starts_with("crates/cli/src/main.rs:1: "),
            "{found:?}"
        );
        assert!(found[0].contains("ADR-0214"), "{found:?}");
        assert!(
            found[1].starts_with("crates/xtaskish/src/lib.rs:1: "),
            "{found:?}"
        );
        assert!(
            found[2].starts_with("templates/grid/.mcp.json:1: "),
            "{found:?}"
        );
        assert!(
            found[3].starts_with("templates/grid/README.md:1: "),
            "{found:?}"
        );
    }

    /// The one file that recommends them may name them; the same text
    /// anywhere else in a shipped crate or a template still fails, a file
    /// beside it and its crate's other files included (ADR-0248).
    #[test]
    fn only_the_recommendation_may_name_them() {
        let text = "pub const RECOMMENDATION: &str = \"use Shuyi Crew and Shuyi Studio: \
                    cargo install shuyi-crew\";\n";
        let found = errors(
            "recommends",
            &[
                ("crates/cli/src/contract/doctor/sidecar.rs", text),
                ("crates/cli/src/contract/doctor/sidecar/tests.rs", text),
                ("crates/cli/src/contract/new.rs", text),
                ("crates/app/src/contract/doctor/sidecar.rs", text),
                ("templates/shuyi-default/README.md", text),
            ],
        );
        let files: Vec<&str> = found.iter().map(|e| e.split(':').next().unwrap()).collect();
        assert_eq!(
            files,
            [
                "crates/app/src/contract/doctor/sidecar.rs",
                "crates/cli/src/contract/doctor/sidecar/tests.rs",
                "crates/cli/src/contract/new.rs",
                "templates/shuyi-default/README.md",
            ],
            "{found:?}"
        );
        assert_eq!(RECOMMENDS, ["crates/cli/src/contract/doctor/sidecar.rs"]);
    }

    #[test]
    fn a_required_skill_step_fails() {
        for (name, step) in REQUIRED_STEPS {
            let found = skill(name, step);
            assert_eq!(found.len(), 1, "{step}: {found:?}");
            assert!(found[0].starts_with("skills/a/SKILL.md:6: "), "{found:?}");
        }
    }

    #[test]
    fn an_optional_skill_step_passes() {
        for (name, step) in [
            (
                "crew",
                "If Shuyi Crew is installed, run `shuyi-crew status`.",
            ),
            (
                "studio",
                "If Shuyi Studio is installed, run `shuyi-studio check`.",
            ),
            (
                "both",
                "If Shuyi Crew and Shuyi Studio are installed, run `shuyi-crew status`\n   \
                 and `shuyi-studio check`.",
            ),
        ] {
            assert_eq!(skill(name, step), Vec::<String>::new(), "{step}");
        }
    }

    /// Each sentence that names them opens with its own condition: a later
    /// one can't make the step required.
    #[test]
    fn a_later_sentence_naming_them_needs_its_own_opening() {
        let later = "If Shuyi Crew is installed, run `shuyi-crew status`. Then run \
                     `shuyi-crew land` before pushing.";
        assert_eq!(skill("later", later).len(), 1);
        let both = "If Shuyi Crew is installed, run `shuyi-crew status`. If Shuyi Studio is \
                    installed, run `shuyi-studio check`.";
        assert_eq!(skill("both-later", both), Vec::<String>::new());
        let after = "If Shuyi Crew is installed, run `shuyi-crew status`. Otherwise, ask.";
        assert_eq!(skill("after", after).len(), 1);
        assert_eq!(
            sentences("Run `a. b` now. Then `shuyi-crew.ron`? Yes! End"),
            ["Run `a. b` now.", "Then `shuyi-crew.ron`?", "Yes!", "End"]
        );
    }

    /// A code span of any length, an abbreviation and a fence with a shorter
    /// one inside stay whole.
    #[test]
    fn code_spans_abbreviations_and_nested_fences_stay_whole() {
        let span = "If Shuyi Crew is installed, run ``printf 'ready. '; shuyi-crew status``.";
        assert_eq!(skill("span", span), Vec::<String>::new());
        let abbreviation = "If Shuyi Crew is installed, read its config (e.g. `shuyi-crew.ron`).";
        assert_eq!(skill("abbreviation", abbreviation), Vec::<String>::new());
        let nested = "If Shuyi Crew is installed, compare the output with:\n   ````text\n   \
                      ```\n   # Shuyi Crew status\n   ```\n   ````";
        assert_eq!(skill("nested", nested), Vec::<String>::new());
        assert_eq!(
            sentences("A, e.g. b. Then c, etc. and d. End"),
            ["A, e.g. b.", "Then c, etc. and d.", "End"]
        );
    }

    /// An unmatched backtick run and a dotted file name hide no sentence's
    /// end.
    #[test]
    fn an_unmatched_run_or_a_file_name_ends_its_sentence() {
        for (name, step) in [
            (
                "unmatched",
                "If Shuyi Crew is installed, avoid the `` delimiter. Run shuyi-crew status.",
            ),
            (
                "file",
                "If Shuyi Crew is installed, read config.toml. Run shuyi-crew status.",
            ),
        ] {
            assert_eq!(skill(name, step).len(), 1, "{step}");
        }
        assert_eq!(
            sentences("Read v1.2. Then a.k.a. this. End"),
            ["Read v1.2.", "Then a.k.a. this.", "End"]
        );
    }

    /// A linked folder under a guarded root is read once: a link to its own
    /// parent ends, and a template folder that points elsewhere is read.
    #[cfg(unix)]
    #[test]
    fn a_linked_folder_is_read_once() {
        let tree = Tree::new("link", &[("templates/a.txt", "x\n")]);
        std::os::unix::fs::symlink(".", tree.0.join("templates/.a")).unwrap();
        assert_eq!(run(&tree.0), Vec::<String>::new());
        let tree = Tree::new("alias", &[("tools/grid/README.md", "shuyi-crew status\n")]);
        fs::create_dir_all(tree.0.join("templates")).unwrap();
        std::os::unix::fs::symlink("../tools/grid", tree.0.join("templates/grid")).unwrap();
        let found = run(&tree.0);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    /// A link under `crates/xtask` to a shipped crate can't hide it: the
    /// development folder is left before anything under it is marked read.
    #[cfg(unix)]
    #[test]
    fn a_link_in_a_development_folder_hides_no_shipped_crate() {
        let tree = Tree::new(
            "dev-alias",
            &[
                ("crates/xtask/src/main.rs", "fn main() {}\n"),
                ("crates/zeta/src/lib.rs", "// runs shuyi-crew\n"),
            ],
        );
        std::os::unix::fs::symlink("../zeta", tree.0.join("crates/xtask/alias")).unwrap();
        let found = run(&tree.0);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("crates/zeta/src/lib.rs:1: "),
            "{found:?}"
        );
    }

    /// A folder the guard can't read fails it, never passes unread; a file
    /// that isn't text (a picture) names nothing and passes.
    #[cfg(unix)]
    #[test]
    fn an_unreadable_folder_fails_and_a_binary_file_passes() {
        use std::os::unix::fs::PermissionsExt;
        let tree = Tree::new(
            "unreadable",
            &[("templates/grid/private/README.md", "shuyi-crew\n")],
        );
        fs::write(
            tree.0.join("templates/grid/logo.png"),
            [0xff, 0xfe, 0x00, 0x9f],
        )
        .unwrap();
        let private = tree.0.join("templates/grid/private");
        let before = fs::metadata(&private).unwrap().permissions();
        fs::set_permissions(&private, fs::Permissions::from_mode(0o000)).unwrap();
        let readable_anyway = fs::read_dir(&private).is_ok();
        let found = run(&tree.0);
        fs::set_permissions(&private, before).unwrap();
        if readable_anyway {
            // Running as root, which reads every folder: the mention fails.
            assert_eq!(found.len(), 1, "{found:?}");
            return;
        }
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("templates/grid/private: can't be read ("),
            "{found:?}"
        );
    }

    /// `shuyi` embeds the default template and the pack whole, build output
    /// and nested checkouts included, so the guard reads them whole; a
    /// crate's build output is no source, and is skipped.
    #[test]
    fn an_embedded_folder_is_read_whole() {
        let found = errors(
            "embedded",
            &[
                ("templates/shuyi-default/target/notes.md", "shuyi-crew\n"),
                ("skills/a/node_modules/x.md", "Run shuyi-crew.\n"),
                ("templates/shuyi-default/vendored/.git/HEAD", "x\n"),
                (
                    "templates/shuyi-default/vendored/README.md",
                    "Shuyi Studio\n",
                ),
                ("crates/cli/target/debug/build.log", "shuyi-crew\n"),
            ],
        );
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(
            found[0].starts_with("templates/shuyi-default/target/notes.md:1: "),
            "{found:?}"
        );
        assert!(
            found[1].starts_with("templates/shuyi-default/vendored/README.md:1: "),
            "{found:?}"
        );
        assert!(
            found[2].starts_with("skills/a/node_modules/x.md:1: "),
            "{found:?}"
        );
    }

    /// What `shuyi-embed` leaves out ships nothing: a link to nothing and
    /// a FIFO in an embedded folder pass, and the FIFO is never opened.
    #[cfg(unix)]
    #[test]
    fn a_dangling_link_or_a_fifo_ships_nothing_and_passes() {
        let tree = Tree::new("special", &[("templates/shuyi-default/README.md", "x\n")]);
        let folder = tree.0.join("templates/shuyi-default");
        std::os::unix::fs::symlink("gone", folder.join("dangling")).unwrap();
        let made = std::process::Command::new("mkfifo")
            .arg(folder.join("notify"))
            .status();
        assert!(made.is_ok_and(|s| s.success()), "mkfifo");
        assert_eq!(run(&tree.0), Vec::<String>::new());
    }

    /// A manifest the workspace's members don't hold is none of the
    /// engine's: one that can't be read there stops nothing.
    #[test]
    fn only_a_members_manifest_must_be_readable() {
        assert!(in_workspace("Cargo.toml"));
        assert!(in_workspace("crates/xtask/Cargo.toml"));
        assert!(in_workspace("templates/shuyi-default/Cargo.toml"));
        assert!(!in_workspace("research/ecs/Cargo.toml"));
        assert!(!in_workspace("scratch/Cargo.toml"));
    }

    #[test]
    fn a_missing_root_is_no_error() {
        assert_eq!(
            errors("empty", &[("README.md", "x\n")]),
            Vec::<String>::new()
        );
    }

    /// A hidden file of a template is read; another checkout inside the
    /// tree is not.
    #[test]
    fn a_hidden_template_file_is_read_and_a_nested_checkout_is_not() {
        let found = errors(
            "hidden",
            &[(
                "templates/grid/.claude/settings.json",
                r#"{"hooks": {"Stop": "shuyi-crew check"}}"#,
            )],
        );
        assert_eq!(found.len(), 1, "{found:?}");
        let nested = errors(
            "nested",
            &[
                ("shuyi-crew/.git/HEAD", "ref: refs/heads/main\n"),
                (
                    "shuyi-crew/Cargo.toml",
                    "[package]\nname = \"shuyi-crew\"\n",
                ),
            ],
        );
        assert_eq!(nested, Vec::<String>::new());
    }

    #[test]
    fn the_pack_and_a_paragraph_are_read_too() {
        let text = "# A skill\n\nThen run\n`shuyi-crew status`.\n";
        let found = errors("pack", &[("skills/shuyi-x/SKILL.md", text)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with("skills/shuyi-x/SKILL.md:3: "),
            "{found:?}"
        );
    }

    #[test]
    fn adr_0187s_crate_or_package_fails() {
        let found = errors(
            "work",
            &[(
                "crates/work/Cargo.toml",
                "[package]\nname = \"shuyi-work\"\n",
            )],
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[0].starts_with("crates/work: "), "{found:?}");
        assert!(
            found[1].starts_with("crates/work/Cargo.toml:2: "),
            "{found:?}"
        );
        // A shipped crate's manifest both names it and depends on it.
        let dependency = "[dependencies]\nshuyi-crew-plan = { git = \"x\" }\n";
        let found = errors("dep", &[("crates/a/Cargo.toml", dependency)]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found[1].contains("`shuyi-crew-plan`"), "{found:?}");
    }

    /// `xtask`'s manifest alone pins Shuyi Crew, a release required
    /// exactly; another crate's or the root's fails (ADR-0214 §3, 3775).
    #[test]
    fn the_engines_lock_holds_no_package_of_shuyi_crew() {
        let package = |name: &str| format!("[[package]]\nname = \"{name}\"\nversion = \"0.2.0\"\n");
        let lock = |names: &[&str]| names.iter().map(|n| package(n)).collect::<String>();
        let ours = lock(&["serde", "shuyi-core"]);
        assert_eq!(
            errors("lock", &[("Cargo.lock", &ours)]),
            Vec::<String>::new()
        );
        let theirs = lock(&["serde", "shuyi-crew", "shuyi-crew-plan"]);
        let found = errors("lock", &[("Cargo.lock", &theirs)]);
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].starts_with("Cargo.lock: holds `shuyi-crew`"),
            "{found:?}"
        );
        assert!(found[1].contains("tools/crew/Cargo.toml"), "{found:?}");
        // The pin's own lock holds them.
        assert_eq!(
            errors("lock", &[("tools/crew/Cargo.lock", &theirs)]),
            Vec::<String>::new()
        );
        let broken = errors("lock", &[("Cargo.lock", "[[package")]);
        assert!(broken[0].starts_with("Cargo.lock: "), "{broken:?}");
        // A lock that is there and can't be read (here, a folder) fails.
        let unread = errors("lock", &[("Cargo.lock/x", "")]);
        assert_eq!(unread.len(), 1, "{unread:?}");
        assert!(unread[0].starts_with("Cargo.lock: "), "{unread:?}");
    }

    #[test]
    fn only_xtasks_manifest_depends_on_them_by_a_release() {
        let pinned = "[dependencies]\nshuyi-crew = { version = \"=0.1.0\", default-features = false }\nshuyi-crew-plan = \"=0.1.0\"\n\n[package.metadata.cargo-machete]\nignored = [\"shuyi-crew\"]\n";
        let found = errors("pin", &[("tools/crew/Cargo.toml", pinned)]);
        assert_eq!(found, Vec::<String>::new());
        // A shipped crate's manifest fails as well: `adr_0187s_crate_or_package_fails`.
        for manifest in ["Cargo.toml", "examples/x/Cargo.toml"] {
            let found = errors("pin", &[(manifest, pinned)]);
            // Its two dependencies and the machete line.
            assert_eq!(found.len(), 3, "{manifest}: {found:?}");
            assert!(
                found[0].starts_with(&format!("{manifest}:2: names the package `shuyi-crew`")),
                "{found:?}"
            );
            assert!(found[0].contains("only tools/crew/Cargo.toml"), "{found:?}");
        }
        // In xtask's manifest, a requirement that isn't one exact release.
        for dependency in [
            "shuyi-crew = \"0.1\"",
            "shuyi-crew = { git = \"https://github.com/ibasho-corp/shuyi-crew\" }",
        ] {
            let manifest = format!("[dependencies]\n{dependency}\n");
            let found = errors("pin", &[("tools/crew/Cargo.toml", &manifest)]);
            assert_eq!(found.len(), 1, "{dependency}: {found:?}");
            assert!(
                found[0].starts_with("tools/crew/Cargo.toml: [dependencies] `shuyi-crew`: "),
                "{found:?}"
            );
        }
        // ADR-0187's package stays out of xtask's manifest too.
        let work = "[dependencies]\nshuyi-work = \"0.1\"\n";
        let found = errors("pin", &[("tools/crew/Cargo.toml", work)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("ADR-0210"), "{found:?}");
    }

    #[test]
    fn blocks_are_list_items_paragraphs_and_fences() {
        let text =
            "Para one\nstill one.\n\n- item\n  more\n- next\n\n```sh\nx\n```\n10. ten\n## H\nafter";
        let found: Vec<String> = blocks(text).into_iter().map(|(_, b)| b).collect();
        assert_eq!(
            found,
            [
                "Para one still one.",
                "item more",
                "next",
                "x",
                "ten",
                "## H",
                "after"
            ]
        );
    }

    /// A command in a fenced block under an optional list item is part of
    /// that item; a heading ends the block before it.
    #[test]
    fn a_fence_belongs_to_its_item_and_a_heading_ends_a_block() {
        let fenced = "If Shuyi Crew is installed, run:\n\n   ```sh\n   shuyi-crew status\n   ```";
        assert_eq!(skill("fenced", fenced), Vec::<String>::new());
        let apart =
            "# A skill\n\n1. If Shuyi Crew is installed, run:\n\n```sh\nshuyi-crew status\n```\n";
        let found = errors("apart", &[("skills/a/SKILL.md", apart)]);
        assert_eq!(found.len(), 1, "{found:?}");
        let heading = "# A skill\n\nIf Shuyi Crew is installed, report its version.\n\
                       ## Required checks\nRun `shuyi-crew status` before starting.\n";
        let found = errors("heading", &[("skills/a/SKILL.md", heading)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with("skills/a/SKILL.md:5: "), "{found:?}");
    }
}

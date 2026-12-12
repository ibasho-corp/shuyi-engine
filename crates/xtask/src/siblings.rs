//! `cargo xtask check-siblings` (ticket 3756, ADR-0210): the engine never
//! waits on Shuyi Crew or Shuyi Studio. Dependencies point from them to the
//! engine's commands, never back, so this fails when:
//!
//! - a gate, a CI workflow, a git hook or a tracked harness setting names
//!   them ([`NO_MENTION`], and the `hooks` of [`CLAUDE_SETTINGS`]);
//! - a skill names them in a sentence that doesn't open with the condition
//!   for each one it names ("If Shuyi Crew is installed,"), or that goes on
//!   to what to do without them ([`OPTIONAL_ONLY`]): no required skill step
//!   runs them;
//! - the workspace holds ADR-0187's in-engine plan: a `crates/work` folder,
//!   or a package or dependency named in [`NO_PACKAGE`].
//!
//! `cargo xtask gates --fast` runs it, so the pre-push hook and CI's
//! `tickets` job both do.

use std::fs;
use std::path::{Path, PathBuf};

/// Files and folders that may never name them: each runs on every change of
/// the engine, so a mention there makes the engine wait on them.
const NO_MENTION: &[(&str, &str)] = &[
    (".github/workflows", "a CI job runs on every PR"),
    (
        "scripts",
        "git's hooks, the workflows and the gates run these scripts",
    ),
    (".github/actions", "the workflows run these actions"),
    (
        "crates/xtask/src/gates.rs",
        "the gates are the engine's review",
    ),
    (".mcp.json", "every Claude Code session starts its servers"),
    (
        ".codex/config.toml",
        "every Codex session reads its servers and hooks",
    ),
];

/// Claude Code's tracked settings: only its `hooks` object is read, as an
/// `enabledPlugins` or `extraKnownMarketplaces` entry is each user's
/// choice to enable, and the mod fails open (3757).
const CLAUDE_SETTINGS: &str = ".claude/settings.json";

/// The skills' folders: a step there is one every session follows.
const SKILLS: &[&str] = &[".claude/skills", "skills"];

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

/// The packages of ADR-0187's in-engine plan, and Shuyi Crew's own, which
/// no `Cargo.toml` of the workspace names (no Cargo edge to them).
const NO_PACKAGE: &[&str] = &["shuyi-work", "shuyi-crew", "shuyi-crew-plan"];

/// ADR-0187's crate, which stays out of the engine.
const NO_FOLDER: &str = "crates/work";

/// Folders the walk never enters: build output, git's, and other worktrees.
const SKIPPED: &[&str] = &["target", "node_modules"];

/// Runs every check under `root`; empty means the engine names them nowhere
/// it would wait on them.
pub fn run(root: &Path) -> Vec<String> {
    let mut errors = Vec::new();
    for (path, why) in NO_MENTION {
        for file in files_under(&root.join(path), true) {
            let text = fs::read_to_string(&file).unwrap_or_default();
            for (line, _) in lines_naming(&text) {
                errors.push(format!(
                    "{}:{line}: names Shuyi Crew or Shuyi Studio, and {why}: the engine never \
                     waits on them (ADR-0210)",
                    shown(root, &file)
                ));
            }
        }
    }
    errors.extend(check_settings(root));
    for folder in SKILLS {
        for file in files_under(&root.join(folder), true) {
            let text = fs::read_to_string(&file).unwrap_or_default();
            for (line, why) in check_skill(&text) {
                errors.push(format!("{}:{line}: {why}", shown(root, &file)));
            }
        }
    }
    if root.join(NO_FOLDER).exists() {
        errors.push(format!(
            "{NO_FOLDER}: ADR-0187's crate is Shuyi Crew's, in its own repository (ADR-0210)"
        ));
    }
    for file in files_under(root, false)
        .into_iter()
        .filter(|f| f.file_name().is_some_and(|n| n == "Cargo.toml"))
    {
        let text = fs::read_to_string(&file).unwrap_or_default();
        for (i, line) in text.lines().enumerate() {
            for name in NO_PACKAGE.iter().filter(|n| has_word(line, n)) {
                errors.push(format!(
                    "{}:{}: names the package `{name}`: the engine has no Cargo edge to Shuyi \
                     Crew, and builds none of it (ADR-0210)",
                    shown(root, &file),
                    i + 1
                ));
            }
        }
    }
    errors
}

/// The `hooks` object of [`CLAUDE_SETTINGS`], which a session runs on its
/// own.
fn check_settings(root: &Path) -> Vec<String> {
    let Ok(text) = fs::read_to_string(root.join(CLAUDE_SETTINGS)) else {
        return Vec::new();
    };
    let settings: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return vec![format!("{CLAUDE_SETTINGS}: {e}")],
    };
    let hooks = settings.get("hooks").map_or_default(ToString::to_string);
    if lines_naming(&hooks).is_empty() {
        Vec::new()
    } else {
        vec![format!(
            "{CLAUDE_SETTINGS}: a hook names Shuyi Crew or Shuyi Studio, and every session runs \
             it: the engine never waits on them; enabling the plugin is each user's choice \
             (ADR-0210)"
        )]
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
                "names Shuyi Crew or Shuyi Studio in a sentence every session follows: open \
                 it with \"{opening}\" (ADR-0210)"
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
         step required: keep only the opening and what to do with them (ADR-0210)"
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

/// Every file under `path` (or `path` itself), skipping [`SKIPPED`] and
/// another checkout inside it (a folder with its own `.git`: a clone of
/// Shuyi Crew beside the engine's files is not the engine's), and hidden
/// folders unless `hidden`. Under a root the guard names (`hidden`), a
/// hidden action or script still runs, and a link to a folder (a hooks
/// folder that points elsewhere) is followed, each folder read once, so a
/// link to its own parent ends; elsewhere links to folders are not followed.
fn files_under(path: &Path, hidden: bool) -> Vec<PathBuf> {
    walk(path, hidden, &mut std::collections::HashSet::new())
}

fn walk(path: &Path, hidden: bool, seen: &mut std::collections::HashSet<PathBuf>) -> Vec<PathBuf> {
    if path.is_file() {
        return vec![path.to_path_buf()];
    }
    let mut files = Vec::new();
    if !seen.insert(fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf())) {
        return files;
    }
    let Ok(entries) = fs::read_dir(path) else {
        return files;
    };
    let mut entries: Vec<_> = entries
        .flatten()
        .filter_map(|e| Some((e.path(), e.file_type().ok()?)))
        .collect();
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    for (entry, kind) in entries {
        let name = entry.file_name().and_then(|n| n.to_str()).unwrap_or("");
        let linked = kind.is_symlink() && entry.is_dir();
        if linked && !hidden {
            continue;
        }
        if kind.is_dir() || linked {
            let skip = SKIPPED.contains(&name)
                || name == ".git"
                || (!hidden && name.starts_with('.'))
                || entry.join(".git").exists();
            if !skip {
                files.extend(walk(&entry, hidden, seen));
            }
        } else {
            files.push(entry);
        }
    }
    files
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
        fn new(name: &str, files: &[(&str, &str)]) -> Self {
            let root =
                std::env::temp_dir().join(format!("shuyi-siblings-{name}-{}", std::process::id()));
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

    fn errors(name: &str, files: &[(&str, &str)]) -> Vec<String> {
        run(&Tree::new(name, files).0)
    }

    fn skill(name: &str, step: &str) -> Vec<String> {
        let text = format!("# A skill\n\nSome text.\n\n1. A step.\n2. {step}\n3. Another.\n");
        errors(name, &[(".claude/skills/a/SKILL.md", &text)])
    }

    #[test]
    fn this_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }

    #[test]
    fn a_workflow_or_a_git_hook_naming_them_fails() {
        let found = errors(
            "ci",
            &[
                (
                    ".github/workflows/ci.yml",
                    "jobs:\n  run: shuyi-crew status\n",
                ),
                (
                    "scripts/git-hooks/pre-push",
                    "#!/bin/sh\nshuyi-studio check\n",
                ),
            ],
        );
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(
            found[0].starts_with(".github/workflows/ci.yml:2: "),
            "{found:?}"
        );
        assert!(
            found[1].starts_with("scripts/git-hooks/pre-push:2: "),
            "{found:?}"
        );
    }

    #[test]
    fn a_claude_hook_naming_them_fails_and_an_enabled_plugin_passes() {
        let hook = r#"{"hooks": {"PreToolUse": [{"hooks": [{"command": "shuyi-crew claim"}]}]}}"#;
        let found = errors("hook", &[(CLAUDE_SETTINGS, hook)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("a hook names"), "{found:?}");
        let plugin = r#"{"enabledPlugins": {"shuyi-studio@shuyi-crew": true},
            "extraKnownMarketplaces": {"shuyi-crew": {}}, "hooks": {}}"#;
        assert_eq!(
            errors("plugin", &[(CLAUDE_SETTINGS, plugin)]),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_required_skill_step_fails() {
        for (name, step) in [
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
        ] {
            let found = skill(name, step);
            assert_eq!(found.len(), 1, "{step}: {found:?}");
            assert!(
                found[0].starts_with(".claude/skills/a/SKILL.md:6: "),
                "{found:?}"
            );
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
    /// parent ends, and a hooks folder that points elsewhere is read.
    #[cfg(unix)]
    #[test]
    fn a_linked_folder_is_read_once() {
        let tree = Tree::new("link", &[("scripts/a.sh", "echo\n")]);
        std::os::unix::fs::symlink(".", tree.0.join("scripts/.a")).unwrap();
        assert_eq!(run(&tree.0), Vec::<String>::new());
        let tree = Tree::new("alias", &[("tools/hooks/pre-push", "shuyi-crew status\n")]);
        fs::create_dir_all(tree.0.join("scripts")).unwrap();
        std::os::unix::fs::symlink("../tools/hooks", tree.0.join("scripts/git-hooks")).unwrap();
        let found = run(&tree.0);
        assert_eq!(found.len(), 1, "{found:?}");
    }

    /// A hidden action is read; another checkout inside the tree is not.
    #[test]
    fn a_hidden_action_is_read_and_a_nested_checkout_is_not() {
        let found = errors(
            "hidden",
            &[(
                ".github/actions/.prepare/action.yml",
                "run: shuyi-crew status\n",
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
    fn an_action_or_a_script_naming_them_fails() {
        let found = errors(
            "scripts",
            &[
                (
                    ".github/actions/a/action.yml",
                    "runs:\n  using: shuyi-crew\n",
                ),
                ("scripts/pr-title.sh", "shuyi-studio x\n"),
            ],
        );
        assert_eq!(found.len(), 2, "{found:?}");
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
        let dependency = "[dependencies]\nshuyi-crew-plan = { git = \"x\" }\n";
        let found = errors("dep", &[("crates/a/Cargo.toml", dependency)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("`shuyi-crew-plan`"), "{found:?}");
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
        let found = errors("apart", &[(".claude/skills/a/SKILL.md", apart)]);
        assert_eq!(found.len(), 1, "{found:?}");
        let heading = "# A skill\n\nIf Shuyi Crew is installed, report its version.\n\
                       ## Required checks\nRun `shuyi-crew status` before starting.\n";
        let found = errors("heading", &[(".claude/skills/a/SKILL.md", heading)]);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].starts_with(".claude/skills/a/SKILL.md:5: "),
            "{found:?}"
        );
    }
}

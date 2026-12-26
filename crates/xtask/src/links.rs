//! `cargo xtask check-links`: every relative link in the repository's
//! Markdown points at a file or folder that exists, and so does every
//! path under `docs/` a Rust comment under `crates/` or `examples/` names in
//! backticks. Links to the web are not fetched (no network); a link's
//! `#anchor` is not checked. The links of the ADR index's table are the
//! bot's ([`adr_index::block_lines`]), and so are an ADR's changed-by
//! block's ([`adrs::BEGIN`]).
//!
//! It also reads the rustdoc (`//!` and `///`) of every crate's source but
//! `xtask`'s and the tests', for the words that name this repository's
//! process ([`process_words`]): the docs map's rule 4 keeps them out of
//! what people making games read.

use std::fs;
use std::path::{Component, Path, PathBuf};

use pulldown_cmark::{Event, Parser, Tag};

use crate::adr_index;
use crate::adrs;
use crate::generated;
use crate::ids::ADR_INDEX;

/// Folders never searched for Markdown, by name.
pub(crate) const SKIPPED_DIRS: &[&str] = &[".git", "target", "node_modules", "dist"];
/// Folders never searched for Markdown, by path from the root: the app's
/// worktrees are other checkouts of this repository, a local build of the
/// site holds the twins `cargo xtask llms` writes, and the fixture site of
/// its tests holds Zola's `@/` links and links broken on purpose.
const SKIPPED_PATHS: &[&str] = &[
    ".claude/worktrees",
    "site/public",
    "crates/xtask/tests/fixtures/llms",
];

/// Checks every `*.md` file under `repo_root` and returns every broken link
/// (empty means clean).
pub fn run(repo_root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = markdown_files(repo_root, repo_root, &mut files) {
        errors.push(format!("{}: {e}", repo_root.display()));
    }
    files.sort();
    for file in files {
        let display = display_path(repo_root, &file);
        match fs::read_to_string(&file) {
            Ok(text) => {
                let mut generated: Vec<_> = (display == ADR_INDEX)
                    .then(|| adr_index::block_lines(&text))
                    .flatten()
                    .into_iter()
                    .collect();
                // An ADR's changed-by block is the bot's too (ticket 3516).
                generated.extend(generated::block_lines(&text, adrs::BEGIN, adrs::END));
                for (line, dest) in relative_links(&text) {
                    if generated.iter().any(|lines| lines.contains(&line)) {
                        continue;
                    }
                    if !link_exists(repo_root, &file, &dest) {
                        errors.push(format!("{display}:{line}: broken link `{dest}`"));
                    }
                }
            }
            Err(e) => errors.push(format!("{display}: {e}")),
        }
    }
    errors.extend(comment_errors(repo_root));
    errors.extend(process_errors(repo_root));
    errors
}

/// Every word of [`process_words`] in the rustdoc of a crate's source
/// (`crates/*/src`), but `crates/xtask/`'s (its docs are about tickets by
/// design) and tests' (`tests.rs`, `*_tests.rs` and `tests/` folders).
fn process_errors(repo_root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    let Ok(crates) = fs::read_dir(repo_root.join("crates")) else {
        return errors;
    };
    for entry in crates.filter_map(Result::ok) {
        let src = entry.path().join("src");
        if entry.file_name() == "xtask" || !src.is_dir() {
            continue;
        }
        if let Err(e) = files_with_extension(repo_root, &src, "rs", &mut files) {
            errors.push(format!("{}: {e}", src.display()));
        }
    }
    files.sort();
    for file in files {
        let display = display_path(repo_root, &file);
        let is_test = display.split('/').any(|part| part == "tests")
            || file
                .file_name()
                .is_some_and(|n| n == "tests.rs" || n.to_string_lossy().ends_with("_tests.rs"));
        if is_test {
            continue;
        }
        match fs::read_to_string(&file) {
            Ok(text) => {
                for (line, word) in process_words(&text) {
                    errors.push(format!(
                        "{display}:{line}: rustdoc names this repository's process (`{word}`): docs/README.md rule 4"
                    ));
                }
            }
            Err(e) => errors.push(format!("{display}: {e}")),
        }
    }
    errors
}

/// The words of a Rust text's doc lines (`//!` and `///`, not `//` or
/// `////`) that name this repository's process, with their lines: `ticket
/// NNNN` and `tickets NNNN` (four digits), `game ticket`, `game#`,
/// `engine#`, `crew#`, `game ADR`, the word `Nick` and `AGENTS.md`. Each starts a
/// word; a match inside an earlier one (the `ticket 0923` of `game ticket
/// 0923`) isn't counted again.
///
/// A word split across two doc lines, one right after the other, is read
/// too: the first line's last word and the second's text, joined by one
/// space (`ticket` and `2234` read as `ticket 2234`), with the first
/// line's number.
pub(crate) fn process_words(text: &str) -> Vec<(usize, String)> {
    let mut words = Vec::new();
    let mut previous: Option<(usize, &str)> = None;
    for (i, line) in text.lines().enumerate() {
        let trimmed = line.trim_start();
        let doc = trimmed
            .strip_prefix("//!")
            .or_else(|| trimmed.strip_prefix("///").filter(|d| !d.starts_with('/')));
        let Some(doc) = doc else {
            previous = None;
            continue;
        };
        if let Some((before, prev)) = previous.filter(|(before, _)| before + 1 == i) {
            let tail = prev
                .rsplit(char::is_whitespace)
                .find(|w| !w.is_empty())
                .unwrap_or("");
            let head = doc.trim_start();
            if !tail.is_empty() && !head.is_empty() {
                let joined = format!("{tail} {head}");
                for (at, word) in process_matches(&joined) {
                    if at < tail.len() && at + word.len() > tail.len() + 1 {
                        words.push((before + 1, word.to_string()));
                    }
                }
            }
        }
        for (_, word) in process_matches(doc) {
            words.push((i + 1, word.to_string()));
        }
        previous = Some((i, doc));
    }
    words.sort_by_key(|(line, _)| *line);
    words
}

/// The words of [`process_words`] in one piece of doc text, with where
/// each starts.
fn process_matches(doc: &str) -> Vec<(usize, &str)> {
    const PLAIN: &[&str] = &[
        "game ticket",
        "game#",
        "engine#",
        "crew#",
        "game ADR",
        "AGENTS.md",
    ];
    let mut found_words = Vec::new();
    let mut at = 0;
    while at < doc.len() {
        let rest = &doc[at..];
        let starts_word = !doc[..at]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_alphanumeric() || c == '_');
        let found = if starts_word {
            PLAIN
                .iter()
                .find(|w| rest.starts_with(**w))
                .map(|w| w.len())
                .or_else(|| ticket_number_len(rest))
                .or_else(|| {
                    let after = rest.strip_prefix("Nick")?;
                    (!after
                        .chars()
                        .next()
                        .is_some_and(|c| c.is_alphanumeric() || c == '_'))
                    .then_some(4)
                })
        } else {
            None
        };
        if let Some(len) = found {
            found_words.push((at, &rest[..len]));
            at += len;
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    found_words
}

/// The length of `ticket NNNN` or `tickets NNNN` at the start of `text`.
fn ticket_number_len(text: &str) -> Option<usize> {
    let after = text
        .strip_prefix("tickets ")
        .or_else(|| text.strip_prefix("ticket "))?;
    let digits = after.get(..4)?;
    digits
        .bytes()
        .all(|b| b.is_ascii_digit())
        .then_some(text.len() - after.len() + 4)
}

/// The folders whose Rust files' comments are read for path under `docs/`s.
const RUST_DIRS: &[&str] = &["crates", "examples"];

/// Every path under `docs/` a comment of a `*.rs` file under [`RUST_DIRS`]
/// names that doesn't exist from the repository's root.
fn comment_errors(repo_root: &Path) -> Vec<String> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    for dir in RUST_DIRS {
        let dir = repo_root.join(dir);
        if dir.is_dir()
            && let Err(e) = files_with_extension(repo_root, &dir, "rs", &mut files)
        {
            errors.push(format!("{}: {e}", dir.display()));
        }
    }
    files.sort();
    for file in files {
        let display = display_path(repo_root, &file);
        match fs::read_to_string(&file) {
            Ok(text) => {
                for (line, path) in comment_paths(&text) {
                    if !link_exists(repo_root, &file, &format!("/{path}")) {
                        errors.push(format!("{display}:{line}: no such file `{path}`"));
                    }
                }
            }
            Err(e) => errors.push(format!("{display}: {e}")),
        }
    }
    errors
}

pub(crate) fn display_path(root: &Path, file: &Path) -> String {
    file.strip_prefix(root)
        .unwrap_or(file)
        .to_string_lossy()
        .replace('\\', "/")
}

/// Whether the folder `dir` is one never searched: by its name
/// ([`SKIPPED_DIRS`]) or its path from `root` ([`SKIPPED_PATHS`]).
pub(crate) fn is_skipped_dir(root: &Path, dir: &Path) -> bool {
    dir.file_name()
        .is_some_and(|name| SKIPPED_DIRS.iter().any(|d| name == *d))
        || SKIPPED_PATHS.iter().any(|p| display_path(root, dir) == *p)
}

pub(crate) fn markdown_files(
    root: &Path,
    dir: &Path,
    out: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    files_with_extension(root, dir, "md", out)
}

/// Every file under `dir` whose extension is `ext`, but in the folders
/// [`is_skipped_dir`] skips.
fn files_with_extension(
    root: &Path,
    dir: &Path,
    ext: &str,
    out: &mut Vec<PathBuf>,
) -> std::io::Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() {
            if !is_skipped_dir(root, &path) {
                files_with_extension(root, &path, ext, out)?;
            }
        } else if path.extension().is_some_and(|e| e == ext) {
            out.push(path);
        }
    }
    Ok(())
}

/// The path under `docs/`s the comments of a Rust text name, with their lines:
/// on each line whose text after the indent starts with `//` (so `//`,
/// `///` and `//!`), every span in backticks that starts with `docs/`,
/// with a `#anchor` and a trailing `.` or `,` cut off. A span with a `*`
/// in it is a glob and is left out, and so is a span its line doesn't
/// close.
pub(crate) fn comment_paths(text: &str) -> Vec<(usize, String)> {
    let mut paths = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let Some(comment) = line.trim_start().strip_prefix("//") else {
            continue;
        };
        let pieces: Vec<&str> = comment.split('`').collect();
        // The odd pieces are in backticks; the last one, if odd, isn't
        // closed on this line.
        for span in pieces
            .iter()
            .skip(1)
            .step_by(2)
            .take((pieces.len() - 1) / 2)
        {
            if !span.starts_with("docs/") || span.contains('*') {
                continue;
            }
            let path = span.split('#').next().unwrap_or(span);
            paths.push((i + 1, path.trim_end_matches(['.', ',']).to_string()));
        }
    }
    paths
}

/// The relative links and images of a Markdown text, with the line each one
/// starts on. Links in code are not links; web links, `mailto:`, links to
/// an anchor in the same file and the website's links to its own pages
/// (`@/…`, which `zola check` reads, ADR-0048) are left out.
pub(crate) fn relative_links(text: &str) -> Vec<(usize, String)> {
    let mut links = Vec::new();
    for (event, range) in Parser::new(text).into_offset_iter() {
        let Event::Start(Tag::Link { dest_url: dest, .. } | Tag::Image { dest_url: dest, .. }) =
            event
        else {
            continue;
        };
        if is_relative(&dest) {
            let line = text[..range.start].matches('\n').count() + 1;
            links.push((line, dest.to_string()));
        }
    }
    links
}

fn is_relative(dest: &str) -> bool {
    !(dest.is_empty()
        || dest.starts_with('#')
        || dest.starts_with("@/")
        || dest.contains("://")
        || dest.starts_with("mailto:"))
}

/// Whether `dest`, a link in `from`, names an existing file or folder. A
/// link starting with `/` is from the repository's root. The match is exact,
/// letter case included, as on GitHub.
fn link_exists(repo_root: &Path, from: &Path, dest: &str) -> bool {
    let path = dest.split(['#', '?']).next().unwrap_or(dest);
    let path = percent_decode(path);
    let (base, rel) = match path.strip_prefix('/') {
        Some(rel) => (repo_root.to_path_buf(), rel.to_string()),
        None => (
            from.parent().unwrap_or(repo_root).to_path_buf(),
            path.clone(),
        ),
    };
    let mut current = base;
    for component in Path::new(&rel).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if !current.pop() {
                    return false;
                }
            }
            Component::Normal(name) => {
                let Ok(entries) = fs::read_dir(&current) else {
                    return false;
                };
                if !entries
                    .filter_map(Result::ok)
                    .any(|e| e.file_name() == name)
                {
                    return false;
                }
                current.push(name);
            }
            Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    true
}

/// `%20` and the like, as GitHub reads them in a link; anything else is kept.
pub(crate) fn percent_decode(s: &str) -> String {
    let mut out = Vec::with_capacity(s.len());
    // Every step takes at least one byte off `rest`, so the loop ends
    // whatever a mutant does to it.
    let mut rest = s.as_bytes();
    while let Some((&first, tail)) = rest.split_first() {
        let hex = tail
            .get(..2)
            .and_then(|h| std::str::from_utf8(h).ok())
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        if let (b'%', Some(byte)) = (first, hex) {
            out.push(byte);
            rest = &tail[2..];
        } else {
            out.push(first);
            rest = tail;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_repo(unique: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-check-links-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs/adr")).unwrap();
        fs::write(root.join("README.md"), "# Readme\n").unwrap();
        fs::write(root.join("docs/adr/0001-a b.md"), "# A\n").unwrap();
        root
    }

    #[test]
    fn finds_links_and_images_with_their_lines() {
        let text =
            "# T\n\nSee [a](a.md) and\n![pic](img/p.png).\n\n[ref]: docs/x.md\n\nUse [r][ref].\n";
        assert_eq!(
            relative_links(text),
            vec![
                (3, "a.md".to_string()),
                (4, "img/p.png".to_string()),
                (8, "docs/x.md".to_string()),
            ]
        );
    }

    #[test]
    fn skips_web_links_mail_anchors_and_code() {
        let text = "[w](https://example.com) [m](mailto:a@b.c) [h](#top) <https://x.y>\n\n`[c](nope.md)`\n\n```\n[c](nope.md)\n```\n";
        assert!(
            relative_links(text).is_empty(),
            "{:?}",
            relative_links(text)
        );
    }

    #[test]
    fn leaves_zolas_internal_links_to_zola() {
        let text =
            "[News](@/news/_index.md) and [a post](@/news/post.md#top), but [this](at/x.md).\n";
        assert_eq!(relative_links(text), vec![(1, "at/x.md".to_string())]);
    }

    #[test]
    fn resolves_relative_rooted_and_parent_links() {
        let root = temp_repo("resolve");
        let from = root.join("docs/adr/0001-a b.md");
        assert!(link_exists(&root, &from, "../../README.md"));
        assert!(link_exists(&root, &from, "/README.md"));
        assert!(link_exists(&root, &from, "./0001-a%20b.md#context"));
        assert!(link_exists(&root, &from, ".."));
        assert!(!link_exists(&root, &from, "../../MISSING.md"));
        assert!(!link_exists(&root, &from, "0002-b.md"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn letter_case_must_match() {
        let root = temp_repo("case");
        let from = root.join("docs/x.md");
        assert!(link_exists(&root, &from, "../README.md"));
        assert!(!link_exists(&root, &from, "../readme.md"));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn decodes_percent_escapes() {
        assert_eq!(percent_decode("a%20b%2Fc"), "a b/c");
        assert_eq!(percent_decode("100%"), "100%");
        assert_eq!(percent_decode("%zz"), "%zz");
    }

    /// A PR that renames an ADR can't edit the table that still links the
    /// old name; the text around the table is checked as before (ticket
    /// 3592).
    #[test]
    fn run_leaves_the_adr_index_table_to_the_bot() {
        let root = temp_repo("adr-index");
        fs::write(
            root.join(ADR_INDEX),
            format!(
                "# ADRs\n\n[gone](0002-gone.md)\n\n{}\n\n| ADR | Title |\n|---|---|\n\
                 | [0001](0001-a%20b.md) | A |\n| [0002](0002-gone.md) | Gone |\n\n{}\n",
                adr_index::START,
                adr_index::END
            ),
        )
        .unwrap();
        let errors = run(&root);
        assert_eq!(
            errors,
            vec!["docs/adr/README.md:3: broken link `0002-gone.md`".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reports_broken_links_and_skips_worktrees_and_target() {
        let root = temp_repo("run");
        fs::write(
            root.join("docs/guide.md"),
            "# G\n\n[ok](../README.md)\n[bad](nope.md)\n",
        )
        .unwrap();
        for skipped in [".claude/worktrees/w", "target/doc"] {
            fs::create_dir_all(root.join(skipped)).unwrap();
            fs::write(root.join(skipped).join("x.md"), "[bad](nope.md)\n").unwrap();
        }
        let errors = run(&root);
        assert_eq!(
            errors,
            vec!["docs/guide.md:4: broken link `nope.md`".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn comment_paths_reads_every_kind_of_comment() {
        let text = "//! See `docs/a.md`.\n/// And `docs/b.md#part`, then `docs/c/`,\n    // indented `docs/d.md`\nfn f() {}\n";
        assert_eq!(
            comment_paths(text),
            vec![
                (1, "docs/a.md".to_string()),
                (2, "docs/b.md".to_string()),
                (2, "docs/c/".to_string()),
                (3, "docs/d.md".to_string()),
            ]
        );
    }

    #[test]
    fn comment_paths_skips_code_globs_other_paths_and_unclosed_spans() {
        let text = "let s = \"`docs/in-a-string.md`\";\n/// `docs/**/*.md`, `crates/x.rs` and `ticket`\nf(); // `docs/after-code.md`\n/// `docs/wraps\n/// /onto-the-next.md` here\n";
        assert!(comment_paths(text).is_empty(), "{:?}", comment_paths(text));
    }

    #[test]
    fn comment_paths_cuts_a_trailing_comma() {
        assert_eq!(
            comment_paths("/// (`docs/a.md,` and so on)\n"),
            vec![(1, "docs/a.md".to_string())]
        );
    }

    #[test]
    fn run_reports_a_missing_path_in_a_rust_comment() {
        let root = temp_repo("rust");
        fs::create_dir_all(root.join("crates/c/src")).unwrap();
        fs::create_dir_all(root.join("examples/e")).unwrap();
        fs::create_dir_all(root.join("templates/t")).unwrap();
        fs::write(
            root.join("crates/c/src/lib.rs"),
            "//! Fine: `docs/adr/0001-a b.md`.\n\n/// Gone: `docs/design/controls.md`, *Keys*.\npub fn f() {}\n",
        )
        .unwrap();
        fs::write(root.join("examples/e/main.rs"), "// `docs/gone.md`\n").unwrap();
        fs::write(root.join("templates/t/main.rs"), "// `docs/game-only.md`\n").unwrap();
        fs::create_dir_all(root.join("crates/c/target")).unwrap();
        fs::write(root.join("crates/c/target/x.rs"), "// `docs/built.md`\n").unwrap();
        assert_eq!(
            run(&root),
            vec![
                "crates/c/src/lib.rs:3: no such file `docs/design/controls.md`".to_string(),
                "examples/e/main.rs:1: no such file `docs/gone.md`".to_string(),
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn process_words_finds_each_word_in_doc_lines() {
        let text = "//! See ticket 2397 and tickets 1034 and 1035.\n\
                    /// A game ticket 0923, game#12, engine#3, crew#4, game ADR-0048.\n\
                    /// Nick chose it; Nick's too. Read AGENTS.md.\n";
        let words: Vec<(usize, String)> = process_words(text);
        assert_eq!(
            words,
            vec![
                (1, "ticket 2397".to_string()),
                (1, "tickets 1034".to_string()),
                (2, "game ticket".to_string()),
                (2, "game#".to_string()),
                (2, "engine#".to_string()),
                (2, "crew#".to_string()),
                (2, "game ADR".to_string()),
                (3, "Nick".to_string()),
                (3, "Nick".to_string()),
                (3, "AGENTS.md".to_string()),
            ]
        );
    }

    #[test]
    fn process_words_skips_plain_comments_code_and_near_misses() {
        let text = "// ticket 2397, game ADR-0048, Nick\n\
                    //// ticket 2397\n\
                    let s = \"ticket 2397, Nick\";\n\
                    f(); /// ticket 2397\n\
                    /// Nicked, Nicky, aNick, a ticket, ticket 12, subticket 1234, the game's ADR.\n";
        assert!(process_words(text).is_empty(), "{:?}", process_words(text));
    }

    #[test]
    fn process_words_joins_a_word_split_across_two_doc_lines() {
        assert_eq!(
            process_words("/// before ticket\n/// 2234 after\n"),
            vec![(1, "ticket 2234".to_string())]
        );
        assert_eq!(
            process_words("//! the (game\n//! ADR-0019) said\n"),
            vec![(1, "game ADR".to_string())]
        );
        assert_eq!(
            process_words("/// x\n    /// a ticket   \n    ///    2234\n"),
            vec![(2, "ticket 2234".to_string())]
        );
    }

    #[test]
    fn process_words_ends_the_join_at_a_non_doc_line_or_a_near_miss() {
        for text in [
            "/// a ticket\n// 2234\n",
            "/// a ticket\n\n/// 2234\n",
            "/// a ticket\n/// 223x\n",
            "/// a ticket\n//// 2234\n",
            "///\n/// 2234\n",
        ] {
            assert!(
                process_words(text).is_empty(),
                "{text:?}: {:?}",
                process_words(text)
            );
        }
    }

    #[test]
    fn process_words_counts_a_word_on_one_line_once() {
        assert_eq!(
            process_words("/// ticket 2234\n/// more\n"),
            vec![(1, "ticket 2234".to_string())]
        );
        assert_eq!(
            process_words("/// told Nick\n/// more\n"),
            vec![(1, "Nick".to_string())]
        );
    }

    #[test]
    fn run_reports_process_in_rustdoc_and_skips_tests_and_xtask() {
        let root = temp_repo("process");
        let doc = "/// From the game ticket that wrote it.\npub fn f() {}\n";
        for file in [
            "crates/c/src/lib.rs",
            "crates/c/src/tests.rs",
            "crates/c/src/a_tests.rs",
            "crates/c/src/tests/x.rs",
            "crates/c/tests/it.rs",
            "crates/xtask/src/main.rs",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, doc).unwrap();
        }
        fs::write(
            root.join("crates/c/src/plain.rs"),
            "// From the game ticket that wrote it.\npub fn f() {}\n",
        )
        .unwrap();
        assert_eq!(
            run(&root),
            vec![
                "crates/c/src/lib.rs:1: rustdoc names this repository's process (`game ticket`): docs/README.md rule 4"
                    .to_string()
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_repo_links_pass() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = run(repo_root);
        assert!(errors.is_empty(), "broken links: {errors:#?}");
    }
}

//! `cargo xtask check-imports` (ticket 3438, ADR-0161): the code a game is
//! made from or learns from (the template, the examples, the book's
//! snippets and the skill pack's worked examples) names an engine item only
//! through a prelude, or through a deeper path `tools/imports.ron` allows,
//! each with its reason and the files it is allowed in.
//!
//! An agent writes a game from these files and from memory: a path it
//! guesses is a prelude's, and every deeper path it would copy is one the
//! list names and says why. The check reads each `.rs` file's `use` trees
//! and the paths written in its code (`shuyi::app::run_app(…)`), with the
//! lexer `shuyi check-text` reads source with, so a path in a comment or a
//! string is not read. An engine crate is one under `crates/`, by its
//! package's name.
//!
//! The words a game learns from are held to the same rule (ticket 2877):
//! each inline code span and each fenced `rust` block of the book's pages
//! (`site/content/learn/book/`) and the skill pack's (`skills/`) is read as
//! code. A path there passes as it would in code, or when it is a crate's
//! root and one name its prelude re-exports (`shuyi_core::Arena`, once
//! `Arena` is in `shuyi_core::prelude`): prose names an item by its crate
//! as often as by the path a game writes. A deeper path gets no such pass.
//! The prelude's names are read from its own `pub use` lines (not a glob's,
//! nor a domain's like `prelude::grid`) with the same lexer.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd};
use serde::Deserialize;
use shuyi_cli::rust_lines;

/// The list, from the repository's root.
pub const IMPORTS: &str = "tools/imports.ron";
/// The folders whose `.rs` files are read, from the repository's root.
pub const ROOTS: &[&str] = &["templates", "examples", "site/snippets", "skills"];
/// The folders whose `.md` pages are read, from the repository's root.
pub const PAGES: &[&str] = &["site/content/learn/book", "skills"];

/// The names each engine crate's prelude re-exports, by the crate's name
/// as code writes it (`shuyi_core`).
pub type PreludeNames = BTreeMap<String, BTreeSet<String>>;

/// `tools/imports.ron`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    /// The preludes, as paths: a path under one passes.
    pub preludes: Vec<String>,
    /// The deeper paths allowed, each with its reason.
    pub allowed: Vec<Allowed>,
}

/// One deeper path allowed.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Allowed {
    /// The path: it and every path under it pass.
    pub path: String,
    /// The files it is allowed in, each a file or a folder from the
    /// repository's root; every file read, when empty.
    #[serde(default, rename = "in")]
    pub files: Vec<String>,
    /// Why no prelude holds it.
    pub why: String,
}

/// One engine path a file names.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Named {
    /// Its line, from 1.
    pub line: usize,
    /// The path, its segments joined by `::` (a glob ends in `*`).
    pub path: String,
    /// The name a `use … as name` gives it, if one does.
    pub alias: Option<String>,
}

/// Checks the repository at `root` and returns every error (empty means
/// clean).
pub fn run(root: &Path) -> Vec<String> {
    let rules = match fs::read_to_string(root.join(IMPORTS)) {
        Ok(text) => match ron::from_str::<Rules>(&text) {
            Ok(rules) => rules,
            Err(e) => return vec![format!("{IMPORTS}: {e}")],
        },
        Err(e) => return vec![format!("{IMPORTS}: {e}")],
    };
    let dirs = engine_crates(root);
    let crates: BTreeSet<String> = dirs.keys().cloned().collect();
    let mut errors = Vec::new();
    let mut preludes = PreludeNames::new();
    for (name, dir) in &dirs {
        let lib = dir.join("src/lib.rs");
        match fs::read_to_string(&lib) {
            Ok(text) => {
                let names = prelude_names(&text);
                if !names.is_empty() {
                    preludes.insert(name.clone(), names);
                }
            }
            Err(e) if lib.exists() => errors.push(format!("{}: {e}", lib.display())),
            Err(_) => {}
        }
    }
    let mut sources = Vec::new();
    for dir in ROOTS {
        files_of(root, &root.join(dir), "rs", &mut sources);
    }
    for dir in PAGES {
        files_of(root, &root.join(dir), "md", &mut sources);
    }
    let mut files = Vec::new();
    for rel in sources {
        match fs::read_to_string(root.join(&rel)) {
            Ok(text) => files.push((rel, text)),
            Err(e) => errors.push(format!("{rel}: {e}")),
        }
    }
    errors.extend(check(&rules, &crates, &preludes, &files, |rel| {
        root.join(rel).exists()
    }));
    errors
}

/// Whether `rel` is a page, read as Markdown, and not code.
fn is_page(rel: &str) -> bool {
    Path::new(rel).extension().is_some_and(|e| e == "md")
}

/// The errors of `files` (each its path from the root and its text) under
/// `rules`, with `crates` the engine's crates by the name code writes
/// (`shuyi_core`), `preludes` the names each one's prelude re-exports, and
/// `exists` whether a path of an allowed entry's `in` is there. A `.md`
/// file is a page: its code spans and `rust` blocks are read
/// ([`markdown_paths`]), and a crate's root and one name its prelude holds
/// passes there too.
pub fn check(
    rules: &Rules,
    crates: &BTreeSet<String>,
    preludes: &PreludeNames,
    files: &[(String, String)],
    exists: impl Fn(&str) -> bool,
) -> Vec<String> {
    let mut errors = Vec::new();
    for (i, allowed) in rules.allowed.iter().enumerate() {
        if allowed.why.trim().is_empty() {
            errors.push(format!("{IMPORTS}: `{}` says no why", allowed.path));
        }
        if rules.allowed[..i].iter().any(|a| a.path == allowed.path) {
            errors.push(format!("{IMPORTS}: `{}` is listed twice", allowed.path));
        }
        for file in &allowed.files {
            if !exists(file) {
                errors.push(format!(
                    "{IMPORTS}: `{}` is allowed in {file}, which is not there",
                    allowed.path
                ));
            }
        }
    }
    let mut used = vec![false; rules.allowed.len()];
    for (rel, text) in files {
        let page = is_page(rel);
        let named = if page {
            markdown_paths(text, crates)
        } else {
            named_paths(text, crates)
        };
        for named in named {
            if under_any(&named.path, &rules.preludes)
                || (page && root_and_prelude_name(&named.path, preludes))
            {
                continue;
            }
            let found = rules.allowed.iter().position(|a| {
                under(&named.path, &a.path)
                    && (a.files.is_empty() || a.files.iter().any(|f| in_folder(rel, f)))
            });
            match found {
                Some(at) => used[at] = true,
                None => errors.push(format!(
                    "{rel}:{}: `{}` is past the preludes: name it through \
                     `shuyi::prelude` (or its `grid`, `text`, `audio` or `test`), \
                     `shuyi::core::prelude` or `shuyi_cli::prelude`{}, or allow it in \
                     {IMPORTS} with why",
                    named.line,
                    named.path,
                    if page {
                        ", or as a crate and one name its prelude holds (`shuyi_core::Arena`)"
                    } else {
                        ""
                    }
                )),
            }
        }
    }
    for (allowed, used) in rules.allowed.iter().zip(used) {
        if !used {
            errors.push(format!(
                "{IMPORTS}: `{}` allows nothing any file names: take it out",
                allowed.path
            ));
        }
    }
    errors
}

/// Whether `path` is `prefix` or under it, segment by segment.
fn under(path: &str, prefix: &str) -> bool {
    path == prefix
        || path
            .strip_prefix(prefix)
            .is_some_and(|rest| rest.starts_with("::"))
}

fn under_any(path: &str, prefixes: &[String]) -> bool {
    prefixes.iter().any(|p| under(path, p))
}

/// Whether the file `rel` is `folder` or in it.
fn in_folder(rel: &str, folder: &str) -> bool {
    let folder = folder.trim_end_matches('/');
    rel == folder
        || rel
            .strip_prefix(folder)
            .is_some_and(|rest| rest.starts_with('/'))
}

/// Whether `path` is a crate's root and one name its prelude re-exports
/// (`shuyi_core::Arena`): a page's way of naming an item by its crate.
fn root_and_prelude_name(path: &str, preludes: &PreludeNames) -> bool {
    let mut segments = path.split("::");
    match (segments.next(), segments.next(), segments.next()) {
        (Some(krate), Some(name), None) => preludes
            .get(krate)
            .is_some_and(|names| names.contains(name)),
        _ => false,
    }
}

/// The names the `pub mod prelude { … }` at a crate's root `text`
/// re-exports by its own `pub use` lines: each leaf's name as exported (its
/// alias, after `as`). A private `mod prelude` (`shuyi-assets`' stand-in for
/// `std`'s) or one inside another module is no prelude of the crate's. A
/// glob (`pub use shuyi_platform::prelude::*`) adds no name, and neither
/// does a module inside the prelude (`prelude::grid`), whose names are not
/// the crate root's.
pub fn prelude_names(text: &str) -> BTreeSet<String> {
    let toks = tokens(text);
    let mut names = BTreeSet::new();
    let ident = |i: usize, word: &str| matches!(toks.get(i), Some((Tok::Ident(w), _)) if w == word);
    let mut outer = 0_usize;
    let mut start = None;
    for (i, (tok, _)) in toks.iter().enumerate() {
        match tok {
            Tok::Punct('{') => outer += 1,
            Tok::Punct('}') => outer = outer.saturating_sub(1),
            Tok::Ident(word)
                if word == "mod"
                    && outer == 0
                    && i > 0
                    && ident(i - 1, "pub")
                    && ident(i + 1, "prelude")
                    && matches!(toks.get(i + 2), Some((Tok::Punct('{'), _))) =>
            {
                start = Some(i);
                break;
            }
            _ => {}
        }
    }
    let Some(start) = start else {
        return names;
    };
    let mut depth = 0_usize;
    let mut i = start + 2;
    while let Some((tok, _)) = toks.get(i) {
        match tok {
            Tok::Punct('{') => depth += 1,
            Tok::Punct('}') => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            Tok::Ident(word) if word == "use" && depth == 1 && i > 0 && ident(i - 1, "pub") => {
                let mut leaves = Vec::new();
                i = use_tree(&toks, i + 1, &[], &mut leaves);
                names.extend(
                    leaves
                        .into_iter()
                        .filter_map(|leaf| {
                            leaf.alias
                                .or_else(|| leaf.path.rsplit("::").next().map(str::to_owned))
                        })
                        .filter(|name| name != "*"),
                );
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    names
}

/// The engine paths a Markdown page names: each inline code span's, and
/// each fenced `rust` block's (`rust,ignore` and the like too), read as
/// [`named_paths`] reads code, each on its line of the page. Another
/// block (`toml`, `text`, an indented one) is not read.
pub fn markdown_paths(text: &str, crates: &BTreeSet<String>) -> Vec<Named> {
    let starts: Vec<usize> = std::iter::once(0)
        .chain(text.match_indices('\n').map(|(at, _)| at + 1))
        .collect();
    let line_of = |offset: usize| starts.partition_point(|&s| s <= offset);
    let mut found = Vec::new();
    // The `rust` block being read: its text, and each of its lines' line on
    // the page.
    let mut block: Option<(String, Vec<usize>)> = None;
    for (event, range) in Parser::new(text).into_offset_iter() {
        match event {
            Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if is_rust(&info) => {
                block = Some((String::new(), Vec::new()));
            }
            Event::Text(chunk) => {
                if let Some((code, lines)) = &mut block {
                    // A chunk is lines of the page in a row; one that
                    // continues the block's last line adds no line.
                    let first = line_of(range.start);
                    for (k, piece) in chunk.split_inclusive('\n').enumerate() {
                        if k > 0 || code.is_empty() || code.ends_with('\n') {
                            lines.push(first + k);
                        }
                        code.push_str(piece);
                    }
                }
            }
            Event::End(TagEnd::CodeBlock) => {
                if let Some((code, lines)) = block.take() {
                    found.extend(named_paths(&code, crates).into_iter().map(|n| Named {
                        line: lines.get(n.line - 1).copied().unwrap_or(n.line),
                        ..n
                    }));
                }
            }
            Event::Code(span) if block.is_none() => {
                let line = line_of(range.start);
                found.extend(
                    named_paths(&span, crates)
                        .into_iter()
                        .map(|n| Named { line, ..n }),
                );
            }
            _ => {}
        }
    }
    found
}

/// Whether a fenced block's info string says Rust: `rust`, or `rust,…` or
/// `rust …`.
fn is_rust(info: &str) -> bool {
    info.split([',', ' ', '\t'])
        .next()
        .is_some_and(|lang| lang == "rust")
}

/// The engine's crates by the name code writes, each with its folder: each
/// package under `crates/` whose name is `shuyi` or starts `shuyi-`, with
/// `_` for `-`.
fn engine_crates(root: &Path) -> BTreeMap<String, PathBuf> {
    let mut crates = BTreeMap::new();
    let Ok(dirs) = fs::read_dir(root.join("crates")) else {
        return crates;
    };
    for dir in dirs.flatten() {
        let Ok(text) = fs::read_to_string(dir.path().join("Cargo.toml")) else {
            continue;
        };
        let Ok(manifest) = toml::from_str::<toml::Table>(&text) else {
            continue;
        };
        let name = manifest
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(toml::Value::as_str);
        if let Some(name) = name.filter(|n| *n == "shuyi" || n.starts_with("shuyi-")) {
            crates.insert(name.replace('-', "_"), dir.path());
        }
    }
    crates
}

/// Every file under `dir` whose extension is `ext`, as a path from `root`
/// with `/`, sorted; a `target` folder is left out.
fn files_of(root: &Path, dir: &Path, ext: &str, out: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.flatten().map(|e| e.path()).collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                files_of(root, &path, ext, out);
            }
        } else if path.extension().is_some_and(|e| e == ext)
            && let Ok(rel) = path.strip_prefix(root)
        {
            out.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// A token of code.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Tok {
    Ident(String),
    /// `::`.
    Sep,
    Punct(char),
}

/// The tokens of `text`'s code, each with its line from 1: comments and
/// the contents of strings are not code.
fn tokens(text: &str) -> Vec<(Tok, usize)> {
    let mut out = Vec::new();
    for (n, line) in rust_lines::lex(text).iter().enumerate() {
        let chars: Vec<char> = line.code.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if rust_lines::is_ident(c) {
                let start = i;
                while i < chars.len() && rust_lines::is_ident(chars[i]) {
                    i += 1;
                }
                out.push((Tok::Ident(chars[start..i].iter().collect()), n + 1));
                continue;
            }
            if c == ':' && chars.get(i + 1) == Some(&':') {
                out.push((Tok::Sep, n + 1));
                i += 2;
                continue;
            }
            if !c.is_whitespace() {
                out.push((Tok::Punct(c), n + 1));
            }
            i += 1;
        }
    }
    out
}

/// The engine paths `text` names: each leaf of its `use` trees, and each
/// path in its code that starts with an engine crate.
pub fn named_paths(text: &str, crates: &BTreeSet<String>) -> Vec<Named> {
    let toks = tokens(text);
    let mut found = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i].0 {
            Tok::Ident(word) if word == "use" => {
                i = use_tree(&toks, i + 1, &[], &mut found);
            }
            Tok::Ident(word)
                if crates.contains(word)
                    && matches!(toks.get(i + 1), Some((Tok::Sep, _)))
                    && !after_path(&toks, i) =>
            {
                let line = toks[i].1;
                let mut segments = vec![word.clone()];
                i += 1;
                while let (Some((Tok::Sep, _)), Some((Tok::Ident(next), _))) =
                    (toks.get(i), toks.get(i + 1))
                {
                    segments.push(next.clone());
                    i += 2;
                }
                found.push(Named {
                    line,
                    path: segments.join("::"),
                    alias: None,
                });
            }
            _ => i += 1,
        }
    }
    found.retain(|n| {
        let mut segments = n.path.split("::");
        segments.next().is_some_and(|first| crates.contains(first)) && segments.next().is_some()
    });
    found
}

/// Whether the token at `i` follows `<ident>::`, so it is not a path's
/// first segment.
fn after_path(toks: &[(Tok, usize)], i: usize) -> bool {
    i >= 2 && toks[i - 1].0 == Tok::Sep && matches!(toks[i - 2].0, Tok::Ident(_))
}

/// Reads the use tree starting at `i` under `prefix`, pushing each leaf,
/// and returns the index past it (at the `,`, `}` or `;` that ends it).
fn use_tree(toks: &[(Tok, usize)], mut i: usize, prefix: &[String], out: &mut Vec<Named>) -> usize {
    let mut path = prefix.to_vec();
    loop {
        match toks.get(i) {
            Some((Tok::Sep, _)) => i += 1,
            Some((Tok::Ident(word), line)) => {
                if word != "self" {
                    path.push(word.clone());
                }
                i += 1;
                if !matches!(toks.get(i), Some((Tok::Sep, _))) {
                    // `as name`.
                    let alias = match (toks.get(i), toks.get(i + 1)) {
                        (Some((Tok::Ident(w), _)), Some((Tok::Ident(name), _))) if w == "as" => {
                            i += 2;
                            Some(name.clone())
                        }
                        _ => None,
                    };
                    out.push(Named {
                        line: *line,
                        path: path.join("::"),
                        alias,
                    });
                    return i;
                }
            }
            Some((Tok::Punct('*'), line)) => {
                path.push("*".to_owned());
                out.push(Named {
                    line: *line,
                    path: path.join("::"),
                    alias: None,
                });
                return i + 1;
            }
            Some((Tok::Punct('{'), _)) => {
                i += 1;
                loop {
                    match toks.get(i) {
                        Some((Tok::Punct('}'), _)) => return i + 1,
                        Some((Tok::Punct(','), _)) => i += 1,
                        None => return i,
                        Some(_) => {
                            let next = use_tree(toks, i, &path, out);
                            // A tree that read nothing would loop forever.
                            i = if next == i { i + 1 } else { next };
                        }
                    }
                }
            }
            _ => return i,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn crates() -> BTreeSet<String> {
        ["shuyi", "shuyi_core", "shuyi_cli"]
            .map(str::to_owned)
            .into()
    }

    fn paths(text: &str) -> Vec<(usize, String)> {
        named_paths(text, &crates())
            .into_iter()
            .map(|n| (n.line, n.path))
            .collect()
    }

    fn rules(allowed: &[(&str, &[&str])]) -> Rules {
        Rules {
            preludes: [
                "shuyi::prelude",
                "shuyi::core::prelude",
                "shuyi_cli::prelude",
            ]
            .map(str::to_owned)
            .into(),
            allowed: allowed
                .iter()
                .map(|(path, files)| Allowed {
                    path: (*path).to_owned(),
                    files: files.iter().map(|f| (*f).to_owned()).collect(),
                    why: "a reason".to_owned(),
                })
                .collect(),
        }
    }

    /// The core's prelude, as the check reads it: `Arena` among its names.
    fn preludes() -> PreludeNames {
        let core = "pub mod prelude {\n    pub use crate::{Arena, Pos};\n}\n";
        [("shuyi_core".to_owned(), prelude_names(core))].into()
    }

    fn errors(rules: &Rules, files: &[(&str, &str)]) -> Vec<String> {
        let files: Vec<(String, String)> = files
            .iter()
            .map(|(p, t)| ((*p).to_owned(), (*t).to_owned()))
            .collect();
        check(rules, &crates(), &preludes(), &files, |_| true)
    }

    #[test]
    fn a_preludes_names_are_its_own_pub_use_leaves() {
        let text = "pub use x::Outside;\n\
                    /// Docs { with a brace.\n\
                    pub mod prelude {\n    \
                    #[cfg(feature = \"bots\")]\n    \
                    pub use crate::bots::{Bot, play as run};\n    \
                    pub use crate::tick;\n    \
                    pub use shuyi_platform::prelude::*;\n    \
                    use crate::Private;\n    \
                    pub mod grid {\n        pub use crate::grid::Camera;\n    }\n\
                    }\n\
                    pub use y::After;\n";
        let names: Vec<String> = prelude_names(text).into_iter().collect();
        // `play as run` exports `run`.
        assert_eq!(names, ["Bot", "run", "tick"]);
        assert!(prelude_names("pub mod other { pub use a::B; }").is_empty());
        // A private prelude (`shuyi-assets`' stand-in for `std`'s), or one
        // inside another module, is no prelude of the crate's.
        assert!(prelude_names("mod prelude { pub use alloc::vec::Vec; }").is_empty());
        assert!(prelude_names("pub mod a { pub mod prelude { pub use b::C; } }").is_empty());
    }

    #[test]
    fn a_pages_spans_and_rust_blocks_are_read_on_their_lines() {
        let page = "+++\ntitle = \"A\"\n+++\n\n\
                    Keep things in a `shuyi_core::Arena<T>`, and `cargo shuyi` too.\n\n\
                    ```toml\nshuyi_core::NotCode = 1\n```\n\n\
                    - A list:\n\n  ```rust,ignore\n  use shuyi::{\n      prelude::*,\n      \
                    ui::grid::Camera,\n  };\n  // shuyi::ui::Hidden\n  ```\n\n\
                    ```\nshuyi::ui::Untagged\n```\n";
        let named: Vec<(usize, String)> = markdown_paths(page, &crates())
            .into_iter()
            .map(|n| (n.line, n.path))
            .collect();
        assert_eq!(
            named,
            [
                (5, "shuyi_core::Arena".to_owned()),
                (15, "shuyi::prelude::*".to_owned()),
                (16, "shuyi::ui::grid::Camera".to_owned()),
            ]
        );
    }

    #[test]
    fn a_page_passes_a_crate_and_a_prelude_name_and_fails_a_deep_path() {
        // Ticket 2877's three: a deep path no entry allows, a crate's root
        // and a name its prelude holds, and a path under a module of it.
        let page = "# A\n\n\
                    Sort by `shuyi_ui::frame::glyph_buffer::SortKey`.\n\
                    Keep them in `shuyi_core::Arena`, at `shuyi_core::prelude::Pos`.\n\
                    Not `shuyi_core::missing::Arena`, nor `shuyi_core::Missing`.\n";
        let crates: BTreeSet<String> = ["shuyi", "shuyi_core", "shuyi_ui"]
            .map(str::to_owned)
            .into();
        let mut rules = rules(&[]);
        rules.preludes.push("shuyi_core::prelude".to_owned());
        let files = [("site/content/learn/book/a.md".to_owned(), page.to_owned())];
        let errors = check(&rules, &crates, &preludes(), &files, |_| true);
        let lines: Vec<&str> = errors
            .iter()
            .map(|e| e.split(" is past").next().unwrap_or(e))
            .collect();
        assert_eq!(
            lines,
            [
                "site/content/learn/book/a.md:3: `shuyi_ui::frame::glyph_buffer::SortKey`",
                "site/content/learn/book/a.md:5: `shuyi_core::missing::Arena`",
                "site/content/learn/book/a.md:5: `shuyi_core::Missing`",
            ],
            "{errors:?}"
        );
        assert!(
            errors[0].contains("one name its prelude holds"),
            "{errors:?}"
        );
        // The same root and name in code is held to the code's rule.
        let code = [(
            "skills/a/x.rs".to_owned(),
            "use shuyi_core::Arena;".to_owned(),
        )];
        assert_eq!(
            check(&rules, &crates, &preludes(), &code, |_| true).len(),
            1
        );
    }

    #[test]
    fn an_entry_a_page_names_is_used() {
        let page = "Read it with `shuyi::assets::json::Json`.\n";
        let rules = rules(&[("shuyi::assets::json", &[])]);
        assert_eq!(
            errors(&rules, &[("skills/a/SKILL.md", page)]),
            Vec::<String>::new()
        );
    }

    /// Ticket 2877: each item the book and the skills teach, by the path a
    /// game writes, passes the repository's own list in a skill's code.
    #[test]
    fn the_items_taught_since_the_preludes_pass_by_their_paths() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = fs::read_to_string(root.join(IMPORTS)).unwrap_or_else(|e| panic!("{e}"));
        let rules: Rules = ron::from_str(&text).unwrap_or_else(|e| panic!("{e}"));
        let crates: BTreeSet<String> = engine_crates(&root).into_keys().collect();
        for path in [
            "shuyi_core::prelude::Arena",
            "shuyi_core::prelude::Id",
            "shuyi::core::prelude::Arena",
            "shuyi::core::prelude::Id",
            "shuyi::prelude::SortKey",
            "shuyi::prelude::AnimationClip",
            "shuyi::prelude::frame_at",
            "shuyi::prelude::AnimationSet",
            "shuyi::assets::json::Json",
            "shuyi::assets::csv::Csv",
        ] {
            let file = [(
                "skills/shuyi-x/example/a.rs".to_owned(),
                format!("use {path};\n"),
            )];
            let errors = check(&rules, &crates, &PreludeNames::new(), &file, |_| true);
            let past: Vec<&String> = errors.iter().filter(|e| e.contains("past")).collect();
            assert!(past.is_empty(), "{path}: {past:?}");
        }
    }

    #[test]
    fn the_engines_preludes_hold_what_the_pages_name_by_their_crate() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let core = fs::read_to_string(root.join("crates/core/src/lib.rs"))
            .unwrap_or_else(|e| panic!("{e}"));
        let names = prelude_names(&core);
        for name in ["Arena", "Id", "Fx", "TurnRules", "state_hash", "tick"] {
            assert!(names.contains(name), "{name}: {names:?}");
        }
    }

    #[test]
    fn a_use_tree_is_read_to_its_leaves() {
        let text = "use shuyi::{prelude::*, ui::grid::{self, Camera as Cam}};\n\
                    use std::fmt;\nuse shuyi_core::prelude::Pos;";
        assert_eq!(
            paths(text),
            [
                (1, "shuyi::prelude::*".to_owned()),
                (1, "shuyi::ui::grid".to_owned()),
                (1, "shuyi::ui::grid::Camera".to_owned()),
                (3, "shuyi_core::prelude::Pos".to_owned()),
            ]
        );
    }

    #[test]
    fn a_path_in_code_is_read_and_one_in_a_comment_or_a_string_is_not() {
        let text = "fn main() {\n    shuyi::app::run_app(x::shuyi::y);\n    \
                    // shuyi::ui::Hidden\n    let s = \"shuyi::ui::Quoted\";\n    \
                    shuyi::files!(\"f\");\n}";
        assert_eq!(
            paths(text),
            [
                (2, "shuyi::app::run_app".to_owned()),
                (5, "shuyi::files".to_owned()),
            ]
        );
    }

    #[test]
    fn a_game_crate_named_like_the_engine_is_not_the_engine() {
        assert_eq!(paths("use shuyi_gates_rules::Board;\nuse shuyi;"), []);
    }

    #[test]
    fn a_deep_import_with_no_reason_fails_naming_its_file_and_line() {
        let text = "use shuyi::prelude::*;\n\nuse shuyi::ui::frame::glyph_buffer::Sprite;\n";
        let errors = errors(&rules(&[]), &[("examples/a/src/lib.rs", text)]);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with(
                "examples/a/src/lib.rs:3: `shuyi::ui::frame::glyph_buffer::Sprite` is past the preludes"
            ),
            "{errors:?}"
        );
    }

    #[test]
    fn a_prelude_path_passes_and_an_allowed_one_passes_only_where_it_is_allowed() {
        let text = "use shuyi::prelude::grid::Camera;\nuse shuyi_cli::prelude::*;\n\
                    use shuyi::ui::dialogue::TextBox;\n";
        let rules = rules(&[("shuyi::ui::dialogue", &["skills/shuyi-dialogue"])]);
        assert_eq!(
            errors(&rules, &[("skills/shuyi-dialogue/example/talk.rs", text)]),
            Vec::<String>::new()
        );
        let elsewhere = errors(&rules, &[("examples/a/src/lib.rs", text)]);
        assert_eq!(elsewhere.len(), 2, "{elsewhere:?}");
        assert!(
            elsewhere[0].starts_with("examples/a/src/lib.rs:3:"),
            "{elsewhere:?}"
        );
        assert!(elsewhere[1].contains("allows nothing"), "{elsewhere:?}");
    }

    #[test]
    fn a_path_is_under_a_prefix_only_at_a_segment() {
        assert!(under("shuyi::ui::dialogue::TextBox", "shuyi::ui::dialogue"));
        assert!(under("shuyi::ui::dialogue", "shuyi::ui::dialogue"));
        assert!(!under("shuyi::ui::dialogues", "shuyi::ui::dialogue"));
        assert!(in_folder("skills/a/x.rs", "skills/a/"));
        assert!(!in_folder("skills/ab/x.rs", "skills/a"));
    }

    #[test]
    fn the_list_says_why_names_each_path_once_and_names_files_that_are_there() {
        let mut rules = rules(&[("shuyi::app", &["gone.rs"]), ("shuyi::app", &[])]);
        rules.allowed[1].why = " ".to_owned();
        let files = [("a.rs".to_owned(), "use shuyi::app::Window;".to_owned())];
        let errors = check(&rules, &crates(), &preludes(), &files, |f| f != "gone.rs");
        assert!(
            errors.iter().any(|e| e.contains("says no why")),
            "{errors:?}"
        );
        assert!(
            errors.iter().any(|e| e.contains("listed twice")),
            "{errors:?}"
        );
        assert!(errors.iter().any(|e| e.contains("not there")), "{errors:?}");
    }

    #[test]
    fn the_repository_passes() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert_eq!(run(&root), Vec::<String>::new());
    }
}

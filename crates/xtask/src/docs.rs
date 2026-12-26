//! `cargo xtask check-docs`: every Markdown file in the repository has a home
//! in the docs map, `docs/README.md` (ticket 2810). A file is covered by a
//! relative link in the map to the file itself or to a folder that holds it.
//! Links that don't resolve are `check-links`'s to report.
//!
//! It also holds the map's first row: each workspace crate's doc (`//!` in
//! its `src/lib.rs`) names every `pub mod` that isn't `#[doc(hidden)]`
//! ([`crate_docs`], ticket 3533).

use std::fs;
use std::path::{Component, Path};

use crate::links::{display_path, markdown_files, percent_decode, relative_links};

/// The map, from the repository's root.
const MAP: &str = "docs/README.md";
/// Files never checked, by name: a `CLAUDE.md` only points to `AGENTS.md`.
const UNCHECKED_NAMES: &[&str] = &["CLAUDE.md"];
/// Folders never checked, by path from the root: `tickets/` has its own row.
const UNCHECKED_DIRS: &[&str] = &["tickets"];

/// Checks every `*.md` file under `repo_root` against the map and returns
/// every file the map doesn't cover (empty means clean).
pub fn run(repo_root: &Path) -> Vec<String> {
    let map = repo_root.join(MAP);
    let text = match fs::read_to_string(&map) {
        Ok(text) => text,
        Err(e) => return vec![format!("{MAP}: {e} (the docs map; the document skill)")],
    };
    let covered: Vec<Vec<String>> = relative_links(&text)
        .into_iter()
        .filter_map(|(_, dest)| resolve(&dest))
        .collect();

    let mut files = Vec::new();
    let mut errors = Vec::new();
    if let Err(e) = markdown_files(repo_root, repo_root, &mut files) {
        errors.push(format!("{}: {e}", repo_root.display()));
    }
    files.sort();
    for file in files {
        let display = display_path(repo_root, &file);
        let parts: Vec<String> = display.split('/').map(str::to_string).collect();
        if !is_checked(&display, &parts) {
            continue;
        }
        if !covered.iter().any(|link| parts.starts_with(link)) {
            errors.push(format!(
                "{display}: not in the docs map; add a row to {MAP} (the document skill)"
            ));
        }
    }
    errors
}

fn is_checked(display: &str, parts: &[String]) -> bool {
    display != MAP
        && !parts
            .last()
            .is_some_and(|name| UNCHECKED_NAMES.contains(&name.as_str()))
        && !parts
            .first()
            .is_some_and(|dir| UNCHECKED_DIRS.contains(&dir.as_str()))
}

/// The path from the repository's root that `dest`, a link in the map,
/// names, one entry per component; `None` when it climbs above the root.
/// The path is worked out from the text only: whether it exists is
/// `check-links`'s concern.
fn resolve(dest: &str) -> Option<Vec<String>> {
    let path = dest.split(['#', '?']).next().unwrap_or(dest);
    let path = percent_decode(path);
    let (mut parts, rel) = match path.strip_prefix('/') {
        Some(rel) => (Vec::new(), rel.to_string()),
        None => (vec!["docs".to_string()], path),
    };
    for component in Path::new(&rel).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::Normal(name) => parts.push(name.to_string_lossy().into_owned()),
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts)
}

/// Checks that each workspace crate's doc names its public modules, and
/// returns one line per module it misses (empty means clean). The crates
/// are the root `Cargo.toml`'s `members`, each `dir/*` read as every folder
/// in `dir`; a member without a `src/lib.rs` has no crate doc to check.
pub fn crate_docs(repo_root: &Path) -> Vec<String> {
    let manifest = match fs::read_to_string(repo_root.join("Cargo.toml")) {
        Ok(text) => text,
        Err(e) => return vec![format!("Cargo.toml: {e}")],
    };
    let members = match workspace_members(&manifest) {
        Ok(members) => members,
        Err(e) => return vec![e],
    };
    let mut libs = Vec::new();
    for member in members {
        match member.strip_suffix("/*") {
            Some(dir) => {
                let Ok(entries) = fs::read_dir(repo_root.join(dir)) else {
                    continue;
                };
                for entry in entries.flatten() {
                    let name = entry.file_name().to_string_lossy().into_owned();
                    libs.push(format!("{dir}/{name}/src/lib.rs"));
                }
            }
            None => libs.push(format!("{member}/src/lib.rs")),
        }
    }
    libs.sort();
    let mut errors = Vec::new();
    for lib in libs {
        let Ok(text) = fs::read_to_string(repo_root.join(&lib)) else {
            continue;
        };
        let root = read_root(&text);
        for module in root.modules {
            if !names(&root.doc, &module) {
                errors.push(format!(
                    "{lib}: the crate doc doesn't name `pub mod {module}`; name it in a \
                     line of the `//!` doc, as [`{module}`] (docs/README.md, the first row)"
                ));
            }
        }
    }
    errors
}

/// The entries of `workspace.members` in the root manifest.
fn workspace_members(manifest: &str) -> Result<Vec<String>, String> {
    let table: toml::Table = toml::from_str(manifest).map_err(|e| format!("Cargo.toml: {e}"))?;
    let members = table
        .get("workspace")
        .and_then(|workspace| workspace.get("members"))
        .and_then(toml::Value::as_array)
        .ok_or("Cargo.toml: no `workspace.members` array")?;
    Ok(members
        .iter()
        .filter_map(toml::Value::as_str)
        .map(str::to_string)
        .collect())
}

/// What a crate root says at its top level, read as Rust reads it:
/// comments (line and block), strings (plain and raw) and character
/// literals are skipped as text, and braces are counted, so only the
/// crate's own items are read.
struct Root {
    /// The crate's own doc: its `//!` lines, and each inner attribute that
    /// gives it (`#![cfg_attr(feature = "x", doc = "…")]`, whose text
    /// rustdoc shows when the feature is on, as docs.rs builds it). An
    /// inline module's `//!` is its own, not the crate's.
    doc: String,
    /// The modules declared `pub mod`, leaving out those marked
    /// `#[doc(hidden)]` whatever the build. A `cfg` changes nothing:
    /// rustdoc shows a module whatever builds it, and a
    /// `#[cfg_attr(.., doc(hidden))]` hides it in some builds only, so it
    /// is still asked for.
    modules: Vec<String>,
}

fn read_root(lib: &str) -> Root {
    let c: Vec<char> = lib.chars().collect();
    let mut doc = Vec::new();
    let mut modules = Vec::new();
    let mut depth = 0usize;
    let mut hidden = false;
    let mut i = 0;
    while i < c.len() {
        if depth == 0 && c[i..].starts_with(&['/', '/', '!']) {
            let end = line_end(&c, i);
            doc.push(c[i + 3..end].iter().collect::<String>());
            i = end;
            continue;
        }
        if let Some(end) = skip_text(&c, i) {
            i = end;
            continue;
        }
        match c[i] {
            '#' if matches!(c.get(i + 1), Some('[' | '!')) => {
                let inner = c[i + 1] == '!';
                let open = if inner { i + 2 } else { i + 1 };
                if c.get(open) != Some(&'[') {
                    i += 1;
                    continue;
                }
                let end = bracket_end(&c, open);
                if depth == 0 {
                    let text: String = c[i..end].iter().filter(|c| !c.is_whitespace()).collect();
                    if inner {
                        if text.contains("doc=") {
                            doc.push(c[i..end].iter().collect());
                        }
                    } else {
                        hidden |= is_hidden(&text);
                    }
                }
                i = end;
                continue;
            }
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    hidden = false;
                }
            }
            ';' if depth == 0 => hidden = false,
            'p' if depth == 0 => {
                if let Some((name, end)) = pub_mod(&c, i) {
                    if !hidden {
                        modules.push(name);
                    }
                    hidden = false;
                    i = end;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    Root {
        doc: doc.join("\n"),
        modules,
    }
}

/// Whether a compacted outer attribute is `#[doc(..)]` with `hidden` among
/// its arguments.
fn is_hidden(compact: &str) -> bool {
    compact
        .strip_prefix("#[doc(")
        .and_then(|args| args.strip_suffix(")]"))
        .is_some_and(|args| args.split(',').any(|arg| arg == "hidden"))
}

/// The module `pub mod <name>` declares when it starts at `i`, and where
/// its name ends.
fn pub_mod(c: &[char], i: usize) -> Option<(String, usize)> {
    if i > 0 && is_ident(c[i - 1]) {
        return None;
    }
    let mut j = word(c, i, "pub")?;
    j = spaces(c, j)?;
    j = word(c, j, "mod")?;
    j = spaces(c, j)?;
    if c[j..].starts_with(&['r', '#']) {
        j += 2;
    }
    let start = j;
    while j < c.len() && is_ident(c[j]) {
        j += 1;
    }
    (j > start).then(|| (c[start..j].iter().collect(), j))
}

/// Where `word` ends when it starts at `i`, as a whole word.
fn word(c: &[char], i: usize, word: &str) -> Option<usize> {
    let end = i + word.chars().count();
    let matches = c.get(i..end)?.iter().copied().eq(word.chars());
    (matches && !c.get(end).copied().is_some_and(is_ident)).then_some(end)
}

/// Where the whitespace at `i` ends, if there is any.
fn spaces(c: &[char], i: usize) -> Option<usize> {
    let mut j = i;
    while j < c.len() {
        if c[j].is_whitespace() {
            j += 1;
        } else if c[j] == '/' && matches!(c.get(j + 1), Some('/' | '*')) {
            j = skip_text(c, j).unwrap_or(c.len());
        } else {
            break;
        }
    }
    (j > i).then_some(j)
}

fn is_ident(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// Where the line holding `i` ends.
fn line_end(c: &[char], i: usize) -> usize {
    c[i..]
        .iter()
        .position(|&c| c == '\n')
        .map_or(c.len(), |n| i + n)
}

/// Where the bracket opened at `open` closes (just past it), brackets in
/// comments, strings and character literals not counted.
fn bracket_end(c: &[char], open: usize) -> usize {
    let mut depth = 0usize;
    let mut i = open;
    while i < c.len() {
        if let Some(end) = skip_text(c, i) {
            i = end;
            continue;
        }
        match c[i] {
            '[' => depth += 1,
            ']' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return i + 1;
                }
            }
            _ => {}
        }
        i += 1;
    }
    c.len()
}

/// When a comment, a string or a character literal starts at `i`, where
/// it ends (just past it). A lifetime (`'a`) is none of them.
fn skip_text(c: &[char], i: usize) -> Option<usize> {
    let after_ident = i > 0 && is_ident(c[i - 1]);
    match c[i] {
        '/' if c.get(i + 1) == Some(&'/') => Some(line_end(c, i)),
        '/' if c.get(i + 1) == Some(&'*') => {
            let mut depth = 0usize;
            let mut j = i;
            while j < c.len() {
                if c[j..].starts_with(&['/', '*']) {
                    depth += 1;
                    j += 2;
                } else if c[j..].starts_with(&['*', '/']) {
                    depth -= 1;
                    j += 2;
                    if depth == 0 {
                        return Some(j);
                    }
                } else {
                    j += 1;
                }
            }
            Some(c.len())
        }
        '"' => {
            let mut j = i + 1;
            while j < c.len() {
                match c[j] {
                    '\\' => j += 2,
                    '"' => return Some(j + 1),
                    _ => j += 1,
                }
            }
            Some(c.len())
        }
        'r' if !after_ident || (i > 0 && c[i - 1] == 'b' && !(i > 1 && is_ident(c[i - 2]))) => {
            let hashes = c[i + 1..].iter().take_while(|&&h| h == '#').count();
            if c.get(i + 1 + hashes) != Some(&'"') {
                return None;
            }
            let mut j = i + 2 + hashes;
            while j < c.len() {
                if c[j] == '"' && c[j + 1..].iter().take_while(|&&h| h == '#').count() >= hashes {
                    return Some(j + 1 + hashes);
                }
                j += 1;
            }
            Some(c.len())
        }
        '\'' if c.get(i + 1) == Some(&'\\') => {
            // The escaped character is content: `'\''` closes after it.
            let close = c.get(i + 3..)?.iter().position(|&c| c == '\'')?;
            Some(i + 4 + close)
        }
        '\'' if c.get(i + 2) == Some(&'\'') => Some(i + 3),
        _ => None,
    }
}

/// Whether the crate doc names `module`: in backticks, alone (which an
/// intra-doc link holds) or as the start of a path (`name::Item`).
fn names(doc: &str, module: &str) -> bool {
    doc.contains(&format!("`{module}`")) || doc.contains(&format!("`{module}::"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// A temporary repository with `files` written in it, and the map's text.
    fn temp_repo(unique: &str, map: Option<&str>, files: &[&str]) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-check-docs-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("docs")).unwrap();
        if let Some(map) = map {
            fs::write(root.join(MAP), map).unwrap();
        }
        for file in files {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "# X\n").unwrap();
        }
        root
    }

    fn uncovered(file: &str) -> String {
        format!("{file}: not in the docs map; add a row to docs/README.md (the document skill)")
    }

    #[test]
    fn a_file_linked_directly_is_covered() {
        let root = temp_repo(
            "direct",
            Some("[f](formats.md) [r](../README.md) [a](/AGENTS.md#rules)\n"),
            &["docs/formats.md", "README.md", "AGENTS.md"],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_link_to_a_folder_covers_what_it_holds() {
        let root = temp_repo(
            "folder",
            Some("[adr](adr/) [t](../templates)\n"),
            &["docs/adr/0001-a.md", "templates/grid/AGENTS.md"],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_uncovered_file_is_named() {
        let root = temp_repo(
            "uncovered",
            Some("[f](formats.md) and `templates/*/AGENTS.md`\n"),
            &["docs/formats.md", "docs/x.md", "templates/grid/AGENTS.md"],
        );
        assert_eq!(
            run(&root),
            vec![
                uncovered("docs/x.md"),
                uncovered("templates/grid/AGENTS.md")
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_sibling_folder_with_the_same_start_does_not_cover() {
        let root = temp_repo("sibling", Some("[ad](ad)\n"), &["docs/adr/x.md"]);
        assert_eq!(run(&root), vec![uncovered("docs/adr/x.md")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn claude_md_tickets_and_skipped_folders_are_not_checked() {
        let root = temp_repo(
            "unchecked",
            Some("# Map\n"),
            &[
                "CLAUDE.md",
                "templates/grid/CLAUDE.md",
                "tickets/open/2001-x.md",
                "target/doc/x.md",
                ".claude/worktrees/w/x.md",
            ],
        );
        assert_eq!(run(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_missing_map_is_an_error() {
        let root = temp_repo("missing", None, &[]);
        let errors = run(&root);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].starts_with("docs/README.md: "), "{errors:?}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolves_links_from_the_map_folder() {
        assert_eq!(
            resolve("formats.md"),
            Some(vec!["docs".into(), "formats.md".into()])
        );
        assert_eq!(resolve("../README.md#x"), Some(vec!["README.md".into()]));
        assert_eq!(
            resolve("./adr/a%20b.md"),
            Some(vec!["docs".into(), "adr".into(), "a b.md".into()])
        );
        assert_eq!(
            resolve("/crates/cli"),
            Some(vec!["crates".into(), "cli".into()])
        );
        assert_eq!(resolve("../../x.md"), None);
    }

    /// A workspace of one crate, `crates/a`, whose `src/lib.rs` is `lib`.
    fn crate_repo(unique: &str, lib: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-crate-docs-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates/a/src")).unwrap();
        fs::create_dir_all(root.join("crates/no-lib/src")).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace]\nmembers = [\"crates/*\", \"tools/x\"]\n",
        )
        .unwrap();
        fs::write(root.join("crates/a/src/lib.rs"), lib).unwrap();
        root
    }

    fn missed(module: &str) -> String {
        format!(
            "crates/a/src/lib.rs: the crate doc doesn't name `pub mod {module}`; name it in \
             a line of the `//!` doc, as [`{module}`] (docs/README.md, the first row)"
        )
    }

    #[test]
    fn a_crate_doc_that_names_its_modules_passes() {
        let root = crate_repo(
            "names",
            "//! A crate: [`grid`] and `rng::SimRng`.\n#![cfg_attr(\n    feature = \"bots\",\n    doc = \"- the [`bots`]\"\n)]\n\n\
             pub mod bots;\npub mod grid;\npub mod rng;\nmod private;\npub(crate) mod inner;\n",
        );
        assert_eq!(crate_docs(&root), Vec::<String>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_crate_doc_that_misses_a_module_names_it() {
        let root = crate_repo(
            "misses",
            "//! A crate: [`grid`], and a grid-like path.\n\npub mod grid;\n/// The path.\npub mod path;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("path")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_hidden_module_is_not_asked_for() {
        let root = crate_repo(
            "hidden",
            "//! A crate.\n\n#[cfg(feature = \"fuzz\")]\n#[doc(hidden)]\npub mod fuzz;\n\
             #[doc(\n    hidden\n)]\n// Only the tests use it.\npub mod probe;\npub mod after;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("after")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_hidden_module_in_some_builds_only_is_still_asked_for() {
        let root = crate_repo(
            "cfg-hidden",
            "//! A crate.\n\n#[cfg_attr(feature = \"internal\", doc(hidden))]\npub mod api;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("api")]);
        let _ = fs::remove_dir_all(&root);
        let root = crate_repo(
            "comment-hidden",
            "//! A crate.\n\n#[doc(hidden)] // Internal [helper \"\npub mod helper;\n\
             #[doc = \"see http://x\"] // a note\npub mod shown;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("shown")]);
        let _ = fs::remove_dir_all(&root);
        let root = crate_repo(
            "alias-hidden",
            "//! A crate.\n\n#[doc(alias = \"hidden\")]\npub mod api;\n#[doc(alias = \"x\", hidden)]\npub mod gone;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("api")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn brackets_in_an_attributes_string_are_text() {
        let root = crate_repo(
            "strings",
            "//! A crate.\n#![cfg_attr(feature = \"x\", doc = r#\"names `[` and \"[`raw`]\"\"#)]\n\n\
             /// Its doc.\n#[doc = \"Matches `[` characters \\\" [.\"]\npub mod first;\n#[doc(alias = \"]\")]\npub mod second;\npub mod raw;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("first"), missed("second")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_module_after_its_attribute_on_one_line_is_asked_for() {
        let root = crate_repo(
            "same-line",
            "//! A crate.\n\n#[cfg(any())] pub mod api;\n#[doc(hidden)] pub mod gone;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("api")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn modules_in_comments_strings_and_bodies_are_not_asked_for() {
        let root = crate_repo(
            "commented",
            "//! A crate.\n/*\npub mod example;\n/* nested */ pub mod still;\n*/\n\
             const S: &str = \"pub mod text;\";\nconst C: char = '\"';\nfn f<'a>() { pub mod inner {} }\n\
             pub mod real;\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("real")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn escapes_comments_and_raw_names_are_read_as_rust_reads_them() {
        let root = crate_repo(
            "escapes",
            "//! The `type` module.\n\nconst C: [char; 3] = ['\\'', '{', '\\\\'];\n\
             pub /* API */ mod // here\n api {}\npub mod r#type {}\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("api")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn an_inline_modules_doc_is_not_the_crates() {
        let root = crate_repo(
            "nested",
            "//! A crate: `outer`.\n\npub mod outer {\n    //! `missing`\n}\npub mod missing {}\n",
        );
        assert_eq!(crate_docs(&root), vec![missed("missing")]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn workspace_members_are_read_as_toml() {
        let manifest =
            "[workspace]\nmembers = [\n    \"crates/a\", # Libraries\n    \"crates/b\",\n]\n";
        assert_eq!(
            workspace_members(manifest),
            Ok(vec!["crates/a".to_string(), "crates/b".to_string()])
        );
        assert!(workspace_members("[package]\nname = \"x\"\n").is_err());
    }

    #[test]
    fn a_module_behind_a_cfg_is_still_asked_for() {
        let root = crate_repo(
            "cfg",
            "//! A crate.\n\n#[cfg(all(\n    feature = \"link\",\n    not(target_arch = \"wasm32\")\n))]\npub mod log_sink;\n\
             pub mod prelude {\n    pub mod inner {}\n}\n",
        );
        assert_eq!(
            crate_docs(&root),
            vec![missed("log_sink"), missed("prelude")]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn real_crates_name_their_modules() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = crate_docs(repo_root);
        assert!(errors.is_empty(), "unnamed: {errors:#?}");
    }

    #[test]
    fn real_repo_is_covered() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        let errors = run(repo_root);
        assert!(errors.is_empty(), "uncovered: {errors:#?}");
    }
}

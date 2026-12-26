//! `cargo xtask check-doc-examples` (ticket 2842): each item of
//! [`LIST`], a type, function or module a game starts from, has a Rust code
//! fence in its own doc comment, so its page on docs.rs shows it used.
//!
//! For each entry it finds the item's declaration in its file (`pub trait
//! Name`, `pub struct Name`, `pub fn name`, `pub mod name`, …; for a crate,
//! its root's `//!` block), and reads the doc comment just above it: its
//! `///` lines and `#[doc = "…"]` attributes, across the other attributes
//! and plain comments between them and the item. A fence passes when
//! rustdoc runs or builds it as Rust: ```` ``` ````, ```` ```rust ````,
//! ```` ```no_run ```` or ```` ```should_panic ````. ```` ```ignore ````,
//! ```` ```text ```` and no fence fail, each with the file and the line,
//! and so does an entry whose declaration isn't in its file, so a rename
//! can't drop an item silently.

use std::path::Path;

use serde::Deserialize;

/// The list of entry points, from the repository's root.
pub const LIST: &str = "tools/doc-entry-points.ron";

/// One entry point: its crate, its path, and the file it is declared in.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The crate's package name (`shuyi-core`).
    #[serde(rename = "crate")]
    pub krate: String,
    /// The item's path from its crate (`shuyi_core::TurnRules`), or the
    /// crate's name alone for its root (`shuyi`).
    pub item: String,
    /// The file it is declared in, from the repository's root.
    pub file: String,
}

/// The file [`LIST`].
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct List {
    entries: Vec<Entry>,
}

/// Checks every entry of [`LIST`] under `root`: one error per entry that
/// fails (empty means each has its example).
pub fn run(root: &Path) -> Vec<String> {
    let entries = match read_list(root) {
        Ok(entries) => entries,
        Err(e) => return vec![e],
    };
    entries
        .iter()
        .filter_map(
            |entry| match std::fs::read_to_string(root.join(&entry.file)) {
                Ok(source) => check(entry, &source).err(),
                Err(e) => Some(format!(
                    "{}: {e}, the file {LIST} names for `{}`",
                    entry.file, entry.item
                )),
            },
        )
        .collect()
}

/// The entries of [`LIST`] under `root`.
pub fn read_list(root: &Path) -> Result<Vec<Entry>, String> {
    let text = std::fs::read_to_string(root.join(LIST)).map_err(|e| format!("{LIST}: {e}"))?;
    let list: List = ron::from_str(&text).map_err(|e| format!("{LIST}: {e}"))?;
    if list.entries.is_empty() {
        return Err(format!("{LIST}: no entry"));
    }
    Ok(list.entries)
}

/// Whether `entry`'s item, declared in `source`, has a Rust code fence in
/// its doc comment; the error names the file and the line.
pub fn check(entry: &Entry, source: &str) -> Result<(), String> {
    let Entry { krate, item, file } = entry;
    let (root, path) = item.split_once("::").unwrap_or((item, ""));
    if root != krate.replace('-', "_") {
        return Err(format!(
            "{LIST}: `{item}` is not a path in crate `{krate}`: it starts with `{}`",
            krate.replace('-', "_")
        ));
    }
    let (line, doc) = if path.is_empty() {
        (1, crate_doc(source))
    } else {
        let name = path.rsplit("::").next().unwrap_or(path);
        item_doc(source, name).ok_or_else(|| {
            format!(
                "{file}: no declaration of `{name}` (`pub trait {name}`, `pub struct {name}`, \
                 `pub fn {name}`, `pub mod {name}`, …) for `{item}`: renamed or moved? \
                 Correct its entry in {LIST}"
            )
        })?
    };
    match fences(&doc) {
        Fences::Rust => Ok(()),
        Fences::Other(infos) => Err(format!(
            "{file}:{line}: `{item}` has no Rust code fence in its doc comment, only {}: \
             a tested example is ```, ```rust, ```no_run or ```should_panic",
            infos
                .iter()
                .map(|info| format!("```{info}"))
                .collect::<Vec<_>>()
                .join(", ")
        )),
        Fences::None => Err(format!(
            "{file}:{line}: `{item}` has no code fence in its doc comment: add a tested \
             example (```, or ```no_run where it can't run headless)"
        )),
    }
}

/// What the fences of a doc comment are.
#[derive(Debug, PartialEq, Eq)]
enum Fences {
    /// At least one is Rust that rustdoc builds.
    Rust,
    /// There are some, none Rust: each one's info string (`ignore`, `text`).
    Other(Vec<String>),
    /// There is none.
    None,
}

/// The fences of `doc`, a doc comment's lines.
fn fences(doc: &[String]) -> Fences {
    let mut infos = Vec::new();
    // The backticks of the fence open, if one is.
    let mut open: Option<usize> = None;
    for line in doc {
        let line = line.trim_start();
        let ticks = line.chars().take_while(|&c| c == '`').count();
        if ticks < 3 {
            continue;
        }
        let rest = line[ticks..].trim();
        match open {
            Some(opened) if ticks >= opened && rest.is_empty() => open = None,
            Some(_) => {}
            None => {
                if is_rust(rest) {
                    return Fences::Rust;
                }
                infos.push(rest.to_string());
                open = Some(ticks);
            }
        }
    }
    if infos.is_empty() {
        Fences::None
    } else {
        Fences::Other(infos)
    }
}

/// Whether a fence of info string `info` is Rust that rustdoc builds and
/// shows: no info, or only `rust`, `no_run`, `should_panic` and an edition.
fn is_rust(info: &str) -> bool {
    info.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|token| !token.is_empty())
        .all(|token| {
            matches!(token, "rust" | "no_run" | "should_panic") || token.starts_with("edition")
        })
}

/// The crate's own doc comment: the `//!` lines and `#![doc = "…"]`
/// attributes at the head of its root, before its first item.
fn crate_doc(source: &str) -> Vec<String> {
    let mut doc = Vec::new();
    let mut attribute = Attribute::default();
    for line in source.lines() {
        let trimmed = line.trim();
        if attribute.inside(trimmed) {
            continue;
        }
        if let Some(text) = trimmed.strip_prefix("//!") {
            doc.push(doc_text(text));
        } else if let Some(text) = doc_attribute(trimmed, "#![doc") {
            doc.push(text);
        } else if trimmed.starts_with("#![") {
            attribute.open(trimmed);
        } else if !(trimmed.is_empty() || trimmed.starts_with("//")) {
            break;
        }
    }
    doc
}

/// The line (from 1) of the declaration of `name` in `source`, and the doc
/// comment just above it, if it is declared there.
fn item_doc(source: &str, name: &str) -> Option<(usize, Vec<String>)> {
    let mut doc = Vec::new();
    let mut attribute = Attribute::default();
    for (index, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if attribute.inside(trimmed) {
            continue;
        }
        if let Some(text) = trimmed.strip_prefix("///") {
            // `////` is a plain comment.
            if !text.starts_with('/') {
                doc.push(doc_text(text));
            }
        } else if let Some(text) = doc_attribute(trimmed, "#[doc") {
            doc.push(text);
        } else if trimmed.starts_with("#[") {
            attribute.open(trimmed);
        } else if declares(trimmed, name) {
            return Some((index + 1, doc));
        } else if !(trimmed.is_empty() || trimmed.starts_with("//")) {
            // Any other line ends the doc comment of what came before.
            doc.clear();
        }
    }
    None
}

/// A doc comment's text after its `///` or `//!`: less the one space
/// that follows it.
fn doc_text(text: &str) -> String {
    text.strip_prefix(' ').unwrap_or(text).to_string()
}

/// The text of a one-line `#[doc = "…"]` (or `#![doc = "…"]`, by `start`),
/// a plain string: `None` for any other line, `include_str!` included.
fn doc_attribute(line: &str, start: &str) -> Option<String> {
    let rest = line
        .strip_prefix(start)?
        .trim_start()
        .strip_prefix('=')?
        .trim();
    let text = rest
        .strip_suffix(']')?
        .trim()
        .strip_prefix('"')?
        .strip_suffix('"')?;
    Some(text.replace("\\n", "\n"))
}

/// Whether `line` declares `name`: `pub`, any of `const`, `unsafe` and
/// `async`, then a kind of item and the name.
fn declares(line: &str, name: &str) -> bool {
    let Some(mut rest) = line.strip_prefix("pub ") else {
        return false;
    };
    while let Some(after) = ["const ", "unsafe ", "async "]
        .iter()
        .find_map(|word| rest.strip_prefix(word))
    {
        rest = after;
    }
    [
        "trait ", "struct ", "enum ", "fn ", "mod ", "type ", "union ",
    ]
    .iter()
    .filter_map(|kind| rest.strip_prefix(kind))
    .filter_map(|after| after.strip_prefix(name))
    .any(|after| {
        !after
            .chars()
            .next()
            .is_some_and(|c| c.is_alphanumeric() || c == '_')
    })
}

/// An attribute over several lines (`#[diagnostic::on_unimplemented(`…`)]`),
/// skipped to its end: how deep its brackets are still open.
#[derive(Debug, Default)]
struct Attribute {
    depth: usize,
}

impl Attribute {
    /// Starts an attribute on `line`, which stays open while its brackets
    /// are.
    fn open(&mut self, line: &str) {
        self.depth = 0;
        self.count(line);
    }

    /// Whether `line` is inside an attribute begun on an earlier line, and
    /// so skipped.
    fn inside(&mut self, line: &str) -> bool {
        if self.depth == 0 {
            return false;
        }
        self.count(line);
        true
    }

    /// Counts `line`'s brackets outside its strings.
    fn count(&mut self, line: &str) {
        let mut in_string = false;
        let mut escaped = false;
        for c in line.chars() {
            if in_string {
                match (escaped, c) {
                    (true, _) => escaped = false,
                    (false, '\\') => escaped = true,
                    (false, '"') => in_string = false,
                    _ => {}
                }
                continue;
            }
            match c {
                '"' => in_string = true,
                '[' | '(' | '{' => self.depth += 1,
                ']' | ')' | '}' => self.depth = self.depth.saturating_sub(1),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(item: &str) -> Entry {
        Entry {
            krate: "shuyi-core".into(),
            item: item.into(),
            file: "crates/core/src/turn.rs".into(),
        }
    }

    fn turn_rules(fence: &str) -> String {
        format!(
            "use alloc::vec::Vec;\n\
             \n\
             /// A turn-based game's state.\n\
             ///\n\
             {fence}\
             #[diagnostic::on_unimplemented(\n    \
                 message = \"`{{Self}}` is not [a game's] rules\",\n    \
                 note = \"(see)\"\n\
             )]\n\
             #[doc(alias = \"Rules\")]\n\
             pub trait TurnRules {{\n    \
                 type Command;\n\
             }}\n"
        )
    }

    fn checked(fence: &str) -> Result<(), String> {
        check(&entry("shuyi_core::TurnRules"), &turn_rules(fence))
    }

    #[test]
    fn a_rust_fence_passes_across_the_attributes_between_it_and_the_item() {
        for open in [
            "```",
            "```rust",
            "```no_run",
            "```should_panic",
            "```rust,no_run",
        ] {
            let fence = format!("/// {open}\n/// let x = 1;\n/// ```\n");
            assert_eq!(checked(&fence), Ok(()), "{open}");
        }
    }

    #[test]
    fn an_ignored_fence_fails_with_the_file_and_the_line() {
        let error = checked("/// ```ignore\n/// let x = 1;\n/// ```\n").unwrap_err();
        assert!(error.starts_with("crates/core/src/turn.rs:13: "), "{error}");
        assert!(error.contains("only ```ignore"), "{error}");
    }

    #[test]
    fn a_text_fence_fails_with_the_file_and_the_line() {
        let error = checked("/// ```text\n/// one two\n/// ```\n").unwrap_err();
        assert!(error.starts_with("crates/core/src/turn.rs:13: "), "{error}");
        assert!(error.contains("only ```text"), "{error}");
    }

    #[test]
    fn no_fence_fails_with_the_file_and_the_line() {
        let error = checked("").unwrap_err();
        assert!(error.starts_with("crates/core/src/turn.rs:10: "), "{error}");
        assert!(error.contains("no code fence"), "{error}");
    }

    #[test]
    fn a_rust_fence_after_a_text_one_passes_and_a_closing_fence_opens_none() {
        let fence = "/// ```text\n/// a\n/// ```\n/// ```\n/// let x = 1;\n/// ```\n";
        assert_eq!(checked(fence), Ok(()));
        // Its closing ``` opens no fence of its own.
        let error = checked("/// ```text\n/// a\n/// ```\n").unwrap_err();
        assert!(error.contains("only ```text:"), "{error}");
    }

    #[test]
    fn the_fence_of_an_earlier_item_is_not_this_ones() {
        let source = "/// ```\n/// let x = 1;\n/// ```\npub struct Other;\n\n/// None.\npub trait TurnRules {}\n";
        let error = check(&entry("shuyi_core::TurnRules"), source).unwrap_err();
        assert!(error.contains("no code fence"), "{error}");
    }

    #[test]
    fn a_doc_attribute_counts_and_an_item_of_a_longer_name_does_not() {
        let source =
            "#[doc = \"```\"]\n#[doc = \"let x = 1;\"]\n#[doc = \"```\"]\npub trait TurnRules {}\n";
        assert_eq!(check(&entry("shuyi_core::TurnRules"), source), Ok(()));
        let longer = "/// ```\n/// let x = 1;\n/// ```\npub trait TurnRulesExt {}\n";
        assert!(check(&entry("shuyi_core::TurnRules"), longer).is_err());
    }

    #[test]
    fn an_item_that_is_gone_fails_and_names_the_list() {
        let error = check(&entry("shuyi_core::Gone"), &turn_rules("")).unwrap_err();
        assert!(
            error.starts_with("crates/core/src/turn.rs: no declaration of `Gone`"),
            "{error}"
        );
        assert!(error.contains(LIST), "{error}");
        // Nor is `pub(crate)` one a game sees.
        let private = "/// ```\n/// let x = 1;\n/// ```\npub(crate) fn run_game() {}\n";
        assert!(check(&entry("shuyi_core::run_game"), private).is_err());
    }

    #[test]
    fn a_function_and_a_module_are_found() {
        let source = "/// ```no_run\n/// main();\n/// ```\npub fn run_game<A>(a: A) {}\n\n/// ```\n/// ```\npub mod prelude {}\n";
        assert_eq!(check(&entry("shuyi_core::run_game"), source), Ok(()));
        assert_eq!(check(&entry("shuyi_core::prelude"), source), Ok(()));
    }

    #[test]
    fn a_crates_root_is_read_from_its_inner_doc() {
        let root = Entry {
            krate: "shuyi".into(),
            item: "shuyi".into(),
            file: "crates/shuyi/src/lib.rs".into(),
        };
        let with = "//! The front door.\n//!\n//! ```no_run\n//! main();\n//! ```\n#![no_std]\n\n/// ```ignore\n/// ```\npub mod x {}\n";
        assert_eq!(check(&root, with), Ok(()));
        let without = "//! The front door.\n#![cfg_attr(\n    not(feature = \"std\"),\n    no_std\n)]\n\n/// ```\n/// ```\npub mod x {}\n";
        let error = check(&root, without).unwrap_err();
        assert!(error.starts_with("crates/shuyi/src/lib.rs:1: "), "{error}");
    }

    #[test]
    fn an_item_of_another_crate_fails() {
        let error = check(&entry("shuyi_ui::Screen"), "").unwrap_err();
        assert!(
            error.contains("not a path in crate `shuyi-core`"),
            "{error}"
        );
    }

    #[test]
    fn the_real_list_passes_on_the_repository() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let entries = read_list(&root).unwrap();
        assert_eq!(entries.len(), 12);
        assert_eq!(run(&root), Vec::<String>::new());
    }
}

//! The public types left exhaustive, each with its kind (ticket 2096,
//! ADR-0039).
//!
//! A struct or an enum without `#[non_exhaustive]` breaks every game that
//! builds it by literal, or matches it, when it grows a field or a variant.
//! ADR-0039 leaves three kinds exhaustive: plain values (kind 1), closed
//! sets (kind 6), and types with a private field (kind 8), which no game
//! builds by literal. The check reads the head's listing of each crate
//! (`cargo-public-api`, which writes `#[non_exhaustive]` before `pub`) and
//! fails:
//!
//! - an exhaustive `pub struct` or `pub enum` that [`FILE`] doesn't list
//!   under its crate;
//! - a path [`FILE`] lists that the listing shows `#[non_exhaustive]`, or
//!   doesn't show at all (a stale entry);
//! - an `open` path (a type that may grow but hasn't moved yet) that the
//!   base's file lacks: that list only shrinks.
//!
//! [`reasons`] reads the file's comments, which `ron` drops (ticket 3933,
//! ADR-0209), and fails:
//!
//! - a `plain`, `closed` or `private` path that no `//` comment covers: an
//!   argued type says why it can't grow (ADR-0195 §1). A block of `//`
//!   lines, each starting its line, covers every path after it up to the
//!   next such block, a blank line or the list's `]`;
//! - a path under the [`UNARGUED`] marker that the base's file gave a
//!   reason, listed `open` or didn't list: that group only shrinks. A base
//!   with an argued path no comment covers is from before the check, and
//!   holds the marker to nothing.
//!
//! A type re-exported at another path is listed again there, and [`FILE`]
//! lists it at each of its paths.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Deserialize;

use super::CrateApi;
use super::constructors::type_header;

/// The exhaustive public structs and enums of each crate, each with its kind.
pub const FILE: &str = "tools/exhaustive.ron";

/// A `pub struct` or `pub enum` of a listing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Type {
    /// Its path, without generics or tuple fields
    /// (`shuyi_core::grid::Pos`).
    pub path: String,
    /// Whether the listing shows it `#[non_exhaustive]`.
    pub growing: bool,
}

/// The structs and enums of `listing`, in its order.
pub fn types(listing: &[String]) -> Vec<Type> {
    listing
        .iter()
        .map(String::as_str)
        .filter_map(read_type)
        .collect()
}

/// `line` as a `pub struct` or `pub enum` line, if it is one: any
/// attributes before `pub`, the word, then the path up to its generics
/// (`<`), its tuple fields (`(`) or the end of the line.
fn read_type(line: &str) -> Option<Type> {
    let header = type_header(line).filter(super::constructors::Header::is_type)?;
    let path = header.path();
    (!path.is_empty()).then(|| Type {
        path: path.to_string(),
        growing: header.growing,
    })
}

/// [`FILE`], as read: each crate's paths by kind.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Listed {
    crates: BTreeMap<String, Kinds>,
}

/// One crate's exhaustive types, by ADR-0039's kind.
#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
struct Kinds {
    /// Kind 1: the fields are the whole meaning.
    plain: Vec<String>,
    /// Kind 6's closed sets.
    closed: Vec<String>,
    /// Kind 8: a private field, which the listing doesn't show (or shows as a
    /// `_` in a tuple struct's fields), so no game builds it by literal.
    private: Vec<String>,
    /// May grow, and hasn't moved under ADR-0039 yet: it moves in the PR that
    /// grows it.
    open: Vec<String>,
}

impl Kinds {
    /// Each path, with its kind's name.
    fn each(&self) -> impl Iterator<Item = (&'static str, &str)> {
        [
            ("plain", &self.plain),
            ("closed", &self.closed),
            ("private", &self.private),
            ("open", &self.open),
        ]
        .into_iter()
        .flat_map(|(name, paths)| paths.iter().map(move |path| (name, path.as_str())))
    }
}

/// The `private` paths of every crate in `file`, the text of [`FILE`]:
/// the types the constructor check judges beside the `#[non_exhaustive]`
/// ones (ticket 3556). A file that doesn't parse gives none, and [`check`]
/// reports it.
pub fn private(file: &str) -> BTreeSet<String> {
    ron::from_str::<Listed>(file).map_or_default(|listed| {
        listed
            .crates
            .into_values()
            .flat_map(|kinds| kinds.private)
            .collect()
    })
}

/// The first words of the comment that marks the paths argued before
/// ADR-0195 asked for a reason (ADR-0209): it covers them as a reason
/// would, it is no reason, and the paths it covers only shrink.
pub const UNARGUED: &str = "Not argued yet";

/// The kinds whose paths are argued, and so need a reason.
const ARGUED: [&str; 3] = ["plain", "closed", "private"];

/// What covers a path of [`FILE`]: the comment block over its group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Cover {
    /// A comment that says why the type can't grow.
    Reason,
    /// The [`UNARGUED`] marker.
    Unargued,
    /// No comment, or an empty one.
    Bare,
}

/// A path of [`FILE`] as its text reads: its crate, its kind's list and
/// what covers it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Entry {
    krate: String,
    kind: String,
    path: String,
    cover: Cover,
}

/// A token of [`FILE`]'s text, as far as [`entries`] needs one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    /// A string's text, between its quotes.
    Str(&'a str),
    /// A `//` comment's text after the slashes, and whether nothing came
    /// before it on its line.
    Comment {
        text: &'a str,
        starts_line: bool,
    },
    Newline,
    /// A `/* */` comment, nested ones included: it covers nothing, and a
    /// line that holds one is no blank line.
    Block,
    /// A run of letters, digits and `_`.
    Word(&'a str),
    /// Any other character but white space.
    Punct(char),
}

/// `text`'s tokens.
fn tokens(text: &str) -> Vec<Token<'_>> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    let mut starts_line = true;
    while let Some(&byte) = bytes.get(at) {
        let rest = &text[at..];
        match byte {
            b'\n' => {
                out.push(Token::Newline);
                starts_line = true;
                at += 1;
            }
            b' ' | b'\t' | b'\r' => at += 1,
            b'/' if rest.starts_with("//") => {
                let end = rest.find('\n').unwrap_or(rest.len());
                out.push(Token::Comment {
                    text: &rest[2..end],
                    starts_line,
                });
                at += end;
            }
            b'/' if rest.starts_with("/*") => {
                out.push(Token::Block);
                at += block_comment_len(rest);
                starts_line = false;
            }
            b'"' => {
                let mut end = 1;
                while let Some(&b) = rest.as_bytes().get(end)
                    && b != b'"'
                {
                    end += if b == b'\\' { 2 } else { 1 };
                }
                let end = end.min(rest.len());
                out.push(Token::Str(&rest[1..end]));
                at += (end + 1).min(rest.len());
                starts_line = false;
            }
            b if b.is_ascii_alphanumeric() || b == b'_' => {
                let end = rest
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                    .unwrap_or(rest.len());
                out.push(Token::Word(&rest[..end]));
                at += end;
                starts_line = false;
            }
            _ => {
                let c = rest.chars().next().unwrap_or_default();
                out.push(Token::Punct(c));
                at += c.len_utf8().max(1);
                starts_line = false;
            }
        }
    }
    out
}

/// The length of the `/* */` comment `rest` starts with, the comments
/// nested in it included, as RON reads them: to its end if it never closes.
fn block_comment_len(rest: &str) -> usize {
    let bytes = rest.as_bytes();
    let mut depth = 0_usize;
    let mut at = 0;
    while let Some(pair) = bytes.get(at..at + 2) {
        match pair {
            b"/*" => {
                depth += 1;
                at += 2;
            }
            b"*/" => {
                depth = depth.saturating_sub(1);
                at += 2;
                if depth == 0 {
                    return at;
                }
            }
            _ => at += 1,
        }
    }
    bytes.len()
}

/// What a comment block starting with `text` covers its paths with.
fn cover_of(text: &str) -> Cover {
    let text = text.trim();
    if text.is_empty() {
        Cover::Bare
    } else if text.starts_with(UNARGUED) {
        Cover::Unargued
    } else {
        Cover::Reason
    }
}

/// Each path of `text`, the text of [`FILE`], with its crate, its kind and
/// its cover. A crate is a string followed by `:` and `(`; a list is a word
/// followed by `:` and `[`, from the `[` to its `]`. In a list, a block of `//` lines
/// that each start their line covers the paths after it, up to the next
/// block, a blank line or the `]` (ticket 3933, ADR-0209).
fn entries(text: &str) -> Vec<Entry> {
    let tokens = tokens(text);
    let mut out = Vec::new();
    let mut krate = "";
    let mut list: Option<&str> = None;
    // A kind whose `[` is ahead: its list, and its comments, start there.
    let mut pending: Option<&str> = None;
    let mut cover = Cover::Bare;
    // Newlines since the last other token, and whether that token was a
    // comment starting its line (a block goes on over one newline).
    let mut newlines = 0;
    let mut after_comment = false;
    for (at, &token) in tokens.iter().enumerate() {
        // The shape looks past newlines and comments: `plain: // …` then
        // `[` on the next line is still a list.
        let mut ahead = tokens[at + 1..]
            .iter()
            .filter(|t| !matches!(t, Token::Newline | Token::Comment { .. } | Token::Block));
        let follows = [ahead.next(), ahead.next()];
        let opens = |open: char| follows == [Some(&Token::Punct(':')), Some(&Token::Punct(open))];
        if token == Token::Newline {
            newlines += 1;
            if newlines >= 2 {
                cover = Cover::Bare;
                after_comment = false;
            }
            continue;
        }
        let blocks_on = after_comment && newlines == 1;
        newlines = 0;
        after_comment = false;
        match (token, list) {
            (
                Token::Comment {
                    text,
                    starts_line: true,
                },
                Some(_),
            ) => {
                if !blocks_on || cover == Cover::Bare {
                    cover = cover_of(text);
                }
                after_comment = true;
            }
            (Token::Str(path), Some(kind)) => out.push(Entry {
                krate: krate.to_string(),
                kind: kind.to_string(),
                path: path.to_string(),
                cover,
            }),
            (Token::Punct(']'), Some(_)) => list = None,
            (Token::Str(name), None) if opens('(') => krate = name,
            (Token::Word(kind), None) if opens('[') => pending = Some(kind),
            (Token::Punct('['), None) if pending.is_some() => {
                list = pending.take();
                cover = Cover::Bare;
            }
            _ => {}
        }
    }
    out
}

/// The problems of `file`'s comments, the head's text of [`FILE`] (`None`:
/// there is none, and nothing is listed): each `plain`, `closed` or
/// `private` path needs a `//` comment over it saying why it can't grow,
/// and a path under the [`UNARGUED`] marker must have been under it in
/// `base`, the base's text. That rule doesn't apply when there is no base
/// (`None`), nor to a base with an argued path no comment covers: such a
/// base is from before this check (ticket 3933), and its comments were no
/// measure of what the marker holds. An `open` path needs no reason.
pub fn reasons(file: Option<&str>, base: Option<&str>) -> Vec<Problem> {
    let Some(file) = file else {
        return Vec::new();
    };
    let argued = |entry: &Entry| ARGUED.contains(&entry.kind.as_str());
    let marked: Option<BTreeSet<(String, String)>> = base
        .map(|base| entries(base).into_iter().filter(argued).collect::<Vec<_>>())
        .filter(|base| base.iter().all(|entry| entry.cover != Cover::Bare))
        .map(|base| {
            base.into_iter()
                .filter(|entry| entry.cover == Cover::Unargued)
                .map(|entry| (entry.krate, entry.path))
                .collect()
        });
    let mut problems = Vec::new();
    for Entry {
        krate,
        kind,
        path,
        cover,
    } in entries(file).into_iter().filter(argued)
    {
        match cover {
            Cover::Reason => {}
            Cover::Bare => problems.push(Problem::NoReason { krate, kind, path }),
            Cover::Unargued => {
                if let Some(marked) = &marked
                    && !marked.contains(&(krate.clone(), path.clone()))
                {
                    problems.push(Problem::NewlyUnargued { krate, path });
                }
            }
        }
    }
    problems
}

/// What the check found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// [`FILE`] (or the base's) didn't parse, or an entry is wrong (a crate
    /// outside the catalog, a path listed twice).
    File(String),
    /// An exhaustive type the file doesn't list under its crate.
    Unlisted { krate: String, path: String },
    /// A listed path that the listing shows `#[non_exhaustive]`.
    Moved { krate: String, path: String },
    /// A listed path that its crate's listing doesn't show.
    Gone { krate: String, path: String },
    /// An `open` path that the base's file lacks.
    NewOpen { krate: String, path: String },
    /// A `plain`, `closed` or `private` path that no `//` comment covers.
    NoReason {
        krate: String,
        kind: String,
        path: String,
    },
    /// A path under the [`UNARGUED`] marker that the base's file gave a
    /// reason, listed `open` or didn't list.
    NewlyUnargued { krate: String, path: String },
}

/// The problems of `crates`' types against `file`, the head's text of
/// [`FILE`] (`None`: there is none, and nothing is listed), and `base`, the
/// base's (`None`: there is none, and the `open` rule doesn't apply).
pub fn check(file: Option<&str>, base: Option<&str>, crates: &[CrateApi]) -> Vec<Problem> {
    let listed = match file.map(ron::from_str::<Listed>) {
        None => BTreeMap::new(),
        Some(Ok(listed)) => listed.crates,
        Some(Err(e)) => return vec![Problem::File(format!("{FILE}: {e}"))],
    };
    let base_open: Option<BTreeMap<String, BTreeSet<String>>> =
        match base.map(ron::from_str::<Listed>) {
            None => None,
            Some(Ok(base)) => Some(
                base.crates
                    .into_iter()
                    .map(|(krate, kinds)| (krate, kinds.open.into_iter().collect()))
                    .collect(),
            ),
            Some(Err(e)) => return vec![Problem::File(format!("the base's {FILE}: {e}"))],
        };
    let mut problems = Vec::new();
    for krate in listed.keys() {
        if !crates.iter().any(|c| &c.name == krate) {
            problems.push(Problem::File(format!(
                "{FILE}: `{krate}` is no crate of `API_CRATES` (crates/xtask/src/api.rs): take \
                 it out"
            )));
        }
    }
    let none = Kinds::default();
    for krate in crates {
        let kinds = listed.get(&krate.name).unwrap_or(&none);
        let mut paths: BTreeMap<&str, &str> = BTreeMap::new();
        for (kind, path) in kinds.each() {
            if let Some(first) = paths.insert(path, kind) {
                problems.push(Problem::File(format!(
                    "{FILE}: `{path}` is listed twice under `{}` ({first} and {kind}): keep one",
                    krate.name
                )));
            }
        }
        let shown: BTreeMap<&str, bool> = krate
            .types
            .iter()
            .map(|t| (t.path.as_str(), t.growing))
            .collect();
        let named = |path: &str| (krate.name.clone(), path.to_string());
        for (path, growing) in &shown {
            if !growing && !paths.contains_key(path) {
                let (krate, path) = named(path);
                problems.push(Problem::Unlisted { krate, path });
            }
        }
        for path in paths.keys() {
            match shown.get(path) {
                Some(false) => {}
                Some(true) => {
                    let (krate, path) = named(path);
                    problems.push(Problem::Moved { krate, path });
                }
                None => {
                    let (krate, path) = named(path);
                    problems.push(Problem::Gone { krate, path });
                }
            }
        }
        if let Some(base_open) = &base_open {
            let had = base_open.get(&krate.name);
            for path in &kinds.open {
                if !had.is_some_and(|had| had.contains(path)) {
                    let (krate, path) = named(path);
                    problems.push(Problem::NewOpen { krate, path });
                }
            }
        }
    }
    problems
}

impl Problem {
    /// The problem, and what to do, in a line or two.
    fn describe(&self) -> String {
        match self {
            Self::File(why) => why.clone(),
            Self::Unlisted { krate, path } => format!(
                "{krate}: `{path}` is an exhaustive public type {FILE} doesn't list: make it \
                 `#[non_exhaustive]` with a constructor (ADR-0039), or list it under `{krate}` \
                 with its kind (`plain`, `closed` or `private`)"
            ),
            Self::Moved { krate, path } => {
                format!("{krate}: `{path}` is `#[non_exhaustive]` now: take it out of {FILE}")
            }
            Self::Gone { krate, path } => format!(
                "{krate}: `{path}` is listed in {FILE} but is no public struct or enum of \
                 {krate}'s listing: take its entry out, or write its new path"
            ),
            Self::NewOpen { krate, path } => format!(
                "{krate}: `{path}` is `open` in {FILE}, and the base's file doesn't have it \
                 there: the `open` list only shrinks. Make it `#[non_exhaustive]` with a \
                 constructor (ADR-0039), or list it as `plain`, `closed` or `private` if it \
                 never grows"
            ),
            Self::NoReason { krate, kind, path } => format!(
                "{krate}: `{path}` is listed `{kind}` in {FILE} with no `//` comment saying why \
                 it can't grow (ADR-0195): write one above its line or its group (a comment \
                 covers the paths after it up to a blank line, the next comment or the list's \
                 end), or make it `#[non_exhaustive]` with a constructor (ADR-0039)"
            ),
            Self::NewlyUnargued { krate, path } => format!(
                "{krate}: `{path}` is under `// {UNARGUED}` in {FILE}, and the base's file gave \
                 it a reason, listed it `open` or didn't list it: that group only shrinks \
                 (ADR-0209). Write a `//` comment above it saying why it can't grow"
            ),
        }
    }
}

/// The run's error for `problems`, if there are any.
pub fn error(problems: &[Problem]) -> Option<String> {
    if problems.is_empty() {
        return None;
    }
    let mut text = String::new();
    for problem in problems {
        let _ = writeln!(text, "  {}", problem.describe());
    }
    Some(format!(
        "{} problem(s) with exhaustive public types (ADR-0039):\n{text}A struct or an enum \
         without `#[non_exhaustive]` breaks every game that builds or matches it when it grows. \
         {FILE} names each one with its kind: `plain` (kind 1), `closed` (kind 6), `private` \
         (kind 8) or `open` (moves in the PR that grows it).",
        problems.len()
    ))
}

/// The summary's section for `problems`: nothing when there are none.
pub fn section(problems: &[Problem]) -> String {
    if problems.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n**Exhaustive types, fail:**\n\n");
    for problem in problems {
        let _ = writeln!(out, "- {}", problem.describe());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(lines: &[&str]) -> Vec<String> {
        lines.iter().map(|line| (*line).to_string()).collect()
    }

    fn crate_with(name: &str, lines: &[&str]) -> CrateApi {
        CrateApi::new(name, None, &listing(lines), Vec::new())
    }

    fn paths(found: &[Type]) -> Vec<(&str, bool)> {
        found.iter().map(|t| (t.path.as_str(), t.growing)).collect()
    }

    const CORE: &[&str] = &[
        "pub mod shuyi_core",
        "pub struct shuyi_core::grid::Pos",
        "pub shuyi_core::grid::Pos::x: i32",
        "pub const fn shuyi_core::grid::Pos::new(i32, i32) -> Self",
        "#[non_exhaustive] pub struct shuyi_core::bots::plan::PlanSettings",
        "pub enum shuyi_core::grid::Dir",
        "pub shuyi_core::grid::Dir::Up",
    ];

    #[test]
    fn structs_and_enums_are_read_with_their_attribute() {
        assert_eq!(
            paths(&types(&listing(CORE))),
            [
                ("shuyi_core::grid::Pos", false),
                ("shuyi_core::bots::plan::PlanSettings", true),
                ("shuyi_core::grid::Dir", false),
            ]
        );
    }

    #[test]
    fn generics_tuple_fields_and_other_attributes_leave_the_path() {
        let found = types(&listing(&[
            "pub struct shuyi_core::time::Millis(pub u32)",
            "pub struct shuyi_ui::Bag<T: core::ops::Fn(u8) -> u8>",
            "pub struct shuyi_ui::Bag2<T>(pub T) where T: core::clone::Clone",
            "#[repr(u8)] pub enum shuyi_ui::Side",
            "#[repr(u8)] #[non_exhaustive] pub enum shuyi_ui::Mode",
            "pub struct shuyi_ui::Unit;",
        ]));
        assert_eq!(
            paths(&found),
            [
                ("shuyi_core::time::Millis", false),
                ("shuyi_ui::Bag", false),
                ("shuyi_ui::Bag2", false),
                ("shuyi_ui::Side", false),
                ("shuyi_ui::Mode", true),
                ("shuyi_ui::Unit", false),
            ]
        );
    }

    #[test]
    fn what_is_no_struct_or_enum_is_not_read() {
        let found = types(&listing(&[
            "pub trait shuyi_ui::Screen",
            "pub mod shuyi_ui::structs",
            "pub type shuyi_ui::Enum = u8",
            "pub union shuyi_ui::Bits",
            "pub fn shuyi_ui::structure() -> shuyi_ui::Pos",
            "pub shuyi_ui::Pos::enum_like: u8",
            "pub struct_field shuyi_ui::X",
        ]));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_re_exported_type_is_read_at_each_path() {
        let found = types(&listing(&[
            "pub struct shuyi_core::grid::Pos",
            "pub struct shuyi_core::Pos",
        ]));
        assert_eq!(
            paths(&found),
            [("shuyi_core::grid::Pos", false), ("shuyi_core::Pos", false)]
        );
    }

    const LISTED: &str = r#"(crates: {
        "shuyi-core": (plain: ["shuyi_core::grid::Pos"], closed: ["shuyi_core::grid::Dir"]),
    })"#;

    #[test]
    fn a_new_exhaustive_struct_fails_and_names_its_path() {
        let crates = [crate_with("shuyi-core", CORE)];
        let file = r#"(crates: {"shuyi-core": (closed: ["shuyi_core::grid::Dir"])})"#;
        let problems = check(Some(file), None, &crates);
        assert_eq!(
            problems,
            [Problem::Unlisted {
                krate: "shuyi-core".to_string(),
                path: "shuyi_core::grid::Pos".to_string(),
            }]
        );
        let error = error(&problems).unwrap();
        assert!(
            error.contains("shuyi-core: `shuyi_core::grid::Pos` is an exhaustive public type"),
            "{error}"
        );
        assert!(
            error.contains("`#[non_exhaustive]` with a constructor"),
            "{error}"
        );
    }

    #[test]
    fn listed_as_plain_it_passes() {
        let crates = [crate_with("shuyi-core", CORE)];
        assert_eq!(check(Some(LISTED), None, &crates), []);
        assert_eq!(error(&[]), None);
        assert_eq!(section(&[]), "");
    }

    #[test]
    fn no_file_lists_nothing() {
        let crates = [crate_with("shuyi-core", CORE)];
        let problems = check(None, None, &crates);
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn a_stale_path_fails_and_so_does_a_non_exhaustive_one() {
        let crates = [crate_with("shuyi-core", CORE)];
        let file = r#"(crates: {"shuyi-core": (
            plain: ["shuyi_core::grid::Pos", "shuyi_core::grid::Rect"],
            closed: ["shuyi_core::grid::Dir"],
            open: ["shuyi_core::bots::plan::PlanSettings"],
        )})"#;
        let problems = check(Some(file), None, &crates);
        assert_eq!(
            problems,
            [
                Problem::Moved {
                    krate: "shuyi-core".to_string(),
                    path: "shuyi_core::bots::plan::PlanSettings".to_string(),
                },
                Problem::Gone {
                    krate: "shuyi-core".to_string(),
                    path: "shuyi_core::grid::Rect".to_string(),
                },
            ]
        );
        let text = section(&problems);
        assert!(text.contains("**Exhaustive types, fail:**"), "{text}");
        assert!(
            text.contains("`shuyi_core::bots::plan::PlanSettings` is `#[non_exhaustive]` now"),
            "{text}"
        );
        assert!(
            text.contains("`shuyi_core::grid::Rect` is listed in tools/exhaustive.ron but is no"),
            "{text}"
        );
    }

    #[test]
    fn a_path_is_listed_under_its_own_crate() {
        let crates = [crate_with("shuyi-core", CORE), crate_with("shuyi-ui", &[])];
        let file = r#"(crates: {
            "shuyi-core": (closed: ["shuyi_core::grid::Dir"]),
            "shuyi-ui": (plain: ["shuyi_core::grid::Pos"]),
        })"#;
        let problems = check(Some(file), None, &crates);
        assert_eq!(
            problems,
            [
                Problem::Unlisted {
                    krate: "shuyi-core".to_string(),
                    path: "shuyi_core::grid::Pos".to_string(),
                },
                Problem::Gone {
                    krate: "shuyi-ui".to_string(),
                    path: "shuyi_core::grid::Pos".to_string(),
                },
            ]
        );
    }

    #[test]
    fn an_open_path_the_base_lacks_fails_and_one_it_has_passes() {
        let crates = [crate_with("shuyi-core", CORE)];
        let head = r#"(crates: {"shuyi-core": (
            closed: ["shuyi_core::grid::Dir"],
            open: ["shuyi_core::grid::Pos"],
        )})"#;
        let base_had = r#"(crates: {"shuyi-core": (open: ["shuyi_core::grid::Pos"])})"#;
        assert_eq!(check(Some(head), Some(base_had), &crates), []);
        let base_lacked = r#"(crates: {"shuyi-core": (plain: ["shuyi_core::grid::Pos"])})"#;
        let problems = check(Some(head), Some(base_lacked), &crates);
        assert_eq!(
            problems,
            [Problem::NewOpen {
                krate: "shuyi-core".to_string(),
                path: "shuyi_core::grid::Pos".to_string(),
            }]
        );
        assert!(
            error(&problems)
                .unwrap()
                .contains("the `open` list only shrinks"),
            "{problems:?}"
        );
        // A base with no file, or none of this crate, has no `open` list.
        assert_eq!(check(Some(head), None, &crates), []);
        let other = "(crates: {})";
        assert_eq!(check(Some(head), Some(other), &crates).len(), 1);
    }

    #[test]
    fn a_path_listed_twice_or_a_crate_outside_the_catalog_fails() {
        let crates = [crate_with("shuyi-core", CORE)];
        let file = r#"(crates: {
            "shuyi-core": (plain: ["shuyi_core::grid::Pos"], closed: ["shuyi_core::grid::Dir", "shuyi_core::grid::Pos"]),
            "shuyi-gone": (),
        })"#;
        let problems = check(Some(file), None, &crates);
        let error = error(&problems).unwrap();
        assert_eq!(problems.len(), 2, "{error}");
        assert!(
            error.contains("`shuyi-gone` is no crate of `API_CRATES`"),
            "{error}"
        );
        assert!(
            error.contains(
                "`shuyi_core::grid::Pos` is listed twice under `shuyi-core` (plain and closed)"
            ),
            "{error}"
        );
    }

    #[test]
    fn the_private_paths_of_every_crate_are_read() {
        let file = r#"(crates: {
            "shuyi-core": (plain: ["shuyi_core::grid::Pos"], private: ["shuyi_core::Grid", "shuyi_core::grid::Grid"]),
            "shuyi-ui": (private: ["shuyi_ui::audio::Samples"]),
        })"#;
        assert_eq!(
            private(file).into_iter().collect::<Vec<_>>(),
            [
                "shuyi_core::Grid",
                "shuyi_core::grid::Grid",
                "shuyi_ui::audio::Samples"
            ]
        );
        assert!(private("(crates: {\"a\": (wide: [])})").is_empty());
    }

    /// The paths `reasons` fails, each as `(path, problem's name)`.
    fn failed(file: &str, base: Option<&str>) -> Vec<(String, &'static str)> {
        reasons(Some(file), base)
            .into_iter()
            .map(|problem| match problem {
                Problem::NoReason { path, .. } => (path, "no reason"),
                Problem::NewlyUnargued { path, .. } => (path, "newly unargued"),
                other => panic!("{other:?}"),
            })
            .collect()
    }

    fn no_reason(paths: &[&str]) -> Vec<(String, &'static str)> {
        paths
            .iter()
            .map(|path| ((*path).to_string(), "no reason"))
            .collect()
    }

    #[test]
    fn an_argued_path_with_no_comment_fails_in_each_kind() {
        let bare = r#"(crates: {"shuyi-core": (
            plain: ["shuyi_core::Pos"],
            closed: ["shuyi_core::Dir"],
            private: ["shuyi_core::Grid"],
        )})"#;
        let problems = reasons(Some(bare), None);
        assert_eq!(
            problems,
            [
                ("plain", "shuyi_core::Pos"),
                ("closed", "shuyi_core::Dir"),
                ("private", "shuyi_core::Grid"),
            ]
            .map(|(kind, path)| Problem::NoReason {
                krate: "shuyi-core".to_string(),
                kind: kind.to_string(),
                path: path.to_string(),
            })
        );
        let error = error(&problems).unwrap();
        assert!(
            error.contains(
                "shuyi-core: `shuyi_core::Dir` is listed `closed` in tools/exhaustive.ron with \
                 no `//` comment saying why it can't grow"
            ),
            "{error}"
        );
        let argued = r#"(crates: {"shuyi-core": (
            plain: [
                // Its two fields are its whole meaning.
                "shuyi_core::Pos",
            ],
            closed: [
                // The four directions of a square grid.
                "shuyi_core::Dir",
            ],
            private: [
                // A private field: no game builds it by literal.
                "shuyi_core::Grid",
            ],
        )})"#;
        assert_eq!(reasons(Some(argued), None), []);
        assert_eq!(reasons(None, Some(bare)), []);
    }

    #[test]
    fn an_open_path_needs_no_reason() {
        let file = r#"(crates: {"shuyi-core": (open: ["shuyi_core::Report"])})"#;
        assert_eq!(reasons(Some(file), None), []);
    }

    #[test]
    fn a_comment_covers_its_group_up_to_a_blank_line_a_new_comment_or_the_end() {
        let file = r#"(crates: {
            "shuyi-ui": (
                plain: ["shuyi_ui::Ash",
                    // Units: no field to grow.
                    "shuyi_ui::Birch", "shuyi_ui::Cedar",
                    "shuyi_ui::Dogwood",

                    "shuyi_ui::Elm",
                    // A value
                    // over two lines.
                    "shuyi_ui::Fir",
                    //
                    "shuyi_ui::Gum", // A comment at a line's end covers nothing.
                    "shuyi_ui::Hazel",
                ],
                closed: [
                    "shuyi_ui::Ivy", /* Nor does a block comment. */ "shuyi_ui::Juniper",
                ],
            ),
            "shuyi-net": (plain: ["shuyi_net::Kauri"]),
        })"#;
        assert_eq!(
            failed(file, None),
            no_reason(&[
                "shuyi_ui::Ash",
                "shuyi_ui::Elm",
                "shuyi_ui::Gum",
                "shuyi_ui::Hazel",
                "shuyi_ui::Ivy",
                "shuyi_ui::Juniper",
                "shuyi_net::Kauri",
            ])
        );
        let crates: BTreeSet<String> = entries(file).into_iter().map(|e| e.krate).collect();
        assert_eq!(
            crates.into_iter().collect::<Vec<_>>(),
            ["shuyi-net", "shuyi-ui"]
        );
    }

    #[test]
    fn a_list_on_one_line_reads_as_one_over_many() {
        let one = r#"(crates: {"shuyi-core": (plain: ["shuyi_core::Pos", "shuyi_core::Rect"], closed: ["shuyi_core::Dir"])})"#;
        assert_eq!(
            failed(one, None),
            no_reason(&["shuyi_core::Pos", "shuyi_core::Rect", "shuyi_core::Dir"])
        );
        let many = "(crates: {\"shuyi-core\": (plain: [\n// Plain values.\n\"shuyi_core::Pos\", \
                    \"shuyi_core::Rect\"], closed: [\"shuyi_core::Dir\"])})";
        assert_eq!(failed(many, None), no_reason(&["shuyi_core::Dir"]));
    }

    #[test]
    fn a_nested_block_comment_hides_the_line_comments_in_it() {
        let file = "(crates: {\"shuyi-core\": (plain: [\n    /* outer /* inner */\n    // \
                    Unit type.\n    */\n    \"shuyi_core::Pos\",\n])})";
        ron::from_str::<Listed>(file).unwrap();
        assert_eq!(failed(file, None), no_reason(&["shuyi_core::Pos"]));
        // One never closed runs to the end of the text.
        assert_eq!(block_comment_len("/* a /* b */ c"), "/* a /* b */ c".len());
        assert_eq!(block_comment_len("/* a */ b"), "/* a */".len());
    }

    #[test]
    fn a_comment_between_a_kind_and_its_list_hides_neither() {
        let file = "(crates: {\"shuyi-core\": // the core\n    (plain: // values\n    \
                    [\"shuyi_core::Pos\"])})";
        ron::from_str::<Listed>(file).unwrap();
        let read = entries(file);
        assert_eq!(read.len(), 1, "{read:?}");
        assert_eq!(read[0].krate, "shuyi-core");
        assert_eq!(failed(file, None), no_reason(&["shuyi_core::Pos"]));
        // A comment on its own line before the `[` is outside the list: no
        // reason for what is in it.
        let before = "(crates: {\"shuyi-core\": (plain:\n    // Its fields are its whole \
                      meaning.\n    [\"shuyi_core::Pos\"])})";
        ron::from_str::<Listed>(before).unwrap();
        assert_eq!(failed(before, None), no_reason(&["shuyi_core::Pos"]));
    }

    #[test]
    fn a_line_with_a_block_comment_is_no_blank_line() {
        let file = "(crates: {\"shuyi-core\": (plain: [\n    // Its fields are its whole \
                    meaning.\n    /* note */\n    \"shuyi_core::Pos\",\n    /* a\n    b */\n    \
                    \"shuyi_core::Rect\",\n\n    /* after a blank line */\n    \
                    \"shuyi_core::Size\",\n])})";
        ron::from_str::<Listed>(file).unwrap();
        assert_eq!(failed(file, None), no_reason(&["shuyi_core::Size"]));
    }

    #[test]
    fn the_marker_covers_only_what_the_base_had_marked() {
        let head = r#"(crates: {"shuyi-core": (plain: [
            // Not argued yet (ADR-0209): 3934 gives each a reason.
            "shuyi_core::Pos", "shuyi_core::Rect",
        ])})"#;
        let marked = head;
        let bare = r#"(crates: {"shuyi-core": (plain: ["shuyi_core::Pos", "shuyi_core::Rect"])})"#;
        // A base from before the check: one path bare, the other under what
        // it read as a reason.
        let before = r#"(crates: {"shuyi-core": (plain: [
            // Its two fields are its whole meaning.
            "shuyi_core::Pos",
        ], closed: ["shuyi_core::Dir"])})"#;
        for base in [None, Some(marked), Some(bare), Some(before)] {
            assert_eq!(reasons(Some(head), base), [], "{base:?}");
        }
        let argued = r#"(crates: {"shuyi-core": (
            plain: [
                // Its two fields are its whole meaning.
                "shuyi_core::Pos",
            ],
            open: ["shuyi_core::Rect"],
        )})"#;
        let problems = reasons(Some(head), Some(argued));
        assert_eq!(
            failed(head, Some(argued)),
            [
                ("shuyi_core::Pos".to_string(), "newly unargued"),
                ("shuyi_core::Rect".to_string(), "newly unargued"),
            ]
        );
        let error = error(&problems).unwrap();
        assert!(
            error.contains("is under `// Not argued yet`") && error.contains("only shrinks"),
            "{error}"
        );
        let lacked = r#"(crates: {"shuyi-core": (plain: [
            // Not argued yet (ADR-0209): 3934 gives each a reason.
            "shuyi_core::Pos",
        ])})"#;
        assert_eq!(
            failed(head, Some(lacked)),
            [("shuyi_core::Rect".to_string(), "newly unargued")]
        );
        // The same path under another crate is another entry.
        let elsewhere = r#"(crates: {"shuyi-ui": (plain: [
            // Not argued yet (ADR-0209): 3936 gives each a reason.
            "shuyi_core::Pos", "shuyi_core::Rect",
        ])})"#;
        assert_eq!(failed(head, Some(elsewhere)).len(), 2);
    }

    #[test]
    fn the_real_file_gives_every_argued_path_a_reason() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../tools/exhaustive.ron");
        let file = std::fs::read_to_string(path).unwrap();
        ron::from_str::<Listed>(&file).unwrap();
        let problems = reasons(Some(&file), Some(&file));
        assert_eq!(problems, [], "{}", error(&problems).unwrap_or_default());
        let listed = ron::from_str::<Listed>(&file).unwrap();
        let paths: usize = listed
            .crates
            .values()
            .map(|kinds| kinds.each().count())
            .sum();
        assert_eq!(entries(&file).len(), paths, "the reader reads every path");
    }

    #[test]
    fn a_file_that_does_not_parse_fails() {
        for (head, base, starts) in [
            ("(crates: {\"a\": (wide: [])})", None, FILE.to_string()),
            (
                "(crates: {})",
                Some("(kinds: 1)"),
                format!("the base's {FILE}"),
            ),
        ] {
            let problems = check(Some(head), base, &[]);
            assert!(
                matches!(&problems[..], [Problem::File(why)] if why.starts_with(&starts)),
                "{problems:?}"
            );
        }
    }
}

//! The rule against neighbouring numbers (ticket 3503, ADR-0151): a
//! constructor of a type that can grow takes no two neighbouring arguments a
//! caller could swap without a word.
//!
//! A literal names each field; a constructor names none, so
//! `PlanSettings::new(4, 8, 2, 16, 10)` reads nothing, and two of its numbers
//! can swap and still compile. The check reads the head's listing of each
//! crate (`cargo-public-api`, which shows argument types but not their names)
//! and finds each `pub fn` of a `#[non_exhaustive]` type, or of a type
//! `tools/exhaustive.ron` lists as `private` (ADR-0039 kind 8, built only
//! through its functions), that returns `Self`, `Result<Self, _>` or
//! `Option<Self>` (or the same with the type's own path), takes no receiver,
//! and takes two neighbouring integers (of any widths), two floats, two
//! `bool`s, or two tuples of one type (ticket 3556 added the results, the
//! options, the `private` types and the `bool`s). Each must be in [`FILE`] with why it may
//! stay (a width then a height), and each entry there must still be such a
//! constructor: a stale one fails too.
//!
//! The listing lines of a type's block follow its `pub struct` or `pub enum`
//! line, and a type re-exported at another path is listed again there with
//! its methods at the path that defines them: a function belongs to the type
//! whose block it is in.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;

use serde::Deserialize;

use super::CrateApi;

/// The constructors allowed to break the rule, each with why.
pub const FILE: &str = "tools/constructors.ron";

/// A `pub fn` of a struct or an enum that returns `Self` (or a `Result` or
/// an `Option` of it) and takes no receiver, as the listing shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Constructor {
    /// Its path, without generic arguments
    /// (`shuyi_assets::audio::MusicSwitch::new`).
    pub path: String,
    /// The paths of the types whose blocks list it: the type's own, and each
    /// re-export's (`shuyi_assets::MusicSwitch`).
    pub owners: Vec<String>,
    /// Whether one of those blocks is a `#[non_exhaustive]` type's.
    pub growing: bool,
    /// Its listing line.
    pub line: String,
    /// The first two neighbouring arguments a caller could swap, if it takes
    /// two: their types, and what they are (`integers`, `floats`, `bools`, `tuples`).
    pub pair: Option<Pair>,
}

/// Two neighbouring arguments a caller could swap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pair {
    pub first: String,
    pub second: String,
    pub kind: &'static str,
}

/// The constructors of `listing`'s structs and enums, in its order, each
/// path once with every block that lists it. [`check`] judges those of a
/// `#[non_exhaustive]` type or a `private` one.
pub fn constructors(listing: &[String]) -> Vec<Constructor> {
    let mut found: Vec<Constructor> = Vec::new();
    let mut at: BTreeMap<String, usize> = BTreeMap::new();
    // The open block's type: its path, and whether it is `#[non_exhaustive]`.
    let mut owner: Option<(String, bool)> = None;
    for line in listing {
        if let Some(header) = type_header(line) {
            owner = header
                .is_type()
                .then(|| (header.path().to_string(), header.growing));
            continue;
        }
        let Some((owner, growing)) = &owner else {
            continue;
        };
        let Some(function) = function(line) else {
            continue;
        };
        if function.args.first().is_some_and(|arg| is_receiver(arg)) || !function.returns_self {
            continue;
        }
        if let Some(&index) = at.get(&function.path) {
            let known = &mut found[index];
            known.growing |= growing;
            if !known.owners.contains(owner) {
                known.owners.push(owner.clone());
            }
            continue;
        }
        at.insert(function.path.clone(), found.len());
        found.push(Constructor {
            pair: neighbours(&function.args),
            path: function.path,
            owners: vec![owner.clone()],
            growing: *growing,
            line: line.clone(),
        });
    }
    found
}

/// A listing line that opens a block, read by [`type_header`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Header<'a> {
    /// What it opens: `struct`, `enum`, `union`, `trait`, `mod`, `type`,
    /// `macro` or `static`.
    pub(super) word: &'static str,
    /// The line after that word: the item's path, then its generics, its
    /// tuple fields or its type.
    pub(super) rest: &'a str,
    /// Whether one of the attributes before `pub` is `#[non_exhaustive]`.
    pub(super) growing: bool,
}

impl<'a> Header<'a> {
    /// Whether it opens a struct or an enum's block.
    pub(super) fn is_type(&self) -> bool {
        matches!(self.word, "struct" | "enum")
    }

    /// The item's path, up to its generics (`<`), its tuple fields (`(`) or
    /// the end of the line.
    pub(super) fn path(&self) -> &'a str {
        let end = self
            .rest
            .find(|c: char| matches!(c, '<' | '(' | ';' | '{') || c.is_whitespace())
            .unwrap_or(self.rest.len());
        &self.rest[..end]
    }
}

/// `line` as the line that opens a block: any attributes (`#[…] `) before
/// `pub`, then the item's word. `None` for a line inside a block.
pub(super) fn type_header(line: &str) -> Option<Header<'_>> {
    let mut rest = line;
    let mut growing = false;
    while let Some(attribute) = rest.strip_prefix("#[") {
        let end = attribute.find("] ")?;
        growing |= &attribute[..end] == "non_exhaustive";
        rest = &attribute[end + 2..];
    }
    let rest = rest.strip_prefix("pub ")?;
    [
        "struct", "enum", "union", "trait", "mod", "type", "macro", "static",
    ]
    .into_iter()
    .find_map(|word| {
        let after = rest.strip_prefix(word)?.strip_prefix(' ')?;
        Some(Header {
            word,
            rest: after,
            growing,
        })
    })
}

/// A function's listing line, read.
struct Function {
    path: String,
    args: Vec<String>,
    returns_self: bool,
}

/// `line` as a `pub fn`: its path without generics, its arguments' types,
/// and whether it returns `Self` (or its own type's path), or a `Result` or
/// an `Option` of it.
fn function(line: &str) -> Option<Function> {
    let mut rest = line.strip_prefix("pub ")?;
    for word in ["const ", "async ", "unsafe ", "extern \"C\" "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    let rest = rest.strip_prefix("fn ")?;
    let open = top_level(rest, '(')?;
    let close = open + closing(&rest[open..])?;
    let path = without_generics(&rest[..open]);
    let args = split_args(&rest[open + 1..close]);
    let after = rest[close + 1..].trim_start();
    let returned = after.strip_prefix("-> ").map(|ret| {
        let end = ret.find(" where ").unwrap_or(ret.len());
        ret[..end].trim()
    });
    let own_type = path.rsplit_once("::").map(|(owner, _)| owner);
    let is_self = |ret: &str| ret == "Self" || Some(without_generics(ret).as_str()) == own_type;
    let returns_self =
        returned.is_some_and(|ret| is_self(ret) || wrapped(ret).is_some_and(|held| is_self(&held)));
    Some(Function {
        path,
        args,
        returns_self,
    })
}

/// What a `Result<T, _>` or an `Option<T>` (at any path) holds: `T`.
fn wrapped(ret: &str) -> Option<String> {
    let open = ret.find('<')?;
    let name = ret[..open].rsplit("::").next()?;
    if !matches!(name, "Result" | "Option") || !ret.ends_with('>') {
        return None;
    }
    split_args(&ret[open + 1..ret.len() - 1]).into_iter().next()
}

/// Each character of `text` with its byte offset and whether it opens
/// (`Some(true)`) or closes (`Some(false)`) a bracket of `brackets`: the `>`
/// of an arrow (`Fn(u32) -> u32`) closes nothing.
fn brackets<'a>(
    text: &'a str,
    brackets: &'a [(char, char)],
) -> impl Iterator<Item = (usize, char, Option<bool>)> + 'a {
    let mut previous = ' ';
    text.char_indices().map(move |(at, c)| {
        let arrow = c == '>' && previous == '-';
        previous = c;
        let bracket = if brackets.iter().any(|(open, _)| *open == c) {
            Some(true)
        } else if !arrow && brackets.iter().any(|(_, close)| *close == c) {
            Some(false)
        } else {
            None
        };
        (at, c, bracket)
    })
}

const ANGLES: &[(char, char)] = &[('<', '>')];
const ALL: &[(char, char)] = &[('(', ')'), ('<', '>'), ('[', ']')];

/// The byte offset of the first `wanted` outside any `<…>`.
fn top_level(text: &str, wanted: char) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, c, bracket) in brackets(text, ANGLES) {
        match bracket {
            Some(true) => depth += 1,
            Some(false) => depth = depth.saturating_sub(1),
            None if c == wanted && depth == 0 => return Some(at),
            None => {}
        }
    }
    None
}

/// The byte offset of the `)` that closes the `(` `text` starts with.
fn closing(text: &str) -> Option<usize> {
    let mut depth = 0_usize;
    for (at, c) in text.char_indices() {
        match c {
            '(' => depth += 1,
            ')' => {
                depth -= 1;
                if depth == 0 {
                    return Some(at);
                }
            }
            _ => {}
        }
    }
    None
}

/// `path` with every `<…>` taken out: `shuyi_ui::Bag<T>::new` is
/// `shuyi_ui::Bag::new`.
fn without_generics(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    let mut depth = 0_usize;
    for (_, c, bracket) in brackets(path, ANGLES) {
        match bracket {
            Some(true) => depth += 1,
            Some(false) => depth = depth.saturating_sub(1),
            None if depth == 0 => out.push(c),
            None => {}
        }
    }
    out.trim().to_string()
}

/// The arguments of an argument list, split at its top-level commas.
fn split_args(list: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut depth = 0_usize;
    let mut start = 0;
    for (at, c, bracket) in brackets(list, ALL) {
        match bracket {
            Some(true) => depth += 1,
            Some(false) => depth = depth.saturating_sub(1),
            None if c == ',' && depth == 0 => {
                args.push(list[start..at].trim().to_string());
                start = at + 1;
            }
            None => {}
        }
    }
    let tail = list[start..].trim();
    if !tail.is_empty() {
        args.push(tail.to_string());
    }
    args
}

/// Whether an argument is a receiver: `self`, `&self`, `&mut self`, or
/// `self: <type>`.
fn is_receiver(arg: &str) -> bool {
    let arg = arg.strip_prefix("mut ").unwrap_or(arg);
    arg == "self" || arg.starts_with("self:") || (arg.starts_with('&') && arg.ends_with("self"))
}

const INTEGERS: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize", "i8", "i16", "i32", "i64", "i128", "isize",
];
const FLOATS: &[&str] = &["f32", "f64"];

/// What a caller could swap `first` with, if `second` is one: two integers
/// of any widths, two floats, two `bool`s, or two tuples of one type.
fn swappable(first: &str, second: &str) -> Option<&'static str> {
    if INTEGERS.contains(&first) && INTEGERS.contains(&second) {
        Some("integers")
    } else if FLOATS.contains(&first) && FLOATS.contains(&second) {
        Some("floats")
    } else if first == "bool" && second == "bool" {
        Some("bools")
    } else if first.starts_with('(') && first != "()" && first == second {
        Some("tuples")
    } else {
        None
    }
}

/// The first two neighbouring arguments of `args` a caller could swap.
fn neighbours(args: &[String]) -> Option<Pair> {
    args.windows(2).find_map(|pair| {
        swappable(&pair[0], &pair[1]).map(|kind| Pair {
            first: pair[0].clone(),
            second: pair[1].clone(),
            kind,
        })
    })
}

/// [`FILE`], as read.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Allowed {
    allowed: Vec<Entry>,
}

/// One constructor allowed to break the rule.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Entry {
    /// Its path in the listing, without generic arguments.
    path: String,
    /// Why it may stay ("a width then a height").
    why: String,
}

/// What the check found wrong.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problem {
    /// [`FILE`] didn't parse, or an entry is wrong (no reason, listed twice).
    File(String),
    /// A constructor breaks the rule and isn't listed.
    Breaks {
        krate: String,
        constructor: Constructor,
    },
    /// A listed path is a constructor that no longer breaks the rule.
    Mended(String),
    /// A listed path is no constructor of a growing type in any listing.
    Gone(String),
}

/// The problems of `crates`' constructors against `file`, the text of
/// [`FILE`] (`None`: there is none, and nothing is allowed). A constructor is
/// judged when its type is `#[non_exhaustive]` or one of `private`'s paths
/// (the `private` types of `tools/exhaustive.ron`, read by
/// [`super::exhaustive::private`]).
pub fn check(file: Option<&str>, private: &BTreeSet<String>, crates: &[CrateApi]) -> Vec<Problem> {
    let mut problems = Vec::new();
    let entries = match file.map(ron::from_str::<Allowed>) {
        None => Vec::new(),
        Some(Ok(allowed)) => allowed.allowed,
        Some(Err(e)) => return vec![Problem::File(format!("{FILE}: {e}"))],
    };
    let mut allowed: BTreeMap<&str, &str> = BTreeMap::new();
    for entry in &entries {
        if entry.why.trim().is_empty() {
            problems.push(Problem::File(format!(
                "{FILE}: `{}` has no reason: say why it may stay",
                entry.path
            )));
        }
        if allowed.insert(&entry.path, &entry.why).is_some() {
            problems.push(Problem::File(format!(
                "{FILE}: `{}` is listed twice",
                entry.path
            )));
        }
    }
    // Each constructor's path, and whether any listing of it breaks the rule.
    let mut found: BTreeMap<&str, bool> = BTreeMap::new();
    for krate in crates {
        for constructor in &krate.constructors {
            if !constructor.growing && !constructor.owners.iter().any(|o| private.contains(o)) {
                continue;
            }
            let breaks = found.entry(&constructor.path).or_insert(false);
            *breaks |= constructor.pair.is_some();
            if constructor.pair.is_some() && !allowed.contains_key(constructor.path.as_str()) {
                problems.push(Problem::Breaks {
                    krate: krate.name.clone(),
                    constructor: constructor.clone(),
                });
            }
        }
    }
    for path in allowed.keys() {
        match found.get(path) {
            Some(true) => {}
            Some(false) => problems.push(Problem::Mended((*path).to_string())),
            None => problems.push(Problem::Gone((*path).to_string())),
        }
    }
    problems
}

impl Problem {
    /// The problem, in a line or two.
    fn describe(&self) -> String {
        match self {
            Self::File(why) => why.clone(),
            Self::Breaks { krate, constructor } => {
                let pair = constructor.pair.as_ref().map_or_else(String::new, |pair| {
                    format!(
                        " takes two neighbouring {} (`{}, {}`)",
                        pair.kind, pair.first, pair.second
                    )
                });
                format!(
                    "{krate}: `{}`{pair}\n    {}",
                    constructor.path, constructor.line
                )
            }
            Self::Mended(path) => format!(
                "`{path}` is listed in {FILE} but no longer takes two neighbouring numbers, `bool`s or \
                 tuples: take its entry out"
            ),
            Self::Gone(path) => format!(
                "`{path}` is listed in {FILE} but is no constructor of a `#[non_exhaustive]` \
                 or `private` type in any listing: take its entry out, or write its new path"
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
        "{} problem(s) with constructors that take two neighbouring numbers (ADR-0151):\n\
         {text}A caller can swap two such arguments without a word. Name them: a named \
         constructor (`MusicSwitch::crossfade`), a `with_<field>`, or a plain value whose \
         fields name them. Where the order is the meaning (a width then a height), list the \
         path in {FILE} with why.",
        problems.len()
    ))
}

/// The summary's section for `problems`: nothing when there are none.
pub fn section(problems: &[Problem]) -> String {
    if problems.is_empty() {
        return String::new();
    }
    let mut out = String::from("\n**Constructors, fail:**\n\n");
    for problem in problems {
        let _ = writeln!(
            out,
            "- {}",
            problem.describe().replace("\n    ", " — listed as: ")
        );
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

    fn none() -> BTreeSet<String> {
        BTreeSet::new()
    }

    /// The constructors of `lines` that [`check`] judges, with `private`
    /// as `tools/exhaustive.ron`'s `private` paths.
    fn judged(lines: &[&str], private: &[&str]) -> Vec<(String, Option<&'static str>)> {
        let private: BTreeSet<String> = private.iter().map(|p| (*p).to_string()).collect();
        constructors(&listing(lines))
            .into_iter()
            .filter(|c| c.growing || c.owners.iter().any(|o| private.contains(o)))
            .map(|c| (c.path, c.pair.map(|pair| pair.kind)))
            .collect()
    }

    const SWITCH: &[&str] = &[
        "#[non_exhaustive] pub struct shuyi_assets::audio::MusicSwitch",
        "pub shuyi_assets::audio::MusicSwitch::in_ms: u32",
        "impl shuyi_assets::audio::MusicSwitch",
        "pub const fn shuyi_assets::audio::MusicSwitch::new(u32, u32, bool) -> Self",
        "pub const fn shuyi_assets::audio::MusicSwitch::crossfade(u32) -> Self",
    ];

    fn paths(found: &[Constructor]) -> Vec<(&str, Option<&'static str>)> {
        found
            .iter()
            .map(|c| (c.path.as_str(), c.pair.as_ref().map(|pair| pair.kind)))
            .collect()
    }

    #[test]
    fn two_integers_break_the_rule_and_one_does_not() {
        assert_eq!(
            paths(&constructors(&listing(SWITCH))),
            [
                ("shuyi_assets::audio::MusicSwitch::new", Some("integers")),
                ("shuyi_assets::audio::MusicSwitch::crossfade", None),
            ]
        );
    }

    #[test]
    fn integers_of_mixed_widths_break_it() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_assets::audio::MusicCue",
            "pub fn shuyi_assets::audio::MusicCue::new(alloc::string::String, u8, u32, \
             shuyi_assets::audio::CreditRef) -> Self",
        ]));
        let pair = found[0].pair.clone().unwrap();
        assert_eq!((pair.first.as_str(), pair.second.as_str()), ("u8", "u32"));
        assert_eq!(pair.kind, "integers");
    }

    #[test]
    fn two_floats_and_two_tuples_of_one_type_break_it() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Clock",
            "pub fn shuyi_ui::Clock::new(u32, f32, f64) -> Self",
            "#[non_exhaustive] pub struct shuyi_ui::input::pad::PadState",
            "pub fn shuyi_ui::input::pad::PadState::new(u32, (f32, f32), (f32, f32)) -> Self",
            "pub fn shuyi_ui::input::pad::PadState::mixed((f32, f32), (i32, i32)) -> Self",
        ]));
        assert_eq!(
            paths(&found),
            [
                ("shuyi_ui::Clock::new", Some("floats")),
                ("shuyi_ui::input::pad::PadState::new", Some("tuples")),
                ("shuyi_ui::input::pad::PadState::mixed", None),
            ]
        );
    }

    #[test]
    fn two_bools_break_it_and_a_bool_beside_an_integer_does_not() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Flags",
            "pub fn shuyi_ui::Flags::new(u8, bool, bool) -> Self",
            "pub fn shuyi_ui::Flags::one(bool, u8, bool) -> core::option::Option<Self>",
        ]));
        assert_eq!(
            paths(&found),
            [
                ("shuyi_ui::Flags::new", Some("bools")),
                ("shuyi_ui::Flags::one", None),
            ]
        );
    }

    #[test]
    fn an_integer_beside_a_float_or_a_string_does_not() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Mix",
            "pub fn shuyi_ui::Mix::new(u32, f32, &str, &str, u8) -> Self",
        ]));
        assert_eq!(paths(&found), [("shuyi_ui::Mix::new", None)]);
    }

    #[test]
    fn a_self_method_is_no_constructor() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Mix",
            "pub const fn shuyi_ui::Mix::with_gain(self, u8) -> Self",
            "pub fn shuyi_ui::Mix::scaled(&self, u32, u32) -> Self",
            "pub fn shuyi_ui::Mix::grow(&mut self, u32, u32) -> Self",
            "pub fn shuyi_ui::Mix::boxed(self: alloc::boxed::Box<Self>, u32, u32) -> Self",
        ]));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn what_does_not_return_self_is_no_constructor() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Mix",
            "pub fn shuyi_ui::Mix::area(u32, u32) -> u32",
            "pub fn shuyi_ui::Mix::parse(u32, u32) -> core::option::Option<u32>",
            "pub fn shuyi_ui::Mix::split(u32, u32) -> core::result::Result<u32, Self>",
            "pub fn shuyi_ui::Mix::pair(u32, u32) -> (Self, Self)",
            "pub fn shuyi_ui::Mix::many(u32, u32) -> alloc::vec::Vec<Self>",
            "pub fn shuyi_ui::Mix::nothing(u32, u32)",
        ]));
        assert!(found.is_empty(), "{found:?}");
    }

    #[test]
    fn a_result_or_an_option_of_self_is_a_constructor() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_assets::wave::Format",
            "pub fn shuyi_assets::wave::Format::new(u32, u32, shuyi_assets::wave::Limits) -> \
             core::result::Result<Self, shuyi_assets::wave::FormatError>",
            "pub fn shuyi_assets::wave::Format::parse(u16, u16) -> core::option::Option<Self>",
            "pub fn shuyi_assets::wave::Format::own(f32, f32) -> \
             core::result::Result<shuyi_assets::wave::Format, alloc::string::String>",
            "pub fn shuyi_assets::wave::Format::own_opt((u8, u8), (u8, u8)) -> \
             core::option::Option<shuyi_assets::wave::Format>",
            "pub fn shuyi_assets::wave::Format::alias(u32, u32) -> crate::Result<Self>",
        ]));
        assert_eq!(
            paths(&found),
            [
                ("shuyi_assets::wave::Format::new", Some("integers")),
                ("shuyi_assets::wave::Format::parse", Some("integers")),
                ("shuyi_assets::wave::Format::own", Some("floats")),
                ("shuyi_assets::wave::Format::own_opt", Some("tuples")),
                ("shuyi_assets::wave::Format::alias", Some("integers")),
            ]
        );
    }

    #[test]
    fn a_result_of_self_without_a_pair_passes() {
        let crates = [crate_with(
            "shuyi-assets",
            &[
                "#[non_exhaustive] pub struct shuyi_assets::wave::Span",
                "pub fn shuyi_assets::wave::Span::starting(u64, bool) -> \
                 core::result::Result<Self, shuyi_assets::wave::SpanError>",
                "pub fn shuyi_assets::wave::Span::parse(&str) -> core::option::Option<Self>",
            ],
        )];
        let found = &crates[0].constructors;
        assert_eq!(
            paths(found)
                .iter()
                .filter(|(_, pair)| pair.is_some())
                .count(),
            0
        );
        assert_eq!(found.len(), 2);
        assert_eq!(check(None, &none(), &crates), []);
    }

    #[test]
    fn a_private_types_constructor_is_judged_and_an_unlisted_exhaustive_ones_is_not() {
        let lines = [
            "pub struct shuyi_core::grid::Grid<T>",
            "impl<T> shuyi_core::grid::Grid<T>",
            "pub fn shuyi_core::grid::Grid<T>::from_cells(u16, u16, alloc::vec::Vec<T>) -> \
             core::result::Result<Self, shuyi_core::grid::GridSizeError>",
            "pub fn shuyi_core::grid::Grid<T>::filled(u16, u16, T) -> Self",
            "pub struct shuyi_core::Grid<T>",
            "pub fn shuyi_core::grid::Grid<T>::from_cells(u16, u16, alloc::vec::Vec<T>) -> \
             core::result::Result<Self, shuyi_core::grid::GridSizeError>",
            "pub struct shuyi_core::grid::Pos",
            "pub const fn shuyi_core::grid::Pos::new(i32, i32) -> Self",
        ];
        // Not private: neither is judged.
        assert_eq!(judged(&lines, &[]), []);
        // Private at either of its paths: each of its constructors is.
        for path in ["shuyi_core::grid::Grid", "shuyi_core::Grid"] {
            let want: Vec<(String, Option<&str>)> = if path == "shuyi_core::Grid" {
                vec![(
                    "shuyi_core::grid::Grid::from_cells".to_string(),
                    Some("integers"),
                )]
            } else {
                vec![
                    (
                        "shuyi_core::grid::Grid::from_cells".to_string(),
                        Some("integers"),
                    ),
                    (
                        "shuyi_core::grid::Grid::filled".to_string(),
                        Some("integers"),
                    ),
                ]
            };
            assert_eq!(judged(&lines, &[path]), want, "{path}");
        }
        let crates = [crate_with("shuyi-core", &lines)];
        let private: BTreeSet<String> = ["shuyi_core::grid::Grid".to_string()].into();
        let problems = check(None, &private, &crates);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert!(
            error(&problems)
                .unwrap()
                .contains("`shuyi_core::grid::Grid::from_cells` takes two neighbouring integers"),
            "{problems:?}"
        );
        // An entry for an exhaustive type that isn't private is no constructor
        // the check judges.
        let file = r#"(allowed: [(path: "shuyi_core::grid::Pos::new", why: "an x then a y")])"#;
        assert_eq!(
            check(Some(file), &none(), &crates),
            [Problem::Gone("shuyi_core::grid::Pos::new".to_string())]
        );
    }

    #[test]
    fn a_constructor_naming_its_own_type_returns_self() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_ui::Bag<T>",
            "pub fn shuyi_ui::Bag<T>::new(u32, u32) -> shuyi_ui::Bag<T>",
        ]));
        assert_eq!(paths(&found), [("shuyi_ui::Bag::new", Some("integers"))]);
    }

    #[test]
    fn generics_leave_the_path() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_core::ease::Tween<T, E>",
            "impl<T, E> shuyi_core::ease::Tween<T, E>",
            "pub const fn shuyi_core::ease::Tween<T, E>::new<F: core::ops::Fn(u32) -> u32>\
             (T, impl core::ops::Fn(u8, u8) -> u8, u32, u32) -> Self where E: core::clone::Clone",
        ]));
        assert_eq!(
            paths(&found),
            [("shuyi_core::ease::Tween::new", Some("integers"))]
        );
    }

    #[test]
    fn a_constructor_of_an_exhaustive_type_passes() {
        let lines = [
            "pub struct shuyi_core::grid::Pos",
            "pub const fn shuyi_core::grid::Pos::new(i32, i32) -> Self",
            "#[non_exhaustive] pub enum shuyi_core::Kind",
            "pub shuyi_core::Kind::Strike",
            "pub fn shuyi_core::Kind::of(u8, u8) -> Self",
            "pub trait shuyi_core::Rule",
            "pub fn shuyi_core::Rule::make(u8, u8) -> Self",
        ];
        assert_eq!(
            judged(&lines, &[]),
            [("shuyi_core::Kind::of".to_string(), Some("integers"))]
        );
        // A trait's function is never read, private or not.
        assert!(
            constructors(&listing(&lines))
                .iter()
                .all(|c| c.path != "shuyi_core::Rule::make")
        );
    }

    #[test]
    fn a_re_exported_type_is_listed_once() {
        let found = constructors(&listing(&[
            "#[non_exhaustive] pub struct shuyi_core::threat::Strike",
            "pub const fn shuyi_core::threat::Strike::new(i64, i64, i64) -> Self",
            "#[non_exhaustive] pub struct shuyi_core::Strike",
            "pub const fn shuyi_core::threat::Strike::new(i64, i64, i64) -> Self",
        ]));
        assert_eq!(found.len(), 1);
        assert_eq!(
            found[0].owners,
            ["shuyi_core::threat::Strike", "shuyi_core::Strike"]
        );
    }

    #[test]
    fn an_unlisted_break_names_its_path() {
        let crates = [crate_with("shuyi-assets", SWITCH)];
        let problems = check(None, &none(), &crates);
        assert_eq!(problems.len(), 1, "{problems:?}");
        let error = error(&problems).unwrap();
        assert!(
            error.contains(
                "shuyi-assets: `shuyi_assets::audio::MusicSwitch::new` takes two \
                            neighbouring integers (`u32, u32`)"
            ),
            "{error}"
        );
    }

    #[test]
    fn a_listed_entry_passes() {
        let crates = [crate_with("shuyi-assets", SWITCH)];
        let file = r#"(allowed: [
            (path: "shuyi_assets::audio::MusicSwitch::new", why: "a fade out, then in"),
        ])"#;
        assert_eq!(check(Some(file), &none(), &crates), []);
        assert_eq!(error(&[]), None);
        assert_eq!(section(&[]), "");
    }

    #[test]
    fn a_stale_entry_fails() {
        let crates = [crate_with("shuyi-assets", SWITCH)];
        let file = r#"(allowed: [
            (path: "shuyi_assets::audio::MusicSwitch::new", why: "a fade out, then in"),
            (path: "shuyi_assets::audio::MusicSwitch::crossfade", why: "one number"),
            (path: "shuyi_assets::audio::Fade::new", why: "gone"),
        ])"#;
        assert_eq!(
            check(Some(file), &none(), &crates),
            [
                Problem::Gone("shuyi_assets::audio::Fade::new".to_string()),
                Problem::Mended("shuyi_assets::audio::MusicSwitch::crossfade".to_string()),
            ]
        );
    }

    #[test]
    fn an_entry_needs_a_reason_and_one_line() {
        let crates = [crate_with("shuyi-assets", SWITCH)];
        let file = r#"(allowed: [
            (path: "shuyi_assets::audio::MusicSwitch::new", why: " "),
            (path: "shuyi_assets::audio::MusicSwitch::new", why: "twice"),
        ])"#;
        let problems = check(Some(file), &none(), &crates);
        assert_eq!(problems.len(), 2, "{problems:?}");
        let error = error(&problems).unwrap();
        assert!(error.contains("has no reason"), "{error}");
        assert!(error.contains("is listed twice"), "{error}");
    }

    #[test]
    fn a_file_that_does_not_parse_fails() {
        let problems = check(Some("(allowed: [(path: \"a\")])"), &none(), &[]);
        assert!(
            matches!(&problems[..], [Problem::File(why)] if why.starts_with(FILE)),
            "{problems:?}"
        );
    }

    #[test]
    fn the_section_shows_each_problem() {
        let crates = [crate_with("shuyi-assets", SWITCH)];
        let text = section(&check(None, &none(), &crates));
        assert!(text.contains("**Constructors, fail:**"), "{text}");
        assert!(
            text.contains("- shuyi-assets: `shuyi_assets::audio::MusicSwitch::new`"),
            "{text}"
        );
    }
}

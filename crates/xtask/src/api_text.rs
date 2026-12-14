//! `cargo xtask api-text`: the engine's public API as plain text, a file per
//! crate, and the other engines' words held to it (ticket 3413).
//!
//! `--out <dir>` writes `<dir>/<crate>.txt` for each crate of
//! `site/data/api.toml`: a line per item of its `cargo-public-api` listing
//! ([`api::listing`], with the features [`api::API_CRATES`] checks it with),
//! and after an item's line its first doc sentence, its doc aliases and its
//! deprecation, read from rustdoc's JSON ([`rustdoc_index`]). A line with
//! no item in the index (an `impl`, a trait's method) is written alone.
//! pages.yml writes them into the site's `api/`, beside rustdoc's HTML, and
//! `llms.txt` links each. `--plain <dir>`, beside `--out` or alone, writes
//! `<dir>/<package>.txt`: the listing's lines as [`api::listing`] returns
//! them, with no header and no doc sentence, which `cargo xtask changes`
//! diffs against the last build's (ticket 3455).
//!
//! `--check` writes nothing, and fails on what [`check`] finds between
//! `site/data/engine-terms.toml` (appendix A's table and the names agents
//! guess) and the crates: a path that names no public item, an alias the
//! data gives an item that it lacks, a `doc(alias)` the data lacks, and a
//! "none yet" row whose ticket is done ([`shape`], which the tests hold the
//! data to as well). It also fails on a public item whose name holds a UK
//! spelling of [`UK_SPELLINGS`] and isn't `#[deprecated]` ([`spellings`],
//! ticket 3442, ADR-0170). CI's `api` job runs it, as it has the nightly.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use crate::api::{self, Runner};
use crate::rustdoc_index::{self, Index};
use crate::site_data::ticket_ids;

#[cfg(test)]
mod tests;

/// The table of other engines' words, from the repository's root.
pub const TERMS: &str = "site/data/engine-terms.toml";
/// The crates the site documents, from the repository's root.
const API_TOML: &str = "site/data/api.toml";
/// What a row Shuyi has no counterpart for starts with.
const NONE_YET: &str = "none yet";

/// What `cargo xtask api-text` was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Options {
    /// `--out <dir>`, `--plain <dir>` or both: the text files go in `out`,
    /// the plain listings in `plain`.
    Write {
        out: Option<PathBuf>,
        plain: Option<PathBuf>,
    },
    /// `--check`: check the terms against the crates, and write nothing.
    Check,
}

impl Options {
    /// `--check`, or `--out <dir>` and `--plain <dir>`, either or both, each
    /// once; `None` for anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        if let [flag] = args {
            return (flag == "--check").then_some(Self::Check);
        }
        let (mut out, mut plain) = (None, None);
        for pair in args.chunks(2) {
            let slot = match pair[0].as_str() {
                "--out" => &mut out,
                "--plain" => &mut plain,
                _ => return None,
            };
            if slot.is_some() {
                return None;
            }
            *slot = Some(PathBuf::from(pair.get(1)?));
        }
        (out.is_some() || plain.is_some()).then_some(Self::Write { out, plain })
    }
}

/// `engine-terms.toml`.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Terms {
    #[serde(default)]
    pub term: Vec<Term>,
    #[serde(default)]
    pub guess: Vec<Guess>,
}

/// A row of appendix A's table.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Term {
    /// Shuyi's words, with the chapters' links.
    pub shuyi: String,
    /// The items they name, each at a path of its own crate.
    #[serde(default)]
    pub paths: Vec<String>,
    /// The doc aliases the first path's item carries.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// The open ticket that plans a "none yet" row.
    pub ticket: Option<String>,
    /// `false` for a "none yet" row no ticket plans.
    pub planned: Option<bool>,
    pub godot: String,
    pub unity: String,
    pub bevy: String,
    pub gamemaker: String,
    pub pico8: String,
}

impl Term {
    /// The engines' words, in the table's order, with their columns' names.
    pub fn engines(&self) -> [(&'static str, &str); 5] {
        [
            ("Godot", &self.godot),
            ("Unity", &self.unity),
            ("Bevy", &self.bevy),
            ("GameMaker", &self.gamemaker),
            ("PICO-8", &self.pico8),
        ]
    }

    /// Whether Shuyi has no counterpart yet.
    pub fn none_yet(&self) -> bool {
        self.shuyi.starts_with(NONE_YET)
    }
}

/// A name an agent guesses, and the item it is an alias of.
#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Guess {
    pub name: String,
    pub path: String,
}

/// The terms in `text`, `engine-terms.toml`'s.
///
/// # Errors
///
/// It doesn't parse, or has a field it doesn't know.
pub fn read_terms(text: &str) -> Result<Terms, String> {
    toml::from_str(text).map_err(|e| format!("{TERMS}: {e}"))
}

/// Appendix A's table in Markdown, a row per term, as the `engine_terms`
/// shortcode draws it (`site/templates/shortcodes/engine_terms.md`).
pub fn table(terms: &Terms) -> String {
    let mut out = String::from(
        "| Shuyi Engine | Godot | Unity | Bevy | GameMaker | PICO-8 |\n\
         | ------------ | ----- | ----- | ---- | --------- | ------ |\n",
    );
    for term in &terms.term {
        let _ = write!(out, "| {} |", term.shuyi);
        for (_, words) in term.engines() {
            let _ = write!(out, " {words} |");
        }
        out.push('\n');
    }
    out
}

/// Whether `word` can be a doc alias here: an identifier.
fn is_identifier(word: &str) -> bool {
    let mut chars = word.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// What is wrong with the terms on their own, and against the tickets
/// `open` and `done`: each problem a line.
pub fn shape(terms: &Terms, open: &HashSet<String>, done: &HashSet<String>) -> Vec<String> {
    let mut errors = Vec::new();
    for term in &terms.term {
        let row = format!("{TERMS}: the row \"{}\"", term.shuyi);
        if term.shuyi.trim().is_empty() {
            errors.push(format!("{TERMS}: a row has no `shuyi` words"));
        }
        for (engine, words) in term.engines() {
            if words.trim().is_empty() {
                errors.push(format!("{row} has no {engine} words: write \"—\" for none"));
            }
        }
        for alias in &term.aliases {
            if !is_identifier(alias) {
                errors.push(format!(
                    "{row}: the alias `{alias}` isn't an identifier (rustdoc refuses a space)"
                ));
            }
        }
        if !term.aliases.is_empty() && term.paths.is_empty() {
            errors.push(format!("{row} has aliases and no path to carry them"));
        }
        if term.none_yet() {
            if !term.paths.is_empty() {
                errors.push(format!("{row} says none yet, and names a path"));
            }
            match (&term.ticket, term.planned) {
                (Some(id), None) if done.contains(id) => errors.push(format!(
                    "{row} says none yet, and its ticket {id} is done: the row is out of date"
                )),
                (Some(id), None) if !open.contains(id) => errors.push(format!(
                    "{row} names the ticket {id}, which isn't in tickets/open/"
                )),
                (Some(_), None) | (None, Some(false)) => {}
                _ => errors.push(format!(
                    "{row} says none yet: name the open ticket that plans it (`ticket`), or say \
                     `planned = false`"
                )),
            }
        } else if term.ticket.is_some() || term.planned.is_some() {
            errors.push(format!(
                "{row} has a counterpart: `ticket` and `planned` are for a \"none yet\" row"
            ));
        }
    }
    let mut seen = HashSet::new();
    for guess in &terms.guess {
        if !is_identifier(&guess.name) {
            errors.push(format!(
                "{TERMS}: the guess `{}` isn't an identifier",
                guess.name
            ));
        }
        if !seen.insert((&guess.name, &guess.path)) {
            errors.push(format!(
                "{TERMS}: the guess `{}` of `{}` is there twice",
                guess.name, guess.path
            ));
        }
    }
    errors
}

/// The aliases the terms give each path: a row's to its first path, each
/// guess's to its own.
pub fn wanted_aliases(terms: &Terms) -> BTreeMap<&str, BTreeSet<&str>> {
    let mut out: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for term in &terms.term {
        if let Some(first) = term.paths.first() {
            out.entry(first)
                .or_default()
                .extend(term.aliases.iter().map(String::as_str));
        }
    }
    for guess in &terms.guess {
        out.entry(&guess.path).or_default().insert(&guess.name);
    }
    out
}

/// Every path the terms name.
fn named_paths(terms: &Terms) -> BTreeSet<&str> {
    terms
        .term
        .iter()
        .flat_map(|term| term.paths.iter())
        .chain(terms.guess.iter().map(|guess| &guess.path))
        .map(String::as_str)
        .collect()
}

/// What `--check` finds between the terms and the crates' `indexes`, and
/// the tickets `open` and `done` ([`shape`] too).
pub fn check(
    terms: &Terms,
    indexes: &[Index],
    open: &HashSet<String>,
    done: &HashSet<String>,
) -> Vec<String> {
    let mut errors = shape(terms, open, done);
    let index_of = |path: &str| {
        let krate = path.split("::").next().unwrap_or_default();
        indexes.iter().find(|index| index.krate == krate)
    };
    for path in named_paths(terms) {
        match index_of(path) {
            None => errors.push(format!("{TERMS}: `{path}` names no crate of {API_TOML}")),
            Some(index) if index.get(path).is_none() => errors.push(format!(
                "{TERMS}: `{path}` names no public item of {}",
                index.krate
            )),
            Some(_) => {}
        }
    }
    let wanted = wanted_aliases(terms);
    for (path, aliases) in &wanted {
        let Some(item) = index_of(path).and_then(|index| index.get(path)) else {
            continue;
        };
        for alias in aliases {
            if !item.aliases.iter().any(|have| have == alias) {
                errors.push(format!(
                    "`{path}` lacks `#[doc(alias = \"{alias}\")]`, which {TERMS} gives it"
                ));
            }
        }
    }
    for index in indexes {
        for item in index.items() {
            let given: BTreeSet<&str> = item
                .paths
                .iter()
                .filter_map(|path| wanted.get(path.as_str()))
                .flatten()
                .copied()
                .collect();
            for alias in &item.aliases {
                if !given.contains(alias.as_str()) {
                    errors.push(format!(
                        "`{}` has `#[doc(alias = \"{alias}\")]`, which {TERMS} doesn't name: add it \
                         to a row's `aliases` or as a `[[guess]]`",
                        item.paths.first().map_or("?", String::as_str)
                    ));
                }
            }
        }
    }
    errors
}

/// The UK spellings no public item's name holds, each with its US one
/// (ADR-0170): identifiers are spelled as `Color` and Rust's own crates
/// are. `grey` is a US spelling too, and isn't here.
pub const UK_SPELLINGS: [(&str, &str); 8] = [
    ("centre", "center"),
    ("centred", "centered"),
    ("colour", "color"),
    ("behaviour", "behavior"),
    ("normalise", "normalize"),
    ("initialise", "initialize"),
    ("favour", "favor"),
    ("licence", "license"),
];

/// The longest UK spelling of [`UK_SPELLINGS`] that `name` holds, in any
/// case, with its US one.
pub fn uk_spelling(name: &str) -> Option<(&'static str, &'static str)> {
    let lower = name.to_ascii_lowercase();
    UK_SPELLINGS
        .iter()
        .filter(|(uk, _)| lower.contains(uk))
        .max_by_key(|(uk, _)| uk.len())
        .copied()
}

/// `name` with each UK spelling of [`UK_SPELLINGS`] in it spelled the US
/// way, in its own case: `print_centred` → `print_centered`, `SharedColour`
/// → `SharedColor`, `GIF_COLOURS` → `GIF_COLORS`.
pub fn us_name(name: &str) -> String {
    let mut out = name.to_owned();
    let mut pairs = UK_SPELLINGS.to_vec();
    pairs.sort_by_key(|(uk, _)| std::cmp::Reverse(uk.len()));
    for (uk, us) in pairs {
        let capital = |word: &str| {
            let mut chars = word.chars();
            chars.next().map_or_else(String::new, |first| {
                first.to_ascii_uppercase().to_string() + chars.as_str()
            })
        };
        for (from, to) in [
            (uk.to_owned(), us.to_owned()),
            (capital(uk), capital(us)),
            (uk.to_ascii_uppercase(), us.to_ascii_uppercase()),
        ] {
            out = out.replace(&from, &to);
        }
    }
    out
}

/// What the spelling check finds in `indexes`: each public item, not
/// `#[deprecated]`, at a path whose last name holds a UK spelling, a line
/// for each such name.
pub fn spellings(indexes: &[Index]) -> Vec<String> {
    let mut errors = Vec::new();
    for index in indexes {
        for item in index.items() {
            if item.deprecated.is_some() {
                continue;
            }
            let mut seen = BTreeSet::new();
            for path in &item.paths {
                let name = path.rsplit("::").next().unwrap_or_default();
                let Some((uk, _)) = uk_spelling(name) else {
                    continue;
                };
                if !seen.insert(name) {
                    continue;
                }
                let keep = if item.kind == "struct_field" {
                    "a field has no alias: write its `Breaking:` line, and keep a file's key \
                     with a serde `rename`, the US one its `alias`"
                        .to_owned()
                } else {
                    format!("keep `{name}` one release as a `#[deprecated]` alias")
                };
                errors.push(format!(
                    "`{path}` holds the UK spelling `{uk}`: name it `{}`, and {keep} (ADR-0170)",
                    us_name(name)
                ));
            }
        }
    }
    errors
}

/// The words a listing line has between `pub ` and an item's path.
const LISTING_WORDS: [&str; 15] = [
    "const ",
    "unsafe ",
    "async ",
    "extern \"C\" ",
    "fn ",
    "struct ",
    "enum ",
    "union ",
    "trait ",
    "type ",
    "mod ",
    "static ",
    "macro ",
    "use ",
    "mut ",
];

/// The item's path a `cargo-public-api` listing line names, its generics
/// left out (`shuyi_ui::input::frame::FrameInput::held`); none for a line
/// that isn't an item's (`impl …`).
pub fn listed_path(line: &str) -> Option<String> {
    let mut rest = line.trim_start();
    while rest.starts_with("#[") {
        rest = rest[rest.find(']')? + 1..].trim_start();
    }
    rest = rest.strip_prefix("pub ")?;
    while let Some(word) = LISTING_WORDS.iter().find(|word| rest.starts_with(**word)) {
        rest = &rest[word.len()..];
    }
    let mut path = String::new();
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '<' => {
                let mut depth = 1;
                for c in chars.by_ref() {
                    match c {
                        '<' => depth += 1,
                        '>' => depth -= 1,
                        _ => {}
                    }
                    if depth == 0 {
                        break;
                    }
                }
            }
            ':' if chars.peek() == Some(&':') => {
                chars.next();
                path.push_str("::");
            }
            c if c.is_alphanumeric() || c == '_' => path.push(c),
            _ => break,
        }
    }
    (path.contains("::")).then_some(path)
}

/// `text` with its Markdown links as their words: `[words](target)`,
/// `[words][name]` and `[words]` become `words`.
fn unlinked(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        out.push_str(&rest[..open]);
        let after = &rest[open + 1..];
        let Some(close) = after.find(']') else {
            out.push_str(&rest[open..]);
            return out;
        };
        out.push_str(&after[..close]);
        rest = &after[close + 1..];
        let end = match rest.chars().next() {
            Some('(') => rest.find(')'),
            Some('[') => rest.find(']'),
            _ => None,
        };
        if let Some(end) = end {
            rest = &rest[end + 1..];
        }
    }
    out.push_str(rest);
    out
}

/// The first sentence of `docs`: its first paragraph up to a `.`, `?` or
/// `!` that ends a sentence outside code, its links as their words.
pub fn first_sentence(docs: &str) -> String {
    let mut paragraph = String::new();
    for line in docs.lines().map(str::trim) {
        if line.is_empty() || line.starts_with("```") || line.starts_with('#') {
            if paragraph.is_empty() && line.is_empty() {
                continue;
            }
            break;
        }
        if !paragraph.is_empty() {
            paragraph.push(' ');
        }
        paragraph.push_str(line);
    }
    let plain = unlinked(&paragraph);
    let mut code = false;
    let mut chars = plain.char_indices().peekable();
    while let Some((at, c)) = chars.next() {
        match c {
            '`' => code = !code,
            '.' | '?' | '!'
                if !code && chars.peek().is_none_or(|(_, next)| next.is_whitespace()) =>
            {
                return plain[..=at].to_owned();
            }
            _ => {}
        }
    }
    plain
}

/// The auto traits whose `impl` lines the text leaves out: every type has
/// them or not by what it holds, and they would be half of each file.
const AUTO_TRAITS: [&str; 7] = [
    "core::marker::Freeze",
    "core::marker::Send",
    "core::marker::Sync",
    "core::marker::Unpin",
    "core::marker::UnsafeUnpin",
    "core::panic::unwind_safe::RefUnwindSafe",
    "core::panic::unwind_safe::UnwindSafe",
];

/// Whether `line` is the `impl` of an auto trait (`impl core::marker::Send
/// for …`, or `impl !core::marker::Send for …`).
fn is_auto_impl(line: &str) -> bool {
    line.strip_prefix("impl")
        .and_then(|rest| rest.split_once(" for "))
        .is_some_and(|(head, _)| {
            let name = head.rsplit(' ').next().unwrap_or_default();
            AUTO_TRAITS.contains(&name.trim_start_matches('!'))
        })
}

/// The text file of the crate `lib`: a header, then each line of its
/// `listing` once but an auto trait's `impl`, an item's line with what
/// `index` knows of it.
pub fn text(lib: &str, description: &str, listing: &[String], index: &Index) -> String {
    let mut out = format!(
        "# {lib}: {description}\n#\n\
         # Its public API, an item a line, as `cargo public-api` lists it. After ` // `,\n\
         # an item's first doc sentence, its doc aliases (the names other engines use)\n\
         # and its deprecation. Made by `cargo xtask api-text` (ticket 3413).\n\n"
    );
    let mut seen = HashSet::new();
    for line in listing {
        if is_auto_impl(line) || !seen.insert(line) {
            continue;
        }
        out.push_str(line);
        let item = listed_path(line).and_then(|path| index.get(&path));
        if let Some(item) = item {
            let mut notes = Vec::new();
            let sentence = first_sentence(&item.docs);
            if !sentence.is_empty() {
                notes.push(sentence);
            }
            if !item.aliases.is_empty() {
                notes.push(format!("aliases: {}", item.aliases.join(", ")));
            }
            match item.deprecated.as_deref() {
                Some("") => notes.push("deprecated".to_owned()),
                Some(note) => notes.push(format!("deprecated: {note}")),
                None => {}
            }
            for note in notes {
                let _ = write!(out, " // {note}");
            }
        }
        out.push('\n');
    }
    out
}

/// The plain listing of a crate: its `listing`'s lines as they are, each
/// ended by a newline.
pub fn plain(listing: &[String]) -> String {
    listing.iter().fold(String::new(), |mut out, line| {
        out.push_str(line);
        out.push('\n');
        out
    })
}

/// A crate of `api.toml`: its rustdoc name ([`rustdoc_name`]) and its words.
#[derive(Debug, Clone, Deserialize)]
pub(crate) struct SiteCrate {
    pub(crate) name: String,
    pub(crate) text: String,
}

/// `api.toml`'s crates.
#[derive(Debug, Deserialize)]
struct SiteCrates {
    #[serde(rename = "crate")]
    crates: Vec<SiteCrate>,
}

/// A `shuyi` or `shuyi-*` package under `crates/` (ticket 3955).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Package {
    /// The package's name (`shuyi-core`).
    pub(crate) name: String,
    /// Its rustdoc name ([`rustdoc_name`]): its HTML's folder, its JSON's
    /// file, and its row's `name` in `api.toml`.
    pub(crate) lib: String,
    /// Its `Cargo.toml`'s `description`.
    pub(crate) description: String,
    /// Whether its own `[package]` leaves out `publish = false`: a package
    /// that says it is a tool of this repository (the command guard,
    /// `shuyi-guard`), no API a game builds on.
    pub(crate) published: bool,
}

/// The name rustdoc gives a package's library: its `[lib] name` when its
/// `Cargo.toml` sets one, else the package's name with `_` for `-`. The one
/// name `api.toml`, `api-text`, `llms.txt` and the membership check
/// ([`check_rows`]) know a crate by (ticket 3955).
pub(crate) fn rustdoc_name(package: &str, lib_name: Option<&str>) -> String {
    lib_name.map_or_else(|| package.replace('-', "_"), str::to_owned)
}

/// Every `shuyi` and `shuyi-*` package in `crates/*/Cargo.toml` at `root`,
/// sorted by its rustdoc name.
///
/// # Errors
///
/// Each manifest that couldn't be read.
pub(crate) fn engine_packages(root: &Path) -> Result<Vec<Package>, Vec<String>> {
    let entries = fs::read_dir(root.join("crates")).map_err(|e| vec![format!("crates/: {e}")])?;
    let mut packages = Vec::new();
    let mut errors = Vec::new();
    for entry in entries.flatten() {
        let manifest = entry.path().join("Cargo.toml");
        if !manifest.is_file() {
            continue;
        }
        let shown = format!("crates/{}/Cargo.toml", entry.file_name().to_string_lossy());
        let table = match fs::read_to_string(&manifest)
            .map_err(|e| e.to_string())
            .and_then(|text| text.parse::<toml::Table>().map_err(|e| e.to_string()))
        {
            Ok(table) => table,
            Err(e) => {
                errors.push(format!("{shown}: {e}"));
                continue;
            }
        };
        let package = table.get("package");
        let field = |key: &str| package.and_then(|p| p.get(key));
        let Some(name) = field("name").and_then(toml::Value::as_str) else {
            continue;
        };
        if name != "shuyi" && !name.starts_with("shuyi-") {
            continue;
        }
        let lib_name = table
            .get("lib")
            .and_then(|lib| lib.get("name"))
            .and_then(toml::Value::as_str);
        packages.push(Package {
            name: name.to_owned(),
            lib: rustdoc_name(name, lib_name),
            description: field("description")
                .and_then(toml::Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            published: field("publish").and_then(toml::Value::as_bool) != Some(false),
        });
    }
    packages.sort_by(|a, b| a.lib.cmp(&b.lib));
    if errors.is_empty() {
        Ok(packages)
    } else {
        Err(errors)
    }
}

/// The rows of `site/data/api.toml` at `root`: the one list of the crates
/// whose API the site documents (ticket 3955).
///
/// # Errors
///
/// Why the file couldn't be read.
pub(crate) fn site_rows(root: &Path) -> Result<Vec<SiteCrate>, String> {
    let text = fs::read_to_string(root.join(API_TOML)).map_err(|e| format!("{API_TOML}: {e}"))?;
    let crates: SiteCrates = toml::from_str(&text).map_err(|e| format!("{API_TOML}: {e}"))?;
    Ok(crates.crates)
}

/// The package of `packages` a row of `api.toml` names, by its rustdoc name.
///
/// # Errors
///
/// That the row names no package.
pub(crate) fn row_package<'a>(
    row: &SiteCrate,
    packages: &'a [Package],
) -> Result<&'a Package, String> {
    packages
        .iter()
        .find(|package| package.lib == row.name)
        .ok_or_else(|| {
            format!(
                "{API_TOML}: the row {} names no shuyi package under crates/",
                row.name
            )
        })
}

/// Whether `rows` and `packages` agree (ticket 3955, from `site/check-build.sh`):
/// every published package ([`Package::published`]) has a row, by its
/// rustdoc name, and each row names a package. A row for an unpublished one
/// is allowed: it names a package. `cargo xtask llms` runs it, which CI's
/// `site` job runs on every PR, so the lists `llms.txt` and `api-text` read
/// never drift apart unseen.
pub(crate) fn check_rows(rows: &[SiteCrate], packages: &[Package]) -> Vec<String> {
    let mut errors: Vec<String> = packages
        .iter()
        .filter(|package| package.published && !rows.iter().any(|row| row.name == package.lib))
        .map(|package| {
            format!(
                "{API_TOML} has no row for {} (its API docs, /api/{}/)",
                package.name, package.lib
            )
        })
        .collect();
    errors.extend(
        rows.iter()
            .filter_map(|row| row_package(row, packages).err()),
    );
    errors
}

/// A crate of `api.toml`, with its package's entry of [`api::API_CRATES`].
#[derive(Debug)]
struct Documented {
    row: SiteCrate,
    entry: &'static api::ApiCrate,
}

/// The crates of `api.toml`, each with its entry of [`api::API_CRATES`],
/// matched through the package its row names ([`row_package`]).
fn site_crates(root: &Path) -> Result<Vec<Documented>, String> {
    let rows = site_rows(root)?;
    let packages = engine_packages(root).map_err(|errors| errors.join("\n"))?;
    rows.into_iter()
        .map(|row| {
            let package = row_package(&row, &packages)?;
            let entry = api::API_CRATES
                .iter()
                .find(|entry| entry.name == package.name)
                .ok_or_else(|| {
                    format!(
                        "{API_TOML}: `{}` (the package {}) is no crate of api::API_CRATES",
                        row.name, package.name
                    )
                })?;
            Ok(Documented { row, entry })
        })
        .collect()
}

/// Runs `options` on the repository at `root`.
///
/// # Errors
///
/// Each problem found, or why it couldn't run.
pub fn run(root: &Path, options: &Options, runner: &dyn Runner) -> Result<(), Vec<String>> {
    let one = |e: String| vec![e];
    let crates = site_crates(root).map_err(one)?;
    let declared = api::declared_features(root, runner).map_err(one)?;
    let target_dir = root.join("target");
    let (out, plain_dir) = match options {
        Options::Write { out, plain } => (out.as_deref(), plain.as_deref()),
        Options::Check => (None, None),
    };
    let mut indexes = Vec::new();
    let mut files = Vec::new();
    let mut plains = Vec::new();
    for Documented { row: krate, entry } in &crates {
        let features = declared
            .get(entry.name)
            .ok_or_else(|| vec![format!("no package `{}` in the workspace", entry.name)])?;
        let listing = match options {
            Options::Write { .. } => {
                api::listing(root, entry, features, &target_dir, runner).map_err(one)?
            }
            Options::Check => Vec::new(),
        };
        if plain_dir.is_some() {
            plains.push((entry.name.to_owned(), plain(&listing)));
        }
        // The plain listings alone need no doc sentence.
        if out.is_none() && plain_dir.is_some() {
            continue;
        }
        let args = entry.features.listing_args(features);
        let index = rustdoc_index::build(root, entry.name, &krate.name, &args, &target_dir, runner)
            .map_err(one)?;
        if out.is_some() {
            files.push((
                krate.name.clone(),
                text(&krate.name, &krate.text, &listing, &index),
            ));
        }
        indexes.push(index);
    }
    match options {
        Options::Check => {
            let terms_text =
                fs::read_to_string(root.join(TERMS)).map_err(|e| one(format!("{TERMS}: {e}")))?;
            let terms = read_terms(&terms_text).map_err(one)?;
            let open = ticket_ids(&root.join("tickets/open")).map_err(one)?;
            let done = ticket_ids(&root.join("tickets/done")).map_err(one)?;
            let mut errors = check(&terms, &indexes, &open, &done);
            errors.extend(spellings(&indexes));
            if errors.is_empty() {
                Ok(())
            } else {
                Err(errors)
            }
        }
        Options::Write { .. } => {
            for (dir, files) in [(out, files), (plain_dir, plains)] {
                let Some(dir) = dir else { continue };
                fs::create_dir_all(dir).map_err(|e| one(format!("{}: {e}", dir.display())))?;
                for (name, text) in files {
                    let path = dir.join(format!("{name}.txt"));
                    fs::write(&path, text).map_err(|e| one(format!("{}: {e}", path.display())))?;
                }
            }
            Ok(())
        }
    }
}

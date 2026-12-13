//! `cargo xtask tickets doubt [NNNN…] [--json]`: where the open tickets'
//! declared graph is probably wrong (ticket 3570). Warnings only: each is a
//! doubt, never an error, and no gate runs it.
//!
//! Four kinds, each with its evidence:
//! 1. **uses what another creates**: a ticket names a name another one
//!    creates, and nothing ties the two ([`settled`]): no path through
//!    `blocked_by`, either way, and no clause of one naming the other
//!    (`find_clauses`: *Either order with*, "if NNNN is done", …);
//! 2. **planned twice**: two tickets create one name, and nothing ties
//!    them;
//! 3. **a blocker that may be false**: open A blocks B, and B's text names
//!    neither A's id nor a name A creates, and none of A's predicted paths
//!    or resources ([`footprint::predict`], without co-change) is B's;
//! 4. **a second word**: a ticket says a word [`VOCABULARY`] lists as a
//!    second word for one of the book's glossary's ([`GLOSSARY`]).
//!
//! A ticket *creates* a backticked name when an item of its
//! Implementation steps says `new`, `add`, `adds`, `write` or `writes`
//! before it, in the same sentence with only [`FILLER`] words between, and
//! no tracked `.rs` file has it as a word (`git grep -w`). It *names* the
//! backticked names of its steps, its **In** list, its criteria and its
//! tests. A name is an identifier with an `_` or a capital: a lone
//! lower-case word (`predict`) is too often English, and a path is no name.
//!
//! One name can be two things (ticket 3596). Each created and named name
//! keeps its qualifier, the path segment its span puts before it (`crash`
//! of `crash::add_session`): two that differ are two things. A bare use
//! matches any; a qualified one matches a bare creation only when the
//! creator's text names the qualifier, for a creator that never says
//! `Projection` doesn't put its `Hex` there ([`Named::fits`],
//! [`Named::placed`]). And a use is of another thing when
//! no crate of its ticket's footprint is, or depends on, a crate of the
//! creator's, and its text names neither the creator's id nor the
//! qualifier ([`elsewhere`]).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use std::process::Command;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::conflicts::overlap;
use super::footprint::{self, Footprint};

/// The second words of the glossary's words, as data.
pub const VOCABULARY: &str = "tools/vocabulary.ron";
/// The book's glossary, whose words [`VOCABULARY`] names.
pub const GLOSSARY: &str = "site/content/learn/book/glossary.md";

/// The words that make the backticked names after them created.
const VERBS: &[&str] = &["new", "add", "adds", "write", "writes"];
/// The words that may stand between a verb and the names it creates; any
/// other word ends what the verb creates.
const FILLER: &[&str] = &[
    "a",
    "an",
    "the",
    "and",
    "or",
    "its",
    "their",
    "one",
    "two",
    "both",
    "new",
    "public",
    "pub",
    "private",
    "fn",
    "function",
    "functions",
    "method",
    "methods",
    "type",
    "types",
    "struct",
    "structs",
    "enum",
    "enums",
    "trait",
    "traits",
    "field",
    "fields",
    "variant",
    "variants",
    "const",
    "constant",
    "constants",
    "static",
    "helper",
    "helpers",
    "macro",
    "test",
    "tests",
    "item",
    "items",
    "own",
    "called",
    "named",
];
/// How many names one `git grep` looks for.
const BATCH: usize = 100;

/// The kind of a doubt.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema,
)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    UsesWhatAnotherCreates,
    PlannedTwice,
    BlockerMayBeFalse,
    SecondWord,
}

impl Kind {
    const fn heading(self) -> &'static str {
        match self {
            Self::UsesWhatAnotherCreates => "uses what another creates",
            Self::PlannedTwice => "planned twice",
            Self::BlockerMayBeFalse => "a blocker that may be false",
            Self::SecondWord => "a second word for one thing",
        }
    }
}

/// One doubt: its kind, the tickets it is about, and why.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, JsonSchema)]
pub struct Doubt {
    pub kind: Kind,
    pub tickets: Vec<String>,
    pub evidence: String,
}

/// `tickets doubt --json`'s answer (ticket 3770): the doubts, sorted.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    pub doubts: Vec<Doubt>,
}

/// A name and its qualifier: the path segment its span puts just before it
/// (`GizmoRole` of `GizmoRole::Alert`), if any.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Named {
    pub name: String,
    pub qualifier: Option<String>,
}

impl Named {
    /// Whether this name, as `maker` creates it, can be under `qualifier`:
    /// it has that qualifier, or none and `maker`'s text names it.
    fn placed(&self, maker: &Open, qualifier: &str) -> bool {
        match &self.qualifier {
            Some(q) => q == qualifier,
            None => has_name(&maker.text, qualifier),
        }
    }

    /// Whether this use can be of `made`, which `maker` creates: one name,
    /// and the use bare or under a qualifier `made` can be under.
    fn fits(&self, made: &Self, maker: &Open) -> bool {
        self.name == made.name
            && self
                .qualifier
                .as_ref()
                .is_none_or(|q| made.placed(maker, q))
    }

    /// Whether `a`'s creation of this name and `b`'s of `other` can be one
    /// thing: each qualifier is one the other creation can be under.
    fn one_thing(&self, a: &Open, other: &Self, b: &Open) -> bool {
        self.name == other.name
            && self.qualifier.as_ref().is_none_or(|q| other.placed(b, q))
            && other.qualifier.as_ref().is_none_or(|q| self.placed(a, q))
    }
}

/// An open ticket as the doubts read it.
#[derive(Debug, Default)]
pub struct Open {
    pub id: String,
    pub blocked_by: Vec<String>,
    /// The tickets its clauses name (`find_clauses`: *Either order with*,
    /// "if NNNN is done", …), each of which says what to do either way.
    pub clauses: BTreeSet<String>,
    /// The names its steps create, before the existence check.
    pub creates: BTreeSet<Named>,
    /// The names it names.
    pub names: BTreeSet<Named>,
    /// Lower-cased: its **In** list, steps, criteria and tests, then the
    /// words of the names it creates (`ErrorCode` is "error code").
    pub own_words: String,
    /// Its text after `## Context`, without the **Out** list.
    pub text: String,
    pub footprint: Footprint,
    /// The crate folders its code can name: its footprint's crates and
    /// those they depend on ([`sees`]).
    pub sees: BTreeSet<String>,
}

impl Open {
    /// Ticket `id`, from its `blocked_by`, the ids its clauses name, its
    /// body after the frontmatter, the template's text
    /// and its footprint.
    pub fn read(
        id: &str,
        blocked_by: Vec<String>,
        clauses: BTreeSet<String>,
        body: &str,
        template: &str,
        footprint: Footprint,
    ) -> Self {
        let body = body.replace("\r\n", "\n");
        let mut creates = BTreeSet::new();
        let mut names = BTreeSet::new();
        let steps = section(&body, "Implementation steps");
        for item in items(&steps) {
            read_item(&item, &mut creates, &mut names);
        }
        let mut own = steps;
        for heading in ["Acceptance criteria", "Tests required"] {
            own.push_str(&section(&body, heading));
        }
        own.push_str(&without_out(&section(&body, "Scope")));
        for (i, piece) in own.split('`').enumerate() {
            if i % 2 == 1 {
                names.extend(names_in(piece));
            }
        }
        let mut own_words = own.to_lowercase();
        for name in &creates {
            own_words.push('\n');
            own_words.push_str(&split_words(&name.name));
        }
        Self {
            id: id.to_string(),
            blocked_by,
            clauses,
            creates,
            names,
            own_words,
            text: footprint::text_of(&body, template),
            sees: sees(&footprint, &BTreeMap::new()),
            footprint,
        }
    }
}

/// One glossary word and the words that should not stand for it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// As the glossary writes it, one of the comma-separated words of a
    /// row's first cell.
    pub word: String,
    /// Lower-case words or phrases meaning the same thing.
    pub others: Vec<String>,
}

/// The entries of [`VOCABULARY`]'s `text`.
pub fn parse_vocabulary(text: &str) -> Result<Vec<Entry>, String> {
    ron::from_str(text).map_err(|e| format!("{VOCABULARY}: {e}"))
}

/// The words of the glossary's tables, lower-cased, without backticks:
/// each comma-separated word of a row's first cell.
pub fn glossary_words(markdown: &str) -> BTreeSet<String> {
    markdown
        .lines()
        .filter_map(|line| line.trim().strip_prefix('|'))
        .filter_map(|row| row.split('|').next())
        .flat_map(|cell| cell.split(','))
        .map(|word| word.trim().trim_matches('`').to_lowercase())
        .filter(|word| !word.is_empty() && word != "word" && !word.starts_with("--"))
        .collect()
}

/// The vocabulary's errors against the glossary's words: a word the
/// glossary doesn't have, or a second word written with a capital.
pub fn check_vocabulary(entries: &[Entry], glossary: &BTreeSet<String>) -> Vec<String> {
    let mut errors = Vec::new();
    for entry in entries {
        if !glossary.contains(&entry.word.trim_matches('`').to_lowercase()) {
            errors.push(format!(
                "{VOCABULARY}: `{}` is no word of {GLOSSARY}: name the glossary's word",
                entry.word
            ));
        }
        for other in entry.others.iter().filter(|o| o.to_lowercase() != **o) {
            errors.push(format!(
                "{VOCABULARY}: `{other}` (of `{}`) must be lower-case",
                entry.word
            ));
        }
    }
    errors
}

/// The doubts on `tickets`, the open ones, given the created names that
/// already exist in the code and the vocabulary. Sorted.
pub fn doubts(tickets: &[Open], existing: &BTreeSet<String>, vocabulary: &[Entry]) -> Vec<Doubt> {
    let by_id: BTreeMap<&str, &Open> = tickets.iter().map(|t| (t.id.as_str(), t)).collect();
    let mut found = Vec::new();

    name_doubts(tickets, &by_id, existing, &mut found);

    for blocked in tickets {
        for blocker in blocked
            .blocked_by
            .iter()
            .filter_map(|id| by_id.get(id.as_str()))
        {
            let made: Vec<&String> = blocker
                .creates
                .iter()
                .map(|n| &n.name)
                .filter(|n| !existing.contains(*n))
                .collect();
            // Its text naming the blocker by its id says what it takes.
            let named = has_name(&blocked.text, &blocker.id)
                || made.iter().any(|n| has_name(&blocked.text, n));
            if named || shares_a_path(&blocker.footprint, &blocked.footprint) {
                continue;
            }
            let (b, a) = (&blocked.id, &blocker.id);
            let nothing = if made.is_empty() && blocker.footprint.paths.is_empty() {
                " (doubt sees nothing it makes)"
            } else {
                ""
            };
            found.push(Doubt {
                kind: Kind::BlockerMayBeFalse,
                tickets: vec![b.clone(), a.clone()],
                evidence: format!("{b} waits on {a} but names nothing it makes{nothing}"),
            });
        }
    }

    for ticket in tickets {
        for entry in vocabulary {
            for other in entry
                .others
                .iter()
                .filter(|o| has_phrase(&ticket.own_words, o))
            {
                found.push(Doubt {
                    kind: Kind::SecondWord,
                    tickets: vec![ticket.id.clone()],
                    evidence: format!(
                        "{} says \"{other}\": the glossary's word is \"{}\"",
                        ticket.id, entry.word
                    ),
                });
            }
        }
    }
    found.sort();
    found.dedup();
    found
}

/// Kinds 1 and 2: who uses or creates again a name another ticket
/// creates, into `found`.
fn name_doubts(
    tickets: &[Open],
    by_id: &BTreeMap<&str, &Open>,
    existing: &BTreeSet<String>,
    found: &mut Vec<Doubt>,
) {
    // Who creates each name the code doesn't have yet, and as what.
    let mut creators: BTreeMap<&str, Vec<(&Open, &Named)>> = BTreeMap::new();
    for ticket in tickets {
        for made in ticket
            .creates
            .iter()
            .filter(|n| !existing.contains(&n.name))
        {
            creators.entry(&made.name).or_default().push((ticket, made));
        }
    }
    for (name, made_by) in &creators {
        let mut twice = BTreeSet::new();
        for (i, (a, x)) in made_by.iter().enumerate() {
            for (b, y) in &made_by[i + 1..] {
                if a.id != b.id && x.one_thing(a, y, b) && !settled(by_id, &a.id, &b.id) {
                    let (a, b) = if a.id < b.id { (a, b) } else { (b, a) };
                    twice.insert((a.id.as_str(), b.id.as_str()));
                }
            }
        }
        for (a, b) in twice {
            found.push(Doubt {
                kind: Kind::PlannedTwice,
                tickets: vec![a.to_string(), b.to_string()],
                evidence: format!("{a} and {b} both create `{name}`"),
            });
        }
        for user in tickets {
            let u = user.id.as_str();
            let uses: Vec<&Named> = user.names.iter().filter(|n| n.name == **name).collect();
            // Each use on its own: its own creation of one qualifier, or an
            // edge to one qualifier's creator, says nothing of another's.
            let mut makers: Vec<&str> = Vec::new();
            for used in &uses {
                if user.creates.iter().any(|m| used.fits(m, user)) {
                    continue;
                }
                let mine: Vec<&str> = made_by
                    .iter()
                    .filter(|(c, made)| {
                        c.id != u && used.fits(made, c) && !elsewhere(user, c, made)
                    })
                    .map(|(c, _)| c.id.as_str())
                    .collect();
                if !mine.iter().any(|c| settled(by_id, u, c)) {
                    makers.extend(mine);
                }
            }
            makers.sort_unstable();
            makers.dedup();
            if makers.is_empty() {
                continue;
            }
            let (verb, who) = match makers.as_slice() {
                [one] => ("creates", (*one).to_string()),
                many => ("create", many.join(" and ")),
            };
            let evidence = format!("{u} uses `{name}`, which {who} {verb}; no edge");
            let mut ids = vec![u.to_string()];
            ids.extend(makers.iter().map(ToString::to_string));
            found.push(Doubt {
                kind: Kind::UsesWhatAnotherCreates,
                tickets: ids,
                evidence,
            });
        }
    }
}

/// Whether the declared graph already ties tickets `a` and `b`: one waits
/// on the other, or a clause of one names the other. A creator that waits
/// on a ticket naming its name comes after it, so an edge would be a loop:
/// that ticket names what is to come, or plans it too.
fn settled(by_id: &BTreeMap<&str, &Open>, a: &str, b: &str) -> bool {
    let names = |x: &str, y: &str| by_id.get(x).is_some_and(|t| t.clauses.contains(y));
    waits_on(by_id, a, b) || waits_on(by_id, b, a) || names(a, b) || names(b, a)
}

/// Whether `user`'s use of `made`, which `creator` creates, is of another
/// thing by where the two put it: their footprints each predict a crate,
/// no crate `user` sees is one of `creator`'s, and `user`'s text names
/// neither `creator`'s id nor `made`'s qualifier. A footprint with no
/// crate says nothing.
fn elsewhere(user: &Open, creator: &Open, made: &Named) -> bool {
    let theirs = crates(&creator.footprint);
    !user.sees.is_empty()
        && !theirs.is_empty()
        && theirs.iter().all(|c| !user.sees.contains(*c))
        && !has_name(&user.text, &creator.id)
        && !made
            .qualifier
            .as_ref()
            .is_some_and(|q| has_name(&user.text, q))
}

/// The crates a footprint's paths are in: `crates/<x>`, `examples/<x>` or
/// `templates/<x>`.
fn crates(footprint: &Footprint) -> BTreeSet<&str> {
    footprint
        .paths
        .iter()
        .filter_map(|p| crate_of(&p.path))
        .collect()
}

/// The crate folders a footprint's code can name: its crates, and the
/// crates each depends on in `uses` (a folder's, at any depth).
pub fn sees(footprint: &Footprint, uses: &BTreeMap<String, BTreeSet<String>>) -> BTreeSet<String> {
    let mut seen = BTreeSet::new();
    let mut queue: Vec<String> = crates(footprint).into_iter().map(str::to_string).collect();
    while let Some(folder) = queue.pop() {
        if let Some(next) = uses.get(&folder) {
            queue.extend(next.iter().filter(|n| !seen.contains(*n)).cloned());
        }
        seen.insert(folder);
    }
    seen
}

/// Each workspace crate's folder and the folders of the workspace crates
/// its code depends on (no dev-dependency), read from the tracked
/// `Cargo.toml` of `crates/*`, `examples/*` and `templates/*`.
fn crate_uses(root: &Path) -> Result<BTreeMap<String, BTreeSet<String>>, String> {
    let listed = super::git(
        root,
        &[
            "ls-files",
            "crates/*/Cargo.toml",
            "examples/*/Cargo.toml",
            "templates/*/Cargo.toml",
        ],
    )?;
    let mut folders = BTreeMap::new();
    let mut depends = BTreeMap::new();
    for manifest in listed.lines().filter(|m| m.matches('/').count() == 2) {
        // A crate git tracks but the working tree deleted (as CI's
        // `sound-give-up` job deletes `crates/sound-out`) is no crate.
        let text = match fs::read_to_string(root.join(manifest)) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => return Err(format!("{manifest}: {e}")),
        };
        let table: toml::Table = toml::from_str(&text).map_err(|e| format!("{manifest}: {e}"))?;
        let folder = manifest.trim_end_matches("/Cargo.toml").to_string();
        if let Some(name) = table
            .get("package")
            .and_then(|p| p.get("name"))
            .and_then(|n| n.as_str())
        {
            folders.insert(name.to_string(), folder.clone());
        }
        let mut names = BTreeSet::new();
        // A crate's code names its dependencies', not its tests' ones.
        let targets = table.get("target").and_then(|t| t.as_table());
        let tables = std::iter::once(table.get("dependencies")).chain(
            targets
                .into_iter()
                .flat_map(|t| t.values().map(|v| v.get("dependencies"))),
        );
        for deps in tables.flatten().filter_map(|d| d.as_table()) {
            for (key, value) in deps {
                let package = value.get("package").and_then(|p| p.as_str()).unwrap_or(key);
                names.insert(package.to_string());
            }
        }
        depends.insert(folder, names);
    }
    Ok(depends
        .into_iter()
        .map(|(folder, names)| {
            let uses = names
                .iter()
                .filter_map(|n| folders.get(n).cloned())
                .collect();
            (folder, uses)
        })
        .collect())
}

/// The crate folder `path` is in, if it names one: `crates/audio` of
/// `crates/audio/src/mix.rs`; none of `docs/README.md` or `crates/*/Cargo.toml`.
fn crate_of(path: &str) -> Option<&str> {
    let mut parts = path.splitn(3, '/');
    let top = parts.next()?;
    let folder = parts.next()?;
    let ok = matches!(top, "crates" | "examples" | "templates")
        && !folder.is_empty()
        && folder
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    ok.then(|| &path[..top.len() + 1 + folder.len()])
}

/// Whether ticket `from` waits on ticket `to` through `blocked_by`, at any
/// depth, through the open tickets.
fn waits_on(by_id: &BTreeMap<&str, &Open>, from: &str, to: &str) -> bool {
    let mut seen = BTreeSet::new();
    let mut queue = vec![from];
    while let Some(id) = queue.pop() {
        let Some(ticket) = by_id.get(id) else {
            continue;
        };
        for next in &ticket.blocked_by {
            if next == to {
                return true;
            }
            if seen.insert(next.as_str()) {
                queue.push(next);
            }
        }
    }
    false
}

/// Whether two footprints share a resource, or a path of one can name a
/// file of the other's.
fn shares_a_path(a: &Footprint, b: &Footprint) -> bool {
    a.resources
        .iter()
        .any(|x| b.resources.iter().any(|y| x.id == y.id))
        || a.paths
            .iter()
            .any(|x| b.paths.iter().any(|y| overlap(&x.path, &y.path)))
}

/// The lines under `## {heading}` in `body`, up to the next `## `, outside
/// fenced blocks.
fn section(body: &str, heading: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    let mut fenced = false;
    for line in body.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        if let Some(title) = line.strip_prefix("## ") {
            inside = title.trim() == heading;
            continue;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// `scope` without its **Out** list.
fn without_out(scope: &str) -> String {
    let mut out = String::new();
    let mut in_out = false;
    for line in scope.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("**Out") {
            in_out = true;
        } else if trimmed.starts_with("**") {
            in_out = false;
        }
        if !in_out {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// The items of a list: a line starting `1.`, `-` or `*` starts one, and
/// the lines after it, up to the next, continue it.
fn items(text: &str) -> Vec<String> {
    let mut found: Vec<String> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        let digits = trimmed.len()
            - trimmed
                .trim_start_matches(|c: char| c.is_ascii_digit())
                .len();
        let numbered = digits > 0 && trimmed[digits..].starts_with(". ");
        let bullet = trimmed.starts_with("- ") || trimmed.starts_with("* ");
        if numbered || bullet || found.is_empty() {
            found.push(trimmed.to_string());
        } else if let Some(last) = found.last_mut() {
            last.push(' ');
            last.push_str(trimmed);
        }
    }
    found
}

/// Reads one step: what its verbs create into `creates`, every name into
/// `names`.
fn read_item(item: &str, creates: &mut BTreeSet<Named>, names: &mut BTreeSet<Named>) {
    let mut armed = false;
    for (i, piece) in item.split('`').enumerate() {
        if i % 2 == 1 {
            if armed && let Some(name) = created_in(piece) {
                creates.insert(name);
            }
            names.extend(names_in(piece));
            continue;
        }
        for raw in piece.split_whitespace() {
            let word = raw
                .trim_matches(|c: char| !c.is_alphanumeric())
                .to_lowercase();
            if VERBS.contains(&word.as_str()) {
                armed = true;
            } else if !word.is_empty() && !FILLER.contains(&word.as_str()) {
                armed = false;
            }
            let end = raw.trim_end_matches(['*', '_', ')', '"', '\'']);
            if end.ends_with(['.', '!', '?', ';']) {
                armed = false;
            }
        }
    }
}

/// The keywords a code span may put before the name it declares.
const KEYWORDS: &[&str] = &[
    "pub",
    "pub(crate)",
    "fn",
    "struct",
    "enum",
    "trait",
    "type",
    "const",
    "static",
    "impl",
    "mod",
    "let",
];

/// Whether a span is a path or a file, which holds no name.
fn is_path(span: &str) -> bool {
    span.contains('/')
        || span
            .rsplit_once('.')
            .is_some_and(|(stem, ext)| !stem.is_empty() && !stem.ends_with('.') && !ext.is_empty())
}

/// Path segments that say where a path starts, not what holds a name.
const NO_QUALIFIER: &[&str] = &["crate", "self", "super", "Self"];

/// `segment` as a qualifier: an identifier [`NO_QUALIFIER`] doesn't list.
fn qualifier(segment: &str) -> Option<String> {
    let ident = !segment.is_empty()
        && segment
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !segment.starts_with(|c: char| c.is_ascii_digit());
    (ident && !NO_QUALIFIER.contains(&segment)).then(|| segment.to_string())
}

/// The name a code span declares: after its keywords, before its arguments
/// or generics, the last segment of a path, qualified by the one before.
fn created_in(span: &str) -> Option<Named> {
    if is_path(span) {
        return None;
    }
    let mut rest = span.trim();
    while let Some((first, tail)) = rest.split_once(' ') {
        if !KEYWORDS.contains(&first) {
            break;
        }
        rest = tail.trim_start();
    }
    let head = rest
        .split(['(', '<', '{', ' ', '=', ',', '!', '['])
        .next()
        .unwrap_or_default();
    // A field's `name: Type` ends at its one colon; a path's `::` doesn't.
    let head = head
        .split("::")
        .map(|segment| segment.split(':').next().unwrap_or_default())
        .collect::<Vec<_>>();
    let last = head.last().copied().unwrap_or_default();
    let before = head.len().checked_sub(2).map(|i| head[i]);
    is_name(last).then(|| Named {
        name: last.to_string(),
        qualifier: before.and_then(qualifier),
    })
}

/// The names in a code span: each identifier that is one ([`is_name`]),
/// qualified by the identifier just before it when only `::` stands
/// between.
fn names_in(span: &str) -> Vec<Named> {
    if is_path(span) {
        return Vec::new();
    }
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let mut found = Vec::new();
    let mut last: Option<(&str, usize)> = None;
    let mut at = 0;
    while let Some(offset) = span[at..].find(ident) {
        let start = at + offset;
        let end = span[start..]
            .find(|c: char| !ident(c))
            .map_or(span.len(), |n| start + n);
        let word = &span[start..end];
        if is_name(word) {
            let qualifier = last
                .filter(|&(_, previous)| &span[previous..start] == "::")
                .and_then(|(segment, _)| qualifier(segment));
            found.push(Named {
                name: word.to_string(),
                qualifier,
            });
        }
        last = Some((word, end));
        at = end;
    }
    found
}

/// An identifier with an `_` or a capital, of three letters or more, and
/// not a short all-capital word (`NNNN`, `JSON`).
fn is_name(word: &str) -> bool {
    let mut chars = word.chars();
    let starts = chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_');
    let ident = word.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    let underscore = word.contains('_');
    let capital = word.chars().any(|c| c.is_ascii_uppercase());
    let lower = word.chars().any(|c| c.is_ascii_lowercase());
    let shouted = !lower && !underscore && word.len() <= 4;
    starts
        && ident
        && word.len() >= 3
        && word.chars().any(|c| c.is_ascii_alphabetic())
        && (underscore || capital)
        && !shouted
}

/// A name's words, lower-cased: `release_all` is "release all", `ErrorCode`
/// "error code", `AIPlayer` "ai player".
fn split_words(name: &str) -> String {
    let chars: Vec<char> = name.chars().collect();
    let mut out = String::new();
    for (i, &c) in chars.iter().enumerate() {
        if c == '_' {
            out.push(' ');
            continue;
        }
        let previous = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1);
        let after_lower = previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit());
        // The last capital of an acronym starts the next word: `AIPlayer`.
        let ends_acronym = previous.is_some_and(|p| p.is_ascii_uppercase())
            && next.is_some_and(char::is_ascii_lowercase);
        if c.is_ascii_uppercase() && (after_lower || ends_acronym) {
            out.push(' ');
        }
        out.push(c.to_ascii_lowercase());
    }
    out
}

/// Whether `text` has `name` as a whole identifier.
fn has_name(text: &str, name: &str) -> bool {
    let ident = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(name).any(|(at, _)| {
        !text[..at].chars().next_back().is_some_and(ident)
            && !text[at + name.len()..].chars().next().is_some_and(ident)
    })
}

/// Whether lower-cased `text` says `phrase` as whole words.
fn has_phrase(text: &str, phrase: &str) -> bool {
    super::has_phrase(text, phrase)
}

/// Which of `names` a tracked `.rs` file has as a word, this command's own
/// files aside: `git grep -w -o`, [`BATCH`] names a call.
fn existing(root: &Path, names: &BTreeSet<String>) -> Result<BTreeSet<String>, String> {
    let mut found = BTreeSet::new();
    let names: Vec<&String> = names.iter().collect();
    for batch in names.chunks(BATCH) {
        let mut command = Command::new("git");
        command
            .args(["grep", "-w", "-o", "-h", "-I", "-F"])
            .current_dir(root);
        for name in batch {
            command.arg("-e").arg(name);
        }
        // This command's own examples name names no code has.
        command.args([
            "--",
            "*.rs",
            ":!crates/xtask/src/tickets/doubt.rs",
            ":!crates/xtask/src/tickets/doubt/",
        ]);
        let output = command
            .output()
            .map_err(|e| format!("git doesn't run: {e}"))?;
        // 1 is "nothing found".
        if !output.status.success() && output.status.code() != Some(1) {
            return Err(format!(
                "`git grep` failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        found.extend(
            String::from_utf8_lossy(&output.stdout)
                .lines()
                .map(|l| l.trim().to_string()),
        );
    }
    Ok(found)
}

/// The doubts as text: a heading for each kind, a line for each doubt.
pub fn render(doubts: &[Doubt]) -> String {
    let mut out = String::new();
    let mut kind = None;
    for doubt in doubts {
        if kind != Some(doubt.kind) {
            kind = Some(doubt.kind);
            let _ = writeln!(out, "{}:", doubt.kind.heading());
        }
        let _ = writeln!(out, "  {}", doubt.evidence);
    }
    let _ = writeln!(out, "{} doubts, warnings only", doubts.len());
    out
}

/// `tickets doubt [NNNN…] [--json]`: the doubts on the open tickets, those
/// naming one of `ids` when there are any, and the warnings.
pub fn run(root: &Path, ids: &[String], json: bool) -> Result<(String, Vec<String>), String> {
    let (resources, mut repo, mut warnings) = footprint::read_repo(root)?;
    // Co-change guesses areas a ticket may touch, not what it makes.
    repo.history.clear();
    warnings.retain(|w| !w.contains("co-change"));
    let uses = crate_uses(root)?;
    let dir = root.join("tickets").join("open");
    let files = super::read_ticket_files(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let mut tickets = Vec::new();
    for (name, content) in files {
        let path = format!("tickets/open/{name}");
        let ticket = super::parse_ticket(path, super::Folder::Open, &name, &content);
        let Some(id) = ticket.fields.id.clone() else {
            continue;
        };
        let clauses: BTreeSet<String> = ticket
            .clauses
            .iter()
            .flat_map(|c| c.ids.iter().cloned())
            .collect();
        let fields = ticket.fields;
        let print = footprint::predict(&id, &fields.touches, &fields.body, &resources, &repo);
        let mut open = Open::read(
            &id,
            fields.blocked_by.unwrap_or_default(),
            clauses,
            &fields.body,
            &repo.template,
            print,
        );
        open.sees = sees(&open.footprint, &uses);
        tickets.push(open);
    }
    let created: BTreeSet<String> = tickets
        .iter()
        .flat_map(|t| t.creates.iter().map(|n| n.name.clone()))
        .collect();
    let existing = existing(root, &created)?;
    let vocabulary = match fs::read_to_string(root.join(VOCABULARY)) {
        Ok(text) => {
            let entries = parse_vocabulary(&text)?;
            let glossary = fs::read_to_string(root.join(GLOSSARY)).unwrap_or_default();
            warnings.extend(check_vocabulary(&entries, &glossary_words(&glossary)));
            entries
        }
        Err(e) => {
            warnings.push(format!("no second words: {VOCABULARY}: {e}"));
            Vec::new()
        }
    };
    let mut found = doubts(&tickets, &existing, &vocabulary);
    if !ids.is_empty() {
        found.retain(|d| d.tickets.iter().any(|t| ids.contains(t)));
    }
    let out = if json {
        crate::ticket_commands::to_json(Report { doubts: found })?
    } else {
        render(&found)
    };
    Ok((out, warnings))
}

#[cfg(test)]
mod tests;

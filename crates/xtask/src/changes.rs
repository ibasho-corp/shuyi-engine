//! `cargo xtask changes`: the change feed, what a game sees change in the
//! engine, one entry per build of the site from `main` (ticket 3455,
//! ADR-0169).
//!
//! An entry covers the first-parent commits since the last build's
//! (`listing.json`'s `commit`, exclusive) up to `--commit`, read with one
//! `git log` through a function the tests replace. It holds each commit, the
//! public API's lines removed, added and changed since the last build's
//! listings (`cargo xtask api-text --plain`), and the `Breaking:` and
//! `Behaviour:` lines and `migration` blocks of the commits' tickets.
//!
//! The live site is the feed's store: pages.yml fetches its
//! `changes/changes.json` and `changes/listing.json` into `--previous`, and
//! this writes them again, the new entry first, with `index.md` (for
//! agents) into `--out`. With no `listing.json` (the first build, or a lost
//! store) the entry starts the feed with no API diff; the changelog keeps
//! what came before.
//!
//! A release is tagged after the build of its commit, so each build also
//! gives an earlier entry's commit its tag. An earlier entry's line that was
//! published cut is made whole from its ticket (ADR-0338). A build at a commit that doesn't
//! descend from the feed's newest writes nothing. A `listing.json` that is
//! missing, or of another build than `changes.json`, is rebuilt: the entry
//! follows the feed's newest and lists no API diff (ADR-0256).

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::value::RawValue;

use crate::api_text::listed_path;
use crate::changelog::{
    REPO_URL, is_release_tag, migrations, subject_pr, subject_ticket, workspace_version,
};
use crate::tickets::{
    behaviour_lines, breaking_lines, read_ticket_files, says_none, wrapped_notes_lines,
};
use crate::unnamed::scrub;

#[cfg(test)]
mod tests;

/// The most `index.md` may weigh, in bytes: its newest entries are kept,
/// and the older ones are in `changes.json` alone.
pub const INDEX_BUDGET_BYTES: usize = 200_000;

/// The shape of `changes.json`; another fails the command.
pub const SCHEMA: u64 = 1;

/// The note of the feed's first entry.
pub const FIRST_NOTE: &str = "The feed starts here: earlier changes are in the changelog";

/// The note of an entry whose last build's listings are lost.
pub const NO_DIFF_NOTE: &str =
    "The API's changes aren't listed: the last build's listings are missing or another build's";

/// One line a commit: its sha, its date, its decoration and its subject.
const LOG_FORMAT: &str = "--format=%H%x09%cI%x09%D%x09%s";

/// One line a tag: its name, its object and, for an annotated tag, the
/// commit under it (empty for a light one).
const TAG_FORMAT: &str = "--format=%(refname:short)%09%(objectname)%09%(*objectname)";

/// How many characters of a sha the Markdown shows, and an agent searches.
const SHORT: usize = 12;

/// What `cargo xtask changes` was asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    /// The live site's `changes.json` and `listing.json`, either missing.
    pub previous: PathBuf,
    /// This build's listings, a `<crate>.txt` each.
    pub listings: PathBuf,
    /// Where the site's `changes/` is written.
    pub out: PathBuf,
    /// The site's address, ending in `/`.
    pub base_url: String,
    pub commit: String,
}

impl Options {
    /// `--previous <dir> --listings <dir> --out <dir> --base-url <url>
    /// --commit <sha>`, in any order, each once; `None` for anything else.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut values: HashMap<&str, &str> = HashMap::new();
        for pair in args.chunks(2) {
            let [flag, value] = pair else { return None };
            let name = match flag.as_str() {
                "--previous" | "--listings" | "--out" | "--base-url" | "--commit" => flag.as_str(),
                _ => return None,
            };
            if values.insert(name, value).is_some() {
                return None;
            }
        }
        let mut base_url = (*values.get("--base-url")?).to_owned();
        if !base_url.ends_with('/') {
            base_url.push('/');
        }
        Some(Self {
            previous: PathBuf::from(values.get("--previous")?),
            listings: PathBuf::from(values.get("--listings")?),
            out: PathBuf::from(values.get("--out")?),
            base_url,
            commit: (*values.get("--commit")?).to_owned(),
        })
    }
}

/// An entry of the feed: what one build of the site from `main` brought.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    /// The last build's commit, or `None` for the feed's first entry.
    pub from: Option<String>,
    pub to: String,
    /// The workspace `version` at `to`.
    pub version: String,
    /// Each first-parent commit of the range, oldest first.
    pub commits: Vec<Commit>,
    /// Each crate whose listing changed.
    pub api: Vec<CrateChange>,
    pub breaking: Vec<Line>,
    pub behaviour: Vec<Line>,
    pub migrations: Vec<FeedMigration>,
    /// Nothing a game sees: no API change, no line and no migration.
    pub quiet: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
}

/// A first-parent commit of `main`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Commit {
    pub sha: String,
    /// The committer's date, ISO 8601.
    pub date: String,
    pub subject: String,
    /// The `(#NNN)` on the subject's end.
    pub pr: Option<u64>,
    /// The `[NNNN]` on its start.
    pub ticket: Option<String>,
    /// The `vX.Y.Z` tag on the commit.
    pub tag: Option<String>,
}

/// What changed in one crate's listing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CrateChange {
    #[serde(rename = "crate")]
    pub krate: String,
    pub removed: Vec<String>,
    pub added: Vec<String>,
    pub changed: Vec<Changed>,
}

/// An item whose line changed: its path's one removed line and one added.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Changed {
    pub path: String,
    pub old: String,
    pub new: String,
}

/// A `Breaking:` or `Behaviour:` line of a ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Line {
    pub ticket: String,
    /// The crates it names, before its second `:`.
    pub crates: Vec<String>,
    pub text: String,
}

/// A `migration` block of a ticket ([`crate::changelog::Migration`]).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeedMigration {
    pub ticket: String,
    pub since: String,
    pub what: String,
    pub old: String,
    pub new: String,
    pub before: String,
    pub after: String,
    pub find: Vec<String>,
}

/// `listing.json`: the build's commit and its listings, the next build's
/// `--previous`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listings {
    pub commit: String,
    pub crates: BTreeMap<String, Vec<String>>,
}

/// `changes.json` as written: the previous entries are kept as they were,
/// but for one a release's tag was filled into or a cut line mended in.
#[derive(Serialize)]
struct FeedOut<'a> {
    schema: u64,
    repo: &'a str,
    entries: Vec<&'a RawValue>,
}

/// `changes.json` as read.
#[derive(Deserialize)]
struct FeedIn {
    schema: u64,
    entries: Vec<Box<RawValue>>,
}

// --- The entry ---------------------------------------------------------

/// The commits of `log` (newest first, as `git log` writes them), oldest
/// first.
pub fn parse_log(log: &str) -> Result<Vec<Commit>, String> {
    let mut commits = log
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.splitn(4, '\t').collect();
            let [sha, date, refs, subject] = parts[..] else {
                return Err(format!("git log: unexpected line `{line}`"));
            };
            Ok(Commit {
                sha: sha.to_owned(),
                date: date.to_owned(),
                subject: subject.to_owned(),
                pr: subject_pr(subject),
                ticket: subject_ticket(subject).map(str::to_owned),
                tag: refs
                    .split(", ")
                    .filter_map(|r| r.strip_prefix("tag: "))
                    .find(|t| is_release_tag(t))
                    .map(str::to_owned),
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    commits.reverse();
    Ok(commits)
}

/// Each release tag of `git for-each-ref` [`TAG_FORMAT`]'s `text`, by its
/// commit. A tag that isn't a release's is left out.
pub fn parse_tags(text: &str) -> Result<HashMap<String, String>, String> {
    let mut tags = HashMap::new();
    for line in text.lines().filter(|l| !l.trim().is_empty()) {
        let mut parts = line.split('\t');
        let (Some(name), Some(object), Some(peeled)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(format!("git for-each-ref: unexpected line `{line}`"));
        };
        let commit = if peeled.is_empty() { object } else { peeled };
        if is_release_tag(name) {
            tags.insert(commit.to_owned(), name.to_owned());
        }
    }
    Ok(tags)
}

/// Gives each commit of `entries` with no tag the one `tags` has for it, and
/// returns the entries that changed.
pub fn fill_tags(entries: &mut [Entry], tags: &HashMap<String, String>) -> Vec<usize> {
    let mut changed = Vec::new();
    for (at, entry) in entries.iter_mut().enumerate() {
        for commit in entry.commits.iter_mut().filter(|c| c.tag.is_none()) {
            if let Some(tag) = tags.get(&commit.sha) {
                commit.tag = Some(tag.clone());
                if changed.last() != Some(&at) {
                    changed.push(at);
                }
            }
        }
    }
    changed
}

/// The `git log` arguments of the range after `from` up to `to`, or of `to`
/// alone.
fn log_args<'a>(from: Option<&'a str>, to: &'a str, range: &'a mut String) -> Vec<&'a str> {
    match from {
        Some(from) => {
            *range = format!("{from}..{to}");
            vec!["log", "--first-parent", LOG_FORMAT, range.as_str()]
        }
        None => vec!["log", "-1", LOG_FORMAT, to],
    }
}

/// The path of a listing line's item, or `None` for a line with none (an
/// `impl`). A generic's parameters inside the path are left out
/// (`shuyi_ui::Grid<T>::get` is `shuyi_ui::Grid::get`), so each method of a
/// generic type keeps a path of its own.
pub fn item_path(line: &str) -> Option<String> {
    listed_path(line)
}

/// The lines of `from` not in `to`, each as many times as it is there more
/// often, in `from`'s order.
fn missing(from: &[String], to: &[String]) -> Vec<String> {
    let mut left: HashMap<&str, usize> = HashMap::new();
    for line in to {
        *left.entry(line).or_default() += 1;
    }
    from.iter()
        .filter(|line| match left.get_mut(line.as_str()) {
            Some(n) if *n > 0 => {
                *n -= 1;
                false
            }
            _ => true,
        })
        .cloned()
        .collect()
}

/// What changed from `before` to `after` in the crate `krate`, or `None`
/// when nothing did. A path removed once and added once is one `changed`;
/// a path removed or added more than once is never paired.
pub fn diff_crate(krate: &str, before: &[String], after: &[String]) -> Option<CrateChange> {
    let mut removed = missing(before, after);
    let mut added = missing(after, before);
    if removed.is_empty() && added.is_empty() {
        return None;
    }
    let count = |lines: &[String]| {
        let mut paths: HashMap<String, usize> = HashMap::new();
        for path in lines.iter().filter_map(|line| item_path(line)) {
            *paths.entry(path).or_default() += 1;
        }
        paths
    };
    let (gone, new) = (count(&removed), count(&added));
    let once = |paths: &HashMap<String, usize>, path: &str| paths.get(path) == Some(&1);
    let mut changed = Vec::new();
    removed.retain(|old| {
        let Some(path) = item_path(old) else {
            return true;
        };
        if !once(&gone, &path) || !once(&new, &path) {
            return true;
        }
        let at = added
            .iter()
            .position(|line| item_path(line).as_deref() == Some(path.as_str()));
        let Some(at) = at else { return true };
        changed.push(Changed {
            path,
            old: old.clone(),
            new: added.remove(at),
        });
        false
    });
    Some(CrateChange {
        krate: krate.to_owned(),
        removed,
        added,
        changed,
    })
}

/// What changed from the `before` listings to the `after` ones, a crate at
/// a time in the crates' order. A crate in one only is all added, or all
/// removed.
pub fn diff(
    before: &BTreeMap<String, Vec<String>>,
    after: &BTreeMap<String, Vec<String>>,
) -> Vec<CrateChange> {
    let names: BTreeSet<&String> = before.keys().chain(after.keys()).collect();
    names
        .into_iter()
        .filter_map(|name| {
            let side =
                |map: &BTreeMap<String, Vec<String>>| map.get(name).cloned().unwrap_or_default();
            diff_crate(name, &side(before), &side(after))
        })
        .collect()
}

/// A ticket's line, from its `mark` on: the crates before its second `:`,
/// and the rest.
pub fn read_line(ticket: &str, line: &str, mark: &str) -> Line {
    let rest = line.strip_prefix(mark).unwrap_or(line).trim();
    let (crates, text) = match rest.split_once(':') {
        Some((crates, text)) => (
            crates
                .split(',')
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .map(str::to_owned)
                .collect(),
            text.trim(),
        ),
        None => (Vec::new(), rest),
    };
    Line {
        ticket: ticket.to_owned(),
        crates,
        text: text.to_owned(),
    }
}

/// A range's tickets' `Breaking:` lines, `Behaviour:` lines and
/// `migration` blocks.
type TicketLines = (Vec<Line>, Vec<Line>, Vec<FeedMigration>);

/// What the tickets of `commits` say a game sees: their `Breaking:` and
/// `Behaviour:` lines and their `migration` blocks, a ticket once, in the
/// commits' order. `done` is `tickets/done/`'s files; a ticket not there
/// says nothing.
fn ticket_lines(commits: &[Commit], done: &[(String, String)]) -> Result<TicketLines, String> {
    let (mut breaking, mut behaviour, mut blocks) = (Vec::new(), Vec::new(), Vec::new());
    let mut seen = BTreeSet::new();
    for id in commits.iter().filter_map(|c| c.ticket.as_deref()) {
        if !seen.insert(id) {
            continue;
        }
        let prefix = format!("{id}-");
        let Some((file, content)) = done.iter().find(|(file, _)| file.starts_with(&prefix)) else {
            continue;
        };
        let content = content.replace("\r\n", "\n");
        breaking.extend(
            breaking_lines(&content)
                .into_iter()
                .map(|l| read_line(id, &l, "Breaking:")),
        );
        behaviour.extend(
            behaviour_lines(&content)
                .into_iter()
                .map(|l| read_line(id, &l, "Behaviour:")),
        );
        let path = format!("tickets/done/{file}");
        blocks.extend(
            migrations(&path, &content)?
                .into_iter()
                .map(|m| FeedMigration {
                    ticket: id.to_owned(),
                    since: m.since,
                    what: m.what,
                    old: m.old,
                    new: m.new,
                    before: m.before,
                    after: m.after,
                    find: m.find,
                }),
        );
    }
    Ok((breaking, behaviour, blocks))
}

/// Makes whole each line of `entries` that was published cut at its first
/// line's end, as entries were before ticket 4084, and returns the entries
/// that changed. A line is changed only when it is exactly the first line of
/// a longer one in its ticket, so an entry whose lines are whole, or whose
/// ticket was edited since, stays as it was. `done` is `tickets/done/`'s
/// files.
pub fn mend_lines(entries: &mut [Entry], done: &[(String, String)]) -> Vec<usize> {
    // The published text has no name of a game that isn't out.
    let read =
        |ticket: &str, line: &str, mark: &str| read_line(ticket, &scrub(line.to_owned()), mark);
    let mut whole: HashMap<(String, &str), Vec<(Line, Line)>> = HashMap::new();
    let mut lines_of = |ticket: &str, mark: &'static str| {
        whole
            .entry((ticket.to_owned(), mark))
            .or_insert_with(|| {
                let prefix = format!("{ticket}-");
                let Some((_, content)) = done.iter().find(|(file, _)| file.starts_with(&prefix))
                else {
                    return Vec::new();
                };
                wrapped_notes_lines(content, mark)
                    .into_iter()
                    .filter(|lines| lines.len() > 1 && !says_none(lines[0], mark))
                    .map(|lines| {
                        (
                            read(ticket, lines[0], mark),
                            read(ticket, &lines.join(" "), mark),
                        )
                    })
                    .collect()
            })
            .clone()
    };
    let mut changed = Vec::new();
    for (at, entry) in entries.iter_mut().enumerate() {
        let breaking = entry.breaking.iter_mut().map(|l| ("Breaking:", l));
        let behaviour = entry.behaviour.iter_mut().map(|l| ("Behaviour:", l));
        let mut mended = false;
        for (mark, line) in breaking.chain(behaviour) {
            let lines = lines_of(&line.ticket, mark);
            if let Some((_, whole)) = lines.into_iter().find(|(first, _)| first == line) {
                *line = whole;
                mended = true;
            }
        }
        if mended {
            changed.push(at);
        }
    }
    changed
}

/// What [`build`] reads.
pub struct Inputs<'a> {
    /// The last build's listings, if the live site has them.
    pub previous: Option<&'a Listings>,
    /// The `to` of the live feed's newest entry, if it has one.
    pub feed_end: Option<&'a str>,
    pub listings: &'a BTreeMap<String, Vec<String>>,
    pub commit: &'a str,
    pub version: &'a str,
    /// `tickets/done/`'s files.
    pub done: &'a [(String, String)],
}

/// The new entry, or `None` when the last build was at this commit already.
/// A commit the last build's doesn't lead to (an old run started again) is
/// an error.
pub fn build(
    inputs: &Inputs,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Option<Entry>, String> {
    let from = inputs
        .feed_end
        .or_else(|| inputs.previous.map(|p| p.commit.as_str()));
    if from == Some(inputs.commit) {
        return Ok(None);
    }
    // Not `--is-ancestor`: `git` answers "no" and "failed" alike.
    if let Some(from) = from
        && git(&["merge-base", from, inputs.commit])?.trim() != from
    {
        return Err(format!(
            "the live feed is at {}, which {} doesn't descend from: run Pages on main's tip \
             instead",
            short(from),
            short(inputs.commit)
        ));
    }
    let mut range = String::new();
    let log = git(&log_args(from, inputs.commit, &mut range))?;
    let commits = parse_log(&log)?;
    let api = inputs
        .previous
        .map_or_else(Vec::new, |p| diff(&p.crates, inputs.listings));
    let (breaking, behaviour, migrations) = ticket_lines(&commits, inputs.done)?;
    let note = match (from, inputs.previous) {
        (None, _) => Some(FIRST_NOTE),
        (Some(_), None) => Some(NO_DIFF_NOTE),
        (Some(_), Some(_)) => None,
    };
    // An entry with no API diff may hold one, so it is never quiet.
    let quiet = note != Some(NO_DIFF_NOTE)
        && api.is_empty()
        && breaking.is_empty()
        && behaviour.is_empty()
        && migrations.is_empty();
    Ok(Some(Entry {
        from: from.map(str::to_owned),
        to: inputs.commit.to_owned(),
        version: inputs.version.to_owned(),
        commits,
        api,
        breaking,
        behaviour,
        migrations,
        quiet,
        note: note.map(str::to_owned),
    }))
}

// --- The files ---------------------------------------------------------

fn short(sha: &str) -> &str {
    sha.get(..SHORT).unwrap_or(sha)
}

/// An entry's range: `from..to`, or `to` alone for the first.
fn range(entry: &Entry) -> String {
    match &entry.from {
        Some(from) => format!("`{}..{}`", short(from), short(&entry.to)),
        None => format!("`{}`", short(&entry.to)),
    }
}

fn pr_link(pr: u64) -> String {
    format!("[#{pr}]({REPO_URL}/pull/{pr})")
}

/// Writes `lines`, each already signed, in a `diff` fence.
fn fence(out: &mut String, lines: impl Iterator<Item = String>) {
    out.push_str("```diff\n");
    for line in lines {
        out.push_str(&line);
        out.push('\n');
    }
    out.push_str("```\n\n");
}

/// The section of `index.md` of an entry that isn't quiet.
fn section(entry: &Entry) -> String {
    let mut out = format!("## {}, {}", range(entry), entry.version);
    let prs: Vec<String> = entry
        .commits
        .iter()
        .filter_map(|c| c.pr)
        .map(pr_link)
        .collect();
    if !prs.is_empty() {
        let _ = write!(out, ": {}", prs.join(", "));
    }
    let _ = write!(out, "\n\n<a id=\"{}\"></a>\n\n", short(&entry.to));
    if let Some(note) = &entry.note {
        let _ = write!(out, "{note}.\n\n");
    }
    for commit in &entry.commits {
        let _ = write!(
            out,
            "- `{}` {} {}",
            short(&commit.sha),
            commit.date.get(..10).unwrap_or(&commit.date),
            commit.subject
        );
        if let Some(tag) = &commit.tag {
            let _ = write!(out, " (tag `{tag}`)");
        }
        out.push('\n');
    }
    out.push('\n');
    for krate in &entry.api {
        let _ = write!(out, "### API of `{}`\n\n", krate.krate);
        if !krate.changed.is_empty() {
            out.push_str("Changed:\n\n");
            fence(
                &mut out,
                krate
                    .changed
                    .iter()
                    .flat_map(|c| [format!("- {}", c.old), format!("+ {}", c.new)]),
            );
        }
        if !krate.removed.is_empty() {
            out.push_str("Removed:\n\n");
            fence(&mut out, krate.removed.iter().map(|l| format!("- {l}")));
        }
        if !krate.added.is_empty() {
            out.push_str("Added:\n\n");
            fence(&mut out, krate.added.iter().map(|l| format!("+ {l}")));
        }
    }
    for (title, lines) in [
        ("Breaking", &entry.breaking),
        ("Behaviour", &entry.behaviour),
    ] {
        if lines.is_empty() {
            continue;
        }
        let _ = write!(out, "### {title}\n\n");
        for line in lines {
            let _ = writeln!(
                out,
                "- {}: {} (ticket {})",
                line.crates.join(", "),
                line.text,
                line.ticket
            );
        }
        out.push('\n');
    }
    if !entry.migrations.is_empty() {
        out.push_str("### Migrations\n\n");
        for m in &entry.migrations {
            let _ = write!(
                out,
                "#### {} (ticket {})\n\nBefore:\n\n```rust\n{}\n```\n\nAfter:\n\n```rust\n{}\n```\n\n",
                m.what,
                m.ticket,
                m.before.trim_end(),
                m.after.trim_end()
            );
        }
    }
    out
}

/// The line of `index.md` of a quiet entry: its range, and its commits so a
/// pin among them is found.
fn quiet_line(entry: &Entry) -> String {
    let shas: Vec<String> = entry
        .commits
        .iter()
        .map(|c| format!("`{}`", short(&c.sha)))
        .collect();
    let mut out = format!(
        "- {}, {}: nothing a game sees; commits {}",
        range(entry),
        entry.version,
        shas.join(", ")
    );
    if let Some(note) = &entry.note {
        let _ = write!(out, ". {note}");
    }
    out.push_str(".\n\n");
    out
}

/// `index.md`: its header, then each entry newest first, under `budget`
/// bytes; the last line names `changes.json`.
pub fn index(entries: &[Entry], base_url: &str, budget: usize) -> String {
    let json = format!("[changes.json]({base_url}changes/changes.json)");
    let mut out = format!(
        "# Shuyi Engine: the change feed\n\n\
         What a game sees change in the engine, as it lands on `main`: an entry per build of the \
         site, newest first. An entry covers a range of first-parent commits of `main`, and holds \
         the public API's lines changed, removed and added (`cargo public-api --simplified`), each \
         ticket's `Breaking:` and `Behaviour:` lines, and its migration blocks: what a game's code \
         was, and what it becomes. {json} holds every entry, with each field; an entry with \
         nothing a game sees is one line here.\n\n\
         To find what is new to a game, search this file for the first {SHORT} characters of your \
         `Cargo.lock`'s engine commit; every entry above it is new to you. The entry that holds it \
         may hold changes you have already: its commits after yours are new.\n\n"
    );
    let mut cut = None;
    for (at, entry) in entries.iter().enumerate() {
        let text = if entry.quiet {
            quiet_line(entry)
        } else {
            section(entry)
        };
        // Room for the last line, which is shorter than 300 bytes.
        if out.len() + text.len() + 300 > budget {
            cut = Some(at);
            break;
        }
        out.push_str(&text);
    }
    match cut {
        Some(at) => {
            let _ = writeln!(
                out,
                "Older entries, from {} back, are in {json} only.",
                range(&entries[at])
            );
        }
        None => {
            let _ = writeln!(
                out,
                "That is every entry; {json} holds them with every field."
            );
        }
    }
    out
}

// --- atom.xml ----------------------------------------------------------

/// How many entries `atom.xml` holds, the newest (ticket 3460).
pub const ATOM_CAP: usize = 50;

/// `text` with XML's five entities.
pub fn escape_xml(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(c),
        }
    }
    out
}

/// Whether a person reading `atom.xml` gets `entry`: a `Breaking:` or
/// `Behaviour:` line, or an item removed or changed.
fn for_people(entry: &Entry) -> bool {
    !entry.breaking.is_empty()
        || !entry.behaviour.is_empty()
        || entry
            .api
            .iter()
            .any(|c| !c.removed.is_empty() || !c.changed.is_empty())
}

/// The date of `entry`'s last commit.
fn last_date(entry: &Entry) -> &str {
    entry.commits.last().map_or("", |c| c.date.as_str())
}

/// The `<entry>` of `atom.xml` for `entry`.
fn atom_entry(entry: &Entry, base_url: &str) -> String {
    let changed: usize = entry.api.iter().map(|c| c.changed.len()).sum();
    let removed: usize = entry.api.iter().map(|c| c.removed.len()).sum();
    let title = format!(
        "{}, {}: {} breaking, {} behaviour, {changed} changed, {removed} removed",
        range(entry).replace('`', ""),
        entry.version,
        entry.breaking.len(),
        entry.behaviour.len(),
    );
    let mut content = String::new();
    for (mark, lines) in [
        ("Breaking", &entry.breaking),
        ("Behaviour", &entry.behaviour),
    ] {
        for line in lines {
            let _ = writeln!(
                content,
                "{mark}: {}: {} (ticket {})",
                line.crates.join(", "),
                line.text,
                line.ticket
            );
        }
    }
    for krate in &entry.api {
        for c in &krate.changed {
            let _ = writeln!(content, "Changed: {}", c.path);
        }
        for line in &krate.removed {
            let _ = writeln!(content, "Removed: {line}");
        }
    }
    format!(
        "  <entry>\n    <title>{}</title>\n    <link href=\"{}\"/>\n    <id>{}</id>\n    \
         <updated>{}</updated>\n    <content type=\"text\">{}</content>\n  </entry>\n",
        escape_xml(&title),
        escape_xml(&format!("{base_url}changes/index.md#{}", short(&entry.to))),
        escape_xml(&format!("{REPO_URL}/commit/{}", entry.to)),
        escape_xml(last_date(entry)),
        escape_xml(content.trim_end()),
    )
}

/// `atom.xml`, for people: an Atom 1.0 feed of the newest [`ATOM_CAP`]
/// entries, of `entries` (newest first), that have a break, a behaviour
/// line, or an item removed or changed.
pub fn atom(entries: &[Entry], base_url: &str) -> String {
    let own = format!("{base_url}changes/atom.xml");
    let updated = entries
        .first()
        .map_or("1970-01-01T00:00:00Z", |e| last_date(e));
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n\
         <feed xmlns=\"http://www.w3.org/2005/Atom\">\n  \
         <title>Shuyi Engine: the change feed</title>\n  \
         <subtitle>Every change a game sees, as it lands on main</subtitle>\n  \
         <link rel=\"self\" type=\"application/atom+xml\" href=\"{own}\"/>\n  \
         <link href=\"{}\"/>\n  <id>{own}</id>\n  <updated>{}</updated>\n  \
         <author><name>Shuyi Engine</name></author>\n",
        escape_xml(&format!("{base_url}changes/index.md")),
        escape_xml(updated),
        own = escape_xml(&own),
    );
    for entry in entries.iter().filter(|e| for_people(e)).take(ATOM_CAP) {
        out.push_str(&atom_entry(entry, base_url));
    }
    out.push_str("</feed>\n");
    out
}

// --- The command -------------------------------------------------------

/// The files `run` writes, by name, and what it says.
pub struct Written {
    pub files: Vec<(&'static str, String)>,
    pub note: String,
    pub warning: Option<String>,
}

/// Reads `name` in `dir`, or `None` when it isn't there.
fn read_optional(dir: &Path, name: &str) -> Result<Option<String>, String> {
    let path = dir.join(name);
    match fs::read_to_string(&path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// Each `<crate>.txt` of `dir`, its lines.
pub fn read_listings(dir: &Path) -> Result<BTreeMap<String, Vec<String>>, String> {
    let at = |e: std::io::Error| format!("{}: {e}", dir.display());
    let mut out = BTreeMap::new();
    for item in fs::read_dir(dir).map_err(at)? {
        let path = item.map_err(at)?.path();
        let Some(name) = path
            .extension()
            .is_some_and(|ext| ext == "txt")
            .then(|| path.file_stem().and_then(|s| s.to_str()))
            .flatten()
        else {
            continue;
        };
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        out.insert(
            name.to_owned(),
            text.lines()
                .filter(|l| !l.trim().is_empty())
                .map(str::to_owned)
                .collect(),
        );
    }
    if out.is_empty() {
        return Err(format!("{}: no listing (`<crate>.txt`)", dir.display()));
    }
    Ok(out)
}

/// `entry` as `changes.json` holds it, pretty and indented as an item of
/// `entries`, so a line is a field and the next build keeps it as it is.
fn raw_entry(entry: &Entry) -> Result<Box<RawValue>, String> {
    let at = |e: serde_json::Error| format!("changes.json: {e}");
    let pretty = serde_json::to_string_pretty(entry).map_err(at)?;
    RawValue::from_string(pretty.replace('\n', "\n    ")).map_err(at)
}

/// What the live site holds of the feed.
struct Previous {
    /// `changes.json`'s entries as written, and as read.
    raw: Vec<Box<RawValue>>,
    entries: Vec<Entry>,
    listing: Option<Listings>,
}

/// Reads the live feed's two files from `dir`, either missing.
fn read_previous(dir: &Path) -> Result<Previous, String> {
    let raw = match read_optional(dir, "changes.json")? {
        Some(text) => {
            let feed: FeedIn =
                serde_json::from_str(&text).map_err(|e| format!("changes.json: {e}"))?;
            if feed.schema != SCHEMA {
                return Err(format!(
                    "changes.json: its schema is {}, and this writes schema {SCHEMA}: move the \
                     feed to the new schema in the PR that changes it",
                    feed.schema
                ));
            }
            feed.entries
        }
        None => Vec::new(),
    };
    let listing = read_optional(dir, "listing.json")?
        .map(|text| {
            serde_json::from_str::<Listings>(&text).map_err(|e| format!("listing.json: {e}"))
        })
        .transpose()?;
    let entries: Vec<Entry> = raw
        .iter()
        .enumerate()
        .map(|(at, raw)| {
            serde_json::from_str(raw.get())
                .map_err(|e| format!("changes.json: entry {at} isn't schema {SCHEMA}'s: {e}"))
        })
        .collect::<Result<_, String>>()?;
    Ok(Previous {
        raw,
        entries,
        listing,
    })
}

/// The warning for a `listing.json` of another build than the feed's newest
/// entry, which is then left out: failing would stop every publish, and no
/// run again would repair the pair.
fn stale_listing(entries: &[Entry], listing: Option<&Listings>) -> Option<String> {
    let (newest, listing) = (entries.first()?, listing?);
    (newest.to != listing.commit).then(|| {
        format!(
            "changes.json ends at {} and listing.json is of {}: they are two builds' files, so \
             listing.json is written again and no API diff is made against it",
            short(&newest.to),
            short(&listing.commit)
        )
    })
}

/// Makes the feed's files from the checkout at `root`, `options`' folders
/// and the history through `git`.
pub fn run(
    root: &Path,
    options: &Options,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Written, String> {
    let Previous {
        raw: mut previous_raw,
        mut entries,
        listing: mut previous,
    } = read_previous(&options.previous)?;
    let warning = stale_listing(&entries, previous.as_ref());
    if warning.is_some() {
        previous = None;
    }
    let listings = read_listings(&options.listings)?;
    let manifest =
        fs::read_to_string(root.join("Cargo.toml")).map_err(|e| format!("Cargo.toml: {e}"))?;
    let version = workspace_version(&manifest)?;
    let done = read_ticket_files(&root.join("tickets").join("done"))
        .map_err(|e| format!("tickets/done: {e}"))?;
    let entry = build(
        &Inputs {
            previous: previous.as_ref(),
            feed_end: entries.first().map(|e| e.to.as_str()),
            listings: &listings,
            commit: &options.commit,
            version: &version,
            done: &done,
        },
        git,
    )?;

    // A release is tagged after its commit's build, so look again.
    let filled = if entries.is_empty() {
        Vec::new()
    } else {
        let tags = parse_tags(&git(&["for-each-ref", TAG_FORMAT, "refs/tags"])?)?;
        fill_tags(&mut entries, &tags)
    };
    let mended = mend_lines(&mut entries, &done);
    for &at in filled.iter().chain(&mended) {
        previous_raw[at] = raw_entry(&entries[at])?;
    }
    let new_raw = entry.as_ref().map(raw_entry).transpose()?;
    let raws: Vec<&RawValue> = new_raw
        .as_deref()
        .into_iter()
        .chain(previous_raw.iter().map(AsRef::as_ref))
        .collect();
    let entries: Vec<Entry> = entry.clone().into_iter().chain(entries).collect();
    let feed = serde_json::to_string_pretty(&FeedOut {
        schema: SCHEMA,
        repo: REPO_URL,
        entries: raws,
    })
    .map_err(|e| format!("changes.json: {e}"))?;
    let listing = serde_json::to_string_pretty(&Listings {
        commit: options.commit.clone(),
        crates: listings,
    })
    .map_err(|e| format!("listing.json: {e}"))?;
    let note = match &entry {
        Some(e) => format!(
            "changes: {} entries; the new one, {}, has {} commits{}",
            entries.len(),
            range(e).replace('`', ""),
            e.commits.len(),
            if e.quiet {
                " and nothing a game sees"
            } else {
                ""
            }
        ),
        None => format!(
            "changes: {} entries; the last build was at this commit, so none is new",
            entries.len()
        ),
    };
    let note = match filled.len() {
        0 => note,
        n => format!("{note}; entries given a release's tag: {n}"),
    };
    let note = match mended.len() {
        0 => note,
        n => format!("{note}; entries whose lines were made whole: {n}"),
    };
    Ok(Written {
        files: vec![
            // A game that isn't out yet is named in no text of the feed, the
            // entries of earlier builds included (ticket 4725).
            ("changes.json", scrub(feed + "\n")),
            ("listing.json", listing + "\n"),
            (
                "index.md",
                scrub(index(&entries, &options.base_url, INDEX_BUDGET_BYTES)),
            ),
            ("atom.xml", scrub(atom(&entries, &options.base_url))),
        ],
        note,
        warning,
    })
}

/// Writes `written`'s files into `dir`.
pub fn write(dir: &Path, written: &Written) -> Result<(), String> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for (name, text) in &written.files {
        let path = dir.join(name);
        fs::write(&path, text).map_err(|e| format!("{}: {e}", path.display()))?;
    }
    Ok(())
}

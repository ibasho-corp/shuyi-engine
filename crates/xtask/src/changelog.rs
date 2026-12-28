//! `cargo xtask changelog`: the changelog, written from the repository
//! (ticket 2804).
//!
//! Nobody writes it by hand. Its sources are the tickets in `tickets/done/`
//! (`id`, `title`, `type`, `completed` and the completion notes' `Breaking:`
//! lines and `migration` blocks) and `git log --first-parent`, whose one
//! commit per PR is titled `[NNNN] …` for a ticket. A commit's decoration
//! names the release tag (`vX.Y.Z`) it is, and every older commit belongs to
//! that release. Before any tag the entries group by month, and the site keeps
//! those months' posts beside the tags' (ADR-0262).
//!
//! Three outputs: Markdown on stdout, the same as Zola pages (`--site`), and
//! the Keep a Changelog shape for `CHANGELOG.md`. The one call to `git` goes
//! through a function the tests replace with a fake history.

use std::collections::HashMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use serde::Deserialize;

use crate::install_lines::{LINES, SITE};
use crate::tickets::{
    behaviour_lines, breaking_lines, extract_frontmatter, read_ticket_files, security_lines,
};
use crate::unnamed;

pub(crate) mod bump;

/// The repository, for the links to a ticket and a PR.
pub(crate) const REPO_URL: &str = "https://github.com/ibasho-corp/shuyi-engine";
/// A release post's introduction, if Nick or Claude wrote one, is
/// `INTRO_DIR/<tag>.md` (relative to the repository's root).
const INTRO_DIR: &str = "site/content/news/intro";
/// Where `--site` writes the posts, below its content folder.
const POSTS_DIR: &str = "news/generated";
/// The `_index.md` of [`POSTS_DIR`]: without it Zola takes the posts for
/// orphans, on no list and in no feed. `transparent` puts them in News.
const POSTS_INDEX: &str = "+++\ntitle = \"Generated posts\"\nsort_by = \"date\"\n\
                           transparent = true\nrender = false\npage_template = \"post.html\"\n+++\n";

/// The `git log` the history is read from, one line a commit: its date, its
/// decoration and its subject.
const LOG_ARGS: &[&str] = &["log", "--first-parent", "HEAD", "--format=%cs%x09%D%x09%s"];

/// The output's shape.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Markdown,
    KeepAChangelog,
}

/// What `cargo xtask changelog` was asked for.
pub struct Options {
    /// The Zola content folder to write the pages in, instead of stdout.
    pub site: Option<PathBuf>,
    pub format: Format,
    /// The revision the PR's new done tickets are read against (`--base`);
    /// without it, where `HEAD` left `origin/main`, else `main` (ticket 2058).
    pub base: Option<String>,
    /// With `--format keep-a-changelog`, the one version (`X.Y.Z`) whose
    /// section is written, as its GitHub Release's text (`--release`).
    pub release: Option<String>,
    /// With `--release`, the version the archives' names carry, if not the
    /// release's: a rehearsal's is `X.Y.Z-pre.<commit>` (`--archives`).
    pub archives: Option<String>,
}

/// The most bytes [`release_text`] writes: GitHub refuses a Release whose
/// text is over 125,000 characters, and the first release's section is
/// about 900 KB.
const RELEASE_TEXT: usize = 120_000;
/// The limit holds the line that says a text was cut.
const _: () = assert!(RELEASE_TEXT > CUT.len());

impl Options {
    /// Reads `[--site <dir>] [--format markdown|keep-a-changelog] [--release
    /// <X.Y.Z> [--archives <version>]] [--base <rev>]`, or `None` when they
    /// are wrong (`--site` has its own shape, `--release` is of the Keep a
    /// Changelog one, and `--archives` is of `--release`).
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut site = None;
        let mut format = Format::Markdown;
        let mut base = None;
        let mut release = None;
        let mut archives = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match (arg.as_str(), rest.next()) {
                ("--site", Some(dir)) => site = Some(PathBuf::from(dir)),
                ("--base", Some(rev)) => base = Some(rev.clone()),
                ("--release", Some(version)) => release = Some(version.clone()),
                ("--archives", Some(version)) => archives = Some(version.clone()),
                ("--format", Some(f)) if f == "markdown" => format = Format::Markdown,
                ("--format", Some(f)) if f == "keep-a-changelog" => {
                    format = Format::KeepAChangelog;
                }
                _ => return None,
            }
        }
        if site.is_some() && format != Format::Markdown {
            return None;
        }
        if release.is_some() && format != Format::KeepAChangelog {
            return None;
        }
        if archives.is_some() && release.is_none() {
            return None;
        }
        Some(Self {
            site,
            format,
            base,
            release,
            archives,
        })
    }
}

/// A `migration` block of a ticket's completion notes (ticket 2804): how a
/// game moves over one break. 2523 reuses the reader.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Migration {
    /// The engine version that first has the change, `X.Y.Z`.
    pub since: String,
    /// One sentence.
    pub what: String,
    /// The old path or signature.
    pub old: String,
    /// The new one.
    pub new: String,
    /// A game's code before.
    pub before: String,
    /// A game's code after.
    pub after: String,
    /// Literal strings in `before` that are not in `after`, marking a call
    /// site in a game's code.
    #[serde(default)]
    pub find: Vec<String>,
    /// The line of the block's fence, counted from 1.
    #[serde(skip)]
    pub line: usize,
}

impl Migration {
    fn check(&self) -> Result<(), String> {
        if self.since == SINCE_PLACEHOLDER {
            return Err(format!(
                "`since` is `{SINCE_PLACEHOLDER}`: write the workspace `version` of the root \
                 `Cargo.toml`"
            ));
        }
        let parts: Vec<&str> = self.since.split('.').collect();
        if parts.len() != 3
            || parts
                .iter()
                .any(|p| p.is_empty() || !p.chars().all(|c| c.is_ascii_digit()))
        {
            return Err(format!("`since` is `{}`, not `X.Y.Z`", self.since));
        }
        for needle in &self.find {
            if !self.before.contains(needle.as_str()) {
                return Err(format!("`find` string `{needle}` is not in `before`"));
            }
            if self.after.contains(needle.as_str()) {
                return Err(format!("`find` string `{needle}` is in `after`"));
            }
        }
        Ok(())
    }
}

/// What `tickets/README.md`'s example writes for `since`: a ticket that
/// copies it is told what to write instead (ticket 2058).
const SINCE_PLACEHOLDER: &str = "<workspace version>";

/// The `migration` blocks under `## Completion notes` of a ticket's file, in
/// order. A block that doesn't parse is an error naming `file` and the line
/// its fence is on.
pub(crate) fn migrations(file: &str, content: &str) -> Result<Vec<Migration>, String> {
    let content = content.replace("\r\n", "\n");
    let mut found = Vec::new();
    let mut in_notes = false;
    let mut lines = content.lines().enumerate();
    while let Some((n, line)) = lines.next() {
        if line.starts_with("# ") || line.starts_with("## ") {
            in_notes = line.trim_end() == "## Completion notes";
            continue;
        }
        let text = line.trim_start();
        if !in_notes || text.trim_end() != "```migration" {
            continue;
        }
        let at = format!("{file}:{}", n + 1);
        // A block under a list item is indented; YAML reads uniform
        // indentation as it is.
        let mut yaml = String::new();
        let mut closed = false;
        for (_, inner) in lines.by_ref() {
            if inner.trim() == "```" {
                closed = true;
                break;
            }
            yaml.push_str(inner);
            yaml.push('\n');
        }
        if !closed {
            return Err(format!("{at}: migration block is never closed"));
        }
        let mut block: Migration =
            serde_norway::from_str(&yaml).map_err(|e| format!("{at}: migration block: {e}"))?;
        block.line = n + 1;
        block
            .check()
            .map_err(|e| format!("{at}: migration block: {e}"))?;
        found.push(block);
    }
    Ok(found)
}

/// A ticket of `tickets/done/`, as the changelog needs it.
#[derive(Debug, Clone)]
struct Entry {
    id: String,
    title: String,
    kind: String,
    file: String,
    completed: String,
    /// The PR that merged it, if the history has one.
    pr: Option<u64>,
    breaking: Vec<String>,
    /// Its `Behaviour:` lines (ticket 2066): what a game sees change with no
    /// break.
    behaviour: Vec<String>,
    /// Its `Security:` lines (ticket 3512, ADR-0244 §6): a hole it fixed,
    /// listed before everything else.
    security: Vec<String>,
    migrations: Vec<Migration>,
}

#[derive(Deserialize)]
struct Front {
    id: String,
    title: String,
    #[serde(rename = "type")]
    kind: String,
    completed: Option<String>,
}

fn read_entry(file: &str, content: &str) -> Result<Entry, String> {
    let path = format!("tickets/done/{file}");
    let content = content.replace("\r\n", "\n");
    let (yaml, body) =
        extract_frontmatter(&content).ok_or_else(|| format!("{path}: no frontmatter"))?;
    let front: Front =
        serde_norway::from_str(yaml).map_err(|e| format!("{path}: frontmatter: {e}"))?;
    let completed = front
        .completed
        .filter(|c| !c.is_empty())
        .ok_or_else(|| format!("{path}: a done ticket has no `completed` date"))?;
    Ok(Entry {
        id: front.id,
        title: front.title,
        kind: front.kind,
        file: file.to_string(),
        completed,
        pr: None,
        breaking: breaking_lines(body)
            .into_iter()
            .map(|l| l.trim_start_matches("Breaking:").trim().to_string())
            .collect(),
        behaviour: behaviour_lines(body)
            .into_iter()
            .map(|l| l.trim_start_matches("Behaviour:").trim().to_string())
            .collect(),
        security: security_lines(body)
            .into_iter()
            .map(|l| l.trim_start_matches("Security:").trim().to_string())
            .collect(),
        migrations: migrations(&path, &content)?,
    })
}

/// One release of the changelog.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    /// A tag, `vX.Y.Z`.
    Tag(String),
    /// After the last tag.
    Unreleased,
    /// Before any tag: `YYYY-MM`.
    Month(String),
}

#[derive(Debug, Clone)]
struct Release {
    kind: Kind,
    /// The tag's date, or the newest date among a month's entries.
    date: Option<String>,
    tickets: Vec<Entry>,
    sonar: usize,
    bumps: usize,
    other: usize,
}

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

impl Release {
    fn new(kind: Kind, date: Option<String>) -> Self {
        Self {
            kind,
            date,
            tickets: Vec::new(),
            sonar: 0,
            bumps: 0,
            other: 0,
        }
    }

    /// The heading's name: `v0.1.0`, `Unreleased` or `2026-10`.
    fn name(&self) -> &str {
        match &self.kind {
            Kind::Tag(tag) => tag,
            Kind::Unreleased => "Unreleased",
            Kind::Month(month) => month,
        }
    }

    /// The post's title.
    fn title(&self) -> String {
        match &self.kind {
            Kind::Tag(tag) => format!("Shuyi Engine {tag}"),
            Kind::Unreleased => "Unreleased changes".to_string(),
            Kind::Month(month) => {
                let (year, number) = month.split_once('-').unwrap_or((month, "1"));
                let name = number
                    .parse::<usize>()
                    .ok()
                    .and_then(|n| MONTHS.get(n.wrapping_sub(1)))
                    .copied()
                    .unwrap_or(number);
                format!("Changes in {name} {year}")
            }
        }
    }

    /// The post's file name, or `None` for the one that isn't posted.
    fn slug(&self) -> Option<String> {
        match &self.kind {
            Kind::Tag(tag) => Some(format!("release-{}", tag.replace('.', "-"))),
            Kind::Unreleased => None,
            Kind::Month(month) => Some(format!("changes-{month}")),
        }
    }

    fn breaking_count(&self) -> usize {
        self.tickets.iter().map(|t| t.breaking.len()).sum()
    }

    fn security_count(&self) -> usize {
        self.tickets.iter().map(|t| t.security.len()).sum()
    }

    fn description(&self) -> String {
        let n = self.tickets.len();
        let mut text = format!("{n} ticket{} done", plural(n));
        let fixes = self.security_count();
        if fixes > 0 {
            let _ = write!(text, ", {fixes} security fix{}", plural_es(fixes));
        }
        let b = self.breaking_count();
        if b > 0 {
            let _ = write!(text, ", {b} breaking change{}", plural(b));
        }
        text.push('.');
        text
    }
}

fn plural_es(n: usize) -> &'static str {
    if n == 1 { "" } else { "es" }
}

fn plural(n: usize) -> &'static str {
    if n == 1 { "" } else { "s" }
}

struct Commit<'a> {
    date: &'a str,
    tag: Option<&'a str>,
    subject: &'a str,
}

/// `vX.Y.Z`, with numbers.
pub(crate) fn is_release_tag(tag: &str) -> bool {
    tag.strip_prefix('v').is_some_and(|v| {
        let parts: Vec<&str> = v.split('.').collect();
        parts.len() == 3
            && parts
                .iter()
                .all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
    })
}

fn parse_log(log: &str) -> Result<Vec<Commit<'_>>, String> {
    log.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            match (parts.next(), parts.next(), parts.next()) {
                (Some(date), Some(refs), Some(subject)) => Ok(Commit {
                    date,
                    tag: refs
                        .split(", ")
                        .filter_map(|r| r.strip_prefix("tag: "))
                        .find(|t| is_release_tag(t)),
                    subject,
                }),
                _ => Err(format!("git log: unexpected line `{line}`")),
            }
        })
        .collect()
}

/// The ticket id of a `[NNNN] …` subject.
pub(crate) fn subject_ticket(subject: &str) -> Option<&str> {
    let id = subject.strip_prefix('[')?.split_once(']')?.0;
    (id.len() == 4 && id.chars().all(|c| c.is_ascii_digit())).then_some(id)
}

/// The PR number of a squash or merge subject ending in `(#N)`.
pub(crate) fn subject_pr(subject: &str) -> Option<u64> {
    subject
        .trim_end()
        .strip_suffix(')')?
        .rsplit_once("(#")?
        .1
        .parse()
        .ok()
}

/// The release of a month, made if it isn't there yet.
fn month_release<'a>(releases: &'a mut Vec<Release>, date: &str) -> &'a mut Release {
    let month = date.get(..7).unwrap_or(date).to_string();
    let at = releases
        .iter()
        .position(|r| r.kind == Kind::Month(month.clone()))
        .unwrap_or_else(|| {
            releases.push(Release::new(Kind::Month(month), None));
            releases.len() - 1
        });
    &mut releases[at]
}

fn newer(date: &mut Option<String>, seen: &str) {
    if date.as_deref().is_none_or(|d| d < seen) {
        *date = Some(seen.to_string());
    }
}

/// Groups the done tickets and the history into releases, newest first.
///
/// A ticket is in the release of the commit titled `[NNNN] …`. One with no
/// such commit (it came with a game ticket's move, or the history is short)
/// is in the first release dated on or after its `completed` date.
fn build(tickets: &[(String, String)], log: &str) -> Result<Vec<Release>, Vec<String>> {
    let mut entries = Vec::new();
    let mut errors = Vec::new();
    for (file, content) in tickets {
        match read_entry(file, content) {
            Ok(entry) => entries.push(entry),
            Err(e) => errors.push(e),
        }
    }
    let commits = parse_log(log).map_err(|e| vec![e])?;
    if !errors.is_empty() {
        return Err(errors);
    }
    let mut by_id: HashMap<String, usize> = HashMap::new();
    for (at, entry) in entries.iter().enumerate() {
        by_id.entry(entry.id.clone()).or_insert(at);
    }

    let has_tags = commits.iter().any(|c| c.tag.is_some());
    let mut releases: Vec<Release> = Vec::new();
    let mut placed = vec![false; entries.len()];
    for commit in &commits {
        let release = if let Some(tag) = commit.tag {
            releases.push(Release::new(
                Kind::Tag(tag.to_string()),
                Some(commit.date.to_string()),
            ));
            releases.last_mut()
        } else if !has_tags {
            Some(month_release(&mut releases, commit.date))
        } else {
            if releases.is_empty() {
                releases.push(Release::new(Kind::Unreleased, None));
            }
            releases.last_mut()
        };
        let Some(release) = release else { continue };
        if !has_tags {
            newer(&mut release.date, commit.date);
        }
        let ticket = subject_ticket(commit.subject)
            .and_then(|id| by_id.get(id))
            .copied()
            .filter(|at| !placed[*at]);
        if let Some(at) = ticket {
            placed[at] = true;
            let mut entry = entries[at].clone();
            entry.pr = subject_pr(commit.subject);
            release.tickets.push(entry);
        } else if commit.subject.to_lowercase().contains("sonar") {
            release.sonar += 1;
        } else if commit.subject.starts_with("Bump ") {
            release.bumps += 1;
        } else {
            release.other += 1;
        }
    }

    for (at, entry) in entries.iter().enumerate().filter(|(at, _)| !placed[*at]) {
        let release = if has_tags {
            place_by_date(&mut releases, &entry.completed)
        } else {
            let release = month_release(&mut releases, &entry.completed);
            newer(&mut release.date, &entry.completed);
            release
        };
        release.tickets.push(entries[at].clone());
    }
    if !has_tags {
        releases.sort_by(|a, b| b.name().cmp(a.name()));
    }
    for release in &mut releases {
        release
            .tickets
            .sort_by(|a, b| (area(&a.id).0, &a.id).cmp(&(area(&b.id).0, &b.id)));
    }
    Ok(releases)
}

/// The oldest tag's release is the first one.
fn is_first(releases: &[Release], release: &Release) -> bool {
    releases
        .iter()
        .rev()
        .find(|r| matches!(r.kind, Kind::Tag(_)))
        .is_some_and(|first| first.kind == release.kind)
}

/// The months of the history up to the first tag, newest first, as [`build`]
/// grouped them before that tag: the site keeps their posts, so their
/// addresses don't go (ADR-0262). None when there is no tag, as `releases` are
/// the months then.
fn months_before_first_tag(
    releases: &[Release],
    tickets: &[(String, String)],
    log: &str,
) -> Result<Vec<Release>, Vec<String>> {
    let Some(first) = releases.iter().find(|r| is_first(releases, r)) else {
        return Ok(Vec::new());
    };
    let mut lines: Vec<&str> = log.lines().filter(|l| !l.trim().is_empty()).collect();
    let tagged = parse_log(log)
        .map_err(|e| vec![e])?
        .iter()
        .rposition(|c| c.tag.is_some());
    lines.drain(..tagged.unwrap_or(0));
    // The first release's tickets, and those done by its date that a commit of
    // these names: a later commit naming one puts it in a later release.
    let named: Vec<&str> = lines
        .iter()
        .filter_map(|line| subject_ticket(line.splitn(3, '\t').nth(2)?))
        .collect();
    let earlier = |t: &Entry| {
        named.contains(&t.id.as_str()) && first.date.as_ref().is_some_and(|d| t.completed <= *d)
    };
    let held: Vec<&str> = first
        .tickets
        .iter()
        .chain(
            releases
                .iter()
                .flat_map(|r| &r.tickets)
                .filter(|t| earlier(t)),
        )
        .map(|t| t.file.as_str())
        .collect();
    let tickets: Vec<(String, String)> = tickets
        .iter()
        .filter(|(file, _)| held.contains(&file.as_str()))
        .cloned()
        .collect();
    // Without their decorations, no commit of these has a tag.
    let untagged: Vec<String> = lines
        .iter()
        .map(|line| {
            let mut parts = line.splitn(3, '\t');
            let date = parts.next().unwrap_or_default();
            format!("{date}\t\t{}", parts.nth(1).unwrap_or_default())
        })
        .collect();
    build(&tickets, &untagged.join("\n"))
}

/// The oldest tag dated on or after `completed`, or Unreleased.
fn place_by_date<'a>(releases: &'a mut Vec<Release>, completed: &str) -> &'a mut Release {
    let tagged = releases
        .iter()
        .enumerate()
        .filter(|(_, r)| matches!(r.kind, Kind::Tag(_)))
        .filter(|(_, r)| r.date.as_deref().is_some_and(|d| d >= completed))
        .min_by(|a, b| a.1.date.cmp(&b.1.date))
        .map(|(at, _)| at);
    let at = tagged.unwrap_or_else(|| {
        releases
            .iter()
            .position(|r| r.kind == Kind::Unreleased)
            .unwrap_or_else(|| {
                releases.insert(0, Release::new(Kind::Unreleased, None));
                0
            })
    });
    &mut releases[at]
}

/// A ticket id's area: its block, as `tickets/README.md`'s *Numbering*.
fn area(id: &str) -> (u32, &'static str) {
    let block: u32 = id.get(..2).and_then(|b| b.parse().ok()).unwrap_or(0);
    let name = match block {
        11 => "Carved from the game",
        20 => "Repository and foundation",
        21 => "Core and simulation",
        22 => "Assets and formats",
        23 => "Frame, screens and skins",
        24 => "Input",
        25 => "Tools and AI support",
        26 => "Networking",
        27 => "Game styles and examples",
        28 => "Docs and community",
        29 => "Research",
        30 => "Export targets",
        31 => "3D and HD-2D",
        _ => "Other tickets",
    };
    (block, name)
}

// --- Rendering ---------------------------------------------------------

/// Escapes what Markdown or Zola would read as a link or HTML, outside code.
fn escape_md(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut code = false;
    for c in text.chars() {
        if c == '`' {
            code = !code;
        } else if !code && matches!(c, '<' | '[' | ']') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

fn ticket_url(entry: &Entry) -> String {
    format!("{REPO_URL}/blob/main/tickets/done/{}", entry.file)
}

/// One ticket's line: its title, linked to its file, and its PR.
fn ticket_line(entry: &Entry) -> String {
    let mut line = format!("[{}]({})", escape_md(&entry.title), ticket_url(entry));
    if let Some(pr) = entry.pr {
        let _ = write!(line, " ([#{pr}]({REPO_URL}/pull/{pr}))");
    }
    line
}

fn counts(release: &Release) -> Vec<String> {
    let mut lines = Vec::new();
    let mut count = |n: usize, one: &str, many: &str| {
        if n > 0 {
            lines.push(format!("{n} {}", if n == 1 { one } else { many }));
        }
    };
    count(release.sonar, "Sonar fix", "Sonar fixes");
    count(release.bumps, "dependency update", "dependency updates");
    count(release.other, "other pull request", "other pull requests");
    lines
}

fn heading(level: usize, text: &str) -> String {
    format!("{} {text}\n\n", "#".repeat(level))
}

/// The "Migration guide" section, if the release has a migration block.
fn migration_guide(release: &Release, level: usize) -> String {
    let blocks: Vec<(&Entry, &Migration)> = release
        .tickets
        .iter()
        .flat_map(|t| t.migrations.iter().map(move |m| (t, m)))
        .collect();
    if blocks.is_empty() {
        return String::new();
    }
    let mut out = heading(level, "Migration guide");
    for (entry, m) in blocks {
        out.push_str(&heading(level + 1, &escape_md(&m.what)));
        let _ = writeln!(
            out,
            "Since `{}`: `{}` → `{}` ([{}]({})).\n",
            m.since,
            m.old,
            m.new,
            escape_md(&entry.title),
            ticket_url(entry)
        );
        for (label, code) in [("Before:", &m.before), ("After:", &m.after)] {
            let _ = writeln!(out, "{label}\n\n```rust\n{}\n```\n", code.trim_end());
        }
    }
    out
}

/// A release's notes, as Markdown with its sections at `level`.
fn notes(release: &Release, style: Format, level: usize) -> String {
    let mut out = String::new();
    match style {
        Format::Markdown => markdown_notes(release, level, &mut out),
        Format::KeepAChangelog => keep_a_changelog_notes(release, level, &mut out),
    }
    out
}

/// One section of lines read from the tickets' notes (`Security:`,
/// `Breaking:`, `Behaviour:`), each with its ticket; none if no line.
fn lines_section(
    release: &Release,
    level: usize,
    name: &str,
    lines: impl Fn(&Entry) -> &[String],
    out: &mut String,
) {
    if release.tickets.iter().all(|t| lines(t).is_empty()) {
        return;
    }
    out.push_str(&heading(level, name));
    for t in &release.tickets {
        for line in lines(t) {
            let _ = writeln!(out, "- {} ({})", escape_md(line), ticket_line(t));
        }
    }
    out.push('\n');
}

fn markdown_notes(release: &Release, level: usize, out: &mut String) {
    lines_section(release, level, "Security", |t| &t.security, out);
    lines_section(release, level, "Breaking changes", |t| &t.breaking, out);
    lines_section(release, level, "Behaviour changes", |t| &t.behaviour, out);
    out.push_str(&migration_guide(release, level));
    let mut current = None;
    for t in &release.tickets {
        let (block, name) = area(&t.id);
        if current != Some(block) {
            if current.is_some() {
                out.push('\n');
            }
            out.push_str(&heading(level, name));
            current = Some(block);
        }
        let _ = writeln!(out, "- {}", ticket_line(t));
    }
    if current.is_some() {
        out.push('\n');
    }
    let others = counts(release);
    if !others.is_empty() {
        out.push_str(&heading(level, "Other changes"));
        for line in others {
            let _ = writeln!(out, "- {line}");
        }
        out.push('\n');
    }
}

fn keep_a_changelog_notes(release: &Release, level: usize, out: &mut String) {
    let mut added = Vec::new();
    let mut fixed = Vec::new();
    let mut changed = Vec::new();
    let security: Vec<String> = release
        .tickets
        .iter()
        .flat_map(|t| {
            t.security
                .iter()
                .map(move |s| format!("{} ({})", escape_md(s), ticket_line(t)))
        })
        .collect();
    for t in &release.tickets {
        for b in &t.breaking {
            changed.push(format!(
                "**Breaking:** {} ({})",
                escape_md(b),
                ticket_line(t)
            ));
        }
    }
    for t in &release.tickets {
        for b in &t.behaviour {
            changed.push(format!(
                "**Behaviour:** {} ({})",
                escape_md(b),
                ticket_line(t)
            ));
        }
    }
    for t in &release.tickets {
        match t.kind.as_str() {
            "feature" => added.push(ticket_line(t)),
            "bug" => fixed.push(ticket_line(t)),
            _ => changed.push(ticket_line(t)),
        }
    }
    changed.extend(counts(release));
    for (name, lines) in [
        ("Security", security),
        ("Added", added),
        ("Changed", changed),
        ("Fixed", fixed),
    ] {
        if lines.is_empty() {
            continue;
        }
        out.push_str(&heading(level, name));
        for line in lines {
            let _ = writeln!(out, "- {line}");
        }
        out.push('\n');
    }
    out.push_str(&migration_guide(release, level));
}

fn dated(release: &Release) -> String {
    match &release.date {
        Some(date) => format!("{} — {date}", release.name()),
        None => release.name().to_string(),
    }
}

/// The whole changelog as Markdown, with its title when `title` is set.
fn markdown(releases: &[Release], title: bool) -> String {
    let mut out = String::new();
    if title {
        out.push_str(&heading(1, "Changelog"));
    }
    out.push_str(
        "Every ticket done, by release and then by area, with the security fixes, the \
         engine's breaking changes and the behaviour a game sees change first. Written from `tickets/done/` and the merges by `cargo xtask \
         changelog`.\n\n",
    );
    for release in releases {
        out.push_str(&heading(2, &dated(release)));
        out.push_str(&notes(release, Format::Markdown, 3));
    }
    out
}

/// `CHANGELOG.md`, in the Keep a Changelog 1.1.0 shape.
fn keep_a_changelog(releases: &[Release]) -> String {
    let mut out = String::from(
        "# Changelog\n\nAll notable changes to Shuyi Engine are in this file, written from \
         `tickets/done/` and the merges by `cargo xtask changelog`. The format is based on \
         [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).\n\n",
    );
    for release in releases {
        let name = match &release.kind {
            Kind::Tag(tag) => tag.trim_start_matches('v').to_string(),
            _ => release.name().to_string(),
        };
        match &release.date {
            Some(date) if matches!(release.kind, Kind::Tag(_)) => {
                out.push_str(&heading(2, &format!("[{name}] - {date}")));
            }
            _ => out.push_str(&heading(2, &format!("[{name}]"))),
        }
        out.push_str(&notes(release, Format::KeepAChangelog, 3));
    }
    let tags: Vec<&str> = releases
        .iter()
        .filter_map(|r| match &r.kind {
            Kind::Tag(t) => Some(t.as_str()),
            _ => None,
        })
        .collect();
    for release in releases {
        let name = release.name().trim_start_matches('v');
        let link = match (
            &release.kind,
            tags.iter().position(|t| *t == release.name()),
        ) {
            (Kind::Unreleased, _) => tags
                .first()
                .map(|t| format!("{REPO_URL}/compare/{t}...HEAD")),
            (Kind::Tag(tag), Some(i)) => Some(match tags.get(i + 1) {
                Some(previous) => format!("{REPO_URL}/compare/{previous}...{tag}"),
                None => format!("{REPO_URL}/releases/tag/{tag}"),
            }),
            _ => None,
        };
        if let Some(link) = link {
            let _ = writeln!(out, "[{name}]: {link}");
        }
    }
    out
}

/// What stands for a cut text's end.
const CUT: &str = "\nThe rest is in `CHANGELOG.md`, attached to this release.\n";

/// The archives of the prebuilt `shuyi` (`binaries.yml`): the system, then
/// the end of the file's name.
const ARCHIVES: [(&str, &str); 4] = [
    ("Linux, x86-64", "x86_64-unknown-linux-gnu.tar.gz"),
    ("Linux, ARM64", "aarch64-unknown-linux-gnu.tar.gz"),
    ("Windows, x86-64", "x86_64-pc-windows-msvc.zip"),
    ("macOS, Apple silicon", "aarch64-apple-darwin.tar.gz"),
];

/// What every Release's text says after its introduction: how to install the
/// engine's tool, which archive is for which system, and the News post.
fn install_block(version: &str, post: &str) -> String {
    let [sh, ps, next] = LINES;
    let mut out = format!(
        "### Install\n\nOn Linux and macOS:\n\n```sh\n{sh}\n```\n\nOn Windows, in \
         PowerShell:\n\n```powershell\n{ps}\n```\n\nThen:\n\n```sh\n{next}\n```\n\nWith Rust \
         installed, `cargo install --locked shuyi-cli` builds `shuyi` instead.\n\n\
         ### Which archive\n\n"
    );
    for (system, end) in ARCHIVES {
        let _ = writeln!(out, "- {system}: `shuyi-{version}-{end}`");
    }
    let _ = write!(
        out,
        "\nThe other archives are Hello, Grid, an example game.\n\nThe News post of this release: <{SITE}{POSTS_DIR}/{post}/>\n\n"
    );
    out
}

/// The introduction of `tag`'s release, ready to write, if there is one.
fn introduction(intro: &dyn Fn(&str) -> Option<String>, tag: &str) -> Option<String> {
    // A checkout on Windows may have CRLF endings.
    let text = intro(tag)?.replace("\r\n", "\n");
    let text = strip_front_matter(&text).trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// The address on the site of the page a Zola `@/` link names, without the
/// `@/`: `learn/_index.md#start` is `learn/#start`.
fn page_address(path: &str) -> String {
    let (file, anchor) = path.split_at(path.find('#').unwrap_or(path.len()));
    let page = file.strip_suffix(".md").unwrap_or(file);
    let (folder, mut name) = page.rsplit_once('/').unwrap_or(("", page));
    let mut folder = folder.to_string();
    if name == "_index" || name == "index" {
        name = "";
    }
    // A post's date is no part of its address: `news/2026-11-27-slug.md`, or
    // the folder of that name with `index.md`.
    if name.is_empty() {
        folder = folder.split('/').map(undated).collect::<Vec<_>>().join("/");
    } else {
        name = undated(name);
    }
    let mut address = String::from(SITE);
    for part in [folder.as_str(), name] {
        if !part.is_empty() {
            let _ = write!(address, "{part}/");
        }
    }
    address + anchor
}

/// `name` without a leading `YYYY-MM-DD-`.
fn undated(name: &str) -> &str {
    let dated = name.len() > 11
        && name.bytes().take(11).enumerate().all(|(at, b)| match at {
            4 | 7 | 10 => b == b'-',
            _ => b.is_ascii_digit(),
        });
    if dated { &name[11..] } else { name }
}

/// `text` with each Zola link, `](@/…)`, written as a whole address: GitHub
/// reads no `@/`.
fn whole_addresses(text: &str) -> String {
    let mut parts = text.split("](@/");
    let mut out = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let end = part
            .find(|c: char| c == ')' || c.is_whitespace())
            .unwrap_or(part.len());
        let (path, rest) = part.split_at(end);
        let _ = write!(out, "]({}{rest}", page_address(path));
    }
    out
}

/// The warning for a tag with no introduction. It stops no release: a patch
/// or a security release doesn't wait for words.
fn intro_warning(tag: &str, intro: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    introduction(intro, tag).is_none().then(|| {
        format!(
            "::warning::no introduction in {INTRO_DIR}/{tag}.md: the Release's text opens with \
             the install lines"
        )
    })
}

/// The text of `version`'s GitHub Release (ADR-0262): the introduction, if
/// there is one, the install block, then the version's section of
/// `CHANGELOG.md` without the heading; the first release has a count of its
/// tickets for its section. Past `limit` bytes the whole is cut after a whole
/// line, and says that the file, attached to the Release, holds the rest.
fn release_text(
    releases: &[Release],
    version: &str,
    archives: &str,
    limit: usize,
    intro: &dyn Fn(&str) -> Option<String>,
) -> Result<String, String> {
    let release = releases
        .iter()
        .find(|r| matches!(&r.kind, Kind::Tag(tag) if tag.strip_prefix('v') == Some(version)))
        .ok_or_else(|| {
            format!("no tag v{version} in the history: fetch the tags, and check the version")
        })?;
    let mut text = String::new();
    if let Some(intro) = introduction(intro, release.name()) {
        let _ = write!(text, "{}\n\n", whole_addresses(&intro));
    }
    text.push_str(&install_block(
        archives,
        &release.slug().unwrap_or_default(),
    ));
    if is_first(releases, release) {
        let n = release.tickets.len();
        let _ = writeln!(
            text,
            "This first release holds {n} ticket{}, all the work since the start. They are \
             listed in `CHANGELOG.md`, attached to this release, and in the \
             [changelog]({SITE}changelog/).",
            plural(n)
        );
    } else {
        text.push_str(&notes(release, Format::KeepAChangelog, 3));
    }
    if text.len() <= limit {
        return Ok(text);
    }
    let room = limit.saturating_sub(CUT.len());
    let mut cut = String::new();
    for line in text.split_inclusive('\n') {
        if cut.len() + line.len() > room {
            break;
        }
        cut.push_str(line);
    }
    cut.push_str(CUT);
    Ok(cut)
}

/// A TOML basic string.
fn toml_string(text: &str) -> String {
    format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The introduction Nick or Claude wrote for a release, without its Zola
/// front matter (`draft = true` keeps the file out of the site).
fn strip_front_matter(text: &str) -> &str {
    let text = text.trim_start_matches('\u{feff}');
    match text
        .strip_prefix("+++\n")
        .and_then(|rest| rest.split_once("\n+++"))
    {
        Some((_, rest)) => rest.trim_start_matches(['\r', '\n']),
        None => text,
    }
}

/// The pages `--site` writes, as `(path under the content folder, text)`:
/// `changelog.md`, the posts' `_index.md`, a post for each tag, and a post for
/// each month of `months`, those before the first tag (`releases` are the months before any tag). The
/// first tag's post has a count of its tickets for its section (ADR-0262).
fn site_pages(
    releases: &[Release],
    months: &[Release],
    intro: &dyn Fn(&str) -> Option<String>,
) -> Vec<(String, String)> {
    let mut pages = Vec::new();
    let page = format!(
        "+++\ntitle = \"Changelog\"\ndescription = \"Every ticket done in Shuyi Engine, by release \
         and by area, with the breaking changes and how to move a game over them.\"\n+++\n\n{}",
        markdown(releases, false)
    );
    pages.push(("changelog.md".to_string(), page));
    pages.push((format!("{POSTS_DIR}/_index.md"), POSTS_INDEX.to_string()));
    for release in releases.iter().chain(months) {
        let (Some(slug), Some(date)) = (release.slug(), &release.date) else {
            continue;
        };
        let first = is_first(releases, release);
        let n = release.tickets.len();
        let description = if first {
            format!("{n} ticket{} done.", plural(n))
        } else {
            release.description()
        };
        let mut text = format!(
            "+++\ntitle = {}\ndate = {date}\ndescription = {}\n\n[taxonomies]\ntags = [\"release\"]\n+++\n\n",
            toml_string(&release.title()),
            toml_string(&description),
        );
        if let Kind::Tag(tag) = &release.kind
            && let Some(intro) = introduction(intro, tag)
        {
            let _ = write!(text, "{intro}\n\n");
        }
        if first {
            let _ = writeln!(
                text,
                "This first release holds {n} ticket{}, all the work since the start, each \
                 listed in the [changelog](@/changelog.md).",
                plural(n)
            );
        } else {
            text.push_str(&notes(release, Format::Markdown, 2));
            text.push_str("The whole history is in the [changelog](@/changelog.md).\n");
        }
        pages.push((format!("{POSTS_DIR}/{slug}.md"), text));
    }
    pages
}

// --- The command -------------------------------------------------------

/// Runs `git` in the repository, for the history.
pub(crate) fn system_git(root: &Path) -> impl Fn(&[&str]) -> Result<String, String> + '_ {
    move |args| {
        let output = Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|e| format!("git {}: {e}", args.join(" ")))?;
        if !output.status.success() {
            return Err(format!(
                "git {}: {}",
                args.join(" "),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    }
}

/// The files the PR adds to `tickets/done/` (a ticket moved there is one),
/// read against `base`, else where the working tree left `origin/main`,
/// else `main`, past a pending merge (ticket 3940). With none of them (a
/// shallow clone), no ticket is new. A `MERGE_HEAD` that can't be read is
/// an error, not a clone with no base.
fn added_tickets(
    root: &Path,
    base: Option<&str>,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Vec<String>, String> {
    let base = match base {
        Some(base) => base.to_string(),
        None if let Some(e) = crate::pr_base::unreadable_merge_head(root, git) => return Err(e),
        None => match crate::pr_base::pr_base_via(root, "origin/main", git)
            .or_else(|_| crate::pr_base::pr_base_via(root, "main", git))
        {
            Ok(base) => base,
            Err(_) => return Ok(Vec::new()),
        },
    };
    let diff = git(&[
        "diff",
        "--name-only",
        "--no-renames",
        "--diff-filter=A",
        &base,
        "--",
        "tickets/done",
    ])?;
    Ok(diff
        .lines()
        .filter_map(|line| line.trim().strip_prefix("tickets/done/"))
        .map(str::to_string)
        .collect())
}

/// `[workspace.package] version` of the root `Cargo.toml`'s text.
pub(crate) fn workspace_version(manifest: &str) -> Result<String, String> {
    let table: toml::Table = toml::from_str(manifest).map_err(|e| format!("Cargo.toml: {e}"))?;
    table
        .get("workspace")
        .and_then(|w| w.get("package"))
        .and_then(|p| p.get("version"))
        .and_then(toml::Value::as_str)
        .map(str::to_string)
        .ok_or_else(|| "Cargo.toml: no `version` in `[workspace.package]`".to_string())
}

/// A `migration` block of a ticket the PR moves to `done/` whose `since` is
/// not `version`, the workspace's on the branch (ticket 2058): the migration
/// would go under a release that doesn't have it. Blocks already on `main`
/// are not checked.
fn since_errors(tickets: &[(String, String)], added: &[String], version: &str) -> Vec<String> {
    let mut errors = Vec::new();
    for (file, content) in tickets.iter().filter(|(file, _)| added.contains(file)) {
        let path = format!("tickets/done/{file}");
        // A block that doesn't parse was already reported by `build`.
        for m in migrations(&path, content).unwrap_or_default() {
            if m.since != version {
                errors.push(format!(
                    "{path}:{}: migration block: `since` is `{}`, but the workspace `version` \
                     is `{version}`; a change ships in the version the workspace has",
                    m.line, m.since
                ));
            }
        }
    }
    errors
}

/// An error for each done ticket whose part of the changelog names a game
/// that isn't out yet (ticket 4725). The ticket's other text isn't read.
fn named_tickets(releases: &[Release]) -> Vec<String> {
    releases
        .iter()
        .flat_map(|release| &release.tickets)
        .filter(|entry| {
            let lines = [&entry.security, &entry.breaking, &entry.behaviour];
            let blocks = entry
                .migrations
                .iter()
                .flat_map(|m| [&m.what, &m.old, &m.new, &m.before, &m.after]);
            [&entry.title, &entry.file]
                .into_iter()
                .chain(lines.into_iter().flatten())
                .chain(blocks)
                .any(|text| unnamed::names(text))
        })
        .map(|entry| {
            format!(
                "tickets/done/{}: its title, its name, a `Security:`, `Breaking:` or `Behaviour:` \
                 line or a migration block {}: say \"the game\"",
                unnamed::scrub(entry.file.clone()),
                unnamed::WHY
            )
        })
        .collect()
}

/// What the command writes: Markdown for stdout, or the site's pages.
pub enum Output {
    Stdout(String),
    Pages(Vec<(String, String)>),
}

/// Reads the done tickets under `root` and the history through `git`, and
/// writes `options`' output. The site's pages are written by the caller
/// with [`write_pages`].
pub fn run(
    root: &Path,
    options: &Options,
    git: &dyn Fn(&[&str]) -> Result<String, String>,
) -> Result<Output, Vec<String>> {
    let tickets = read_ticket_files(&root.join("tickets").join("done"))
        .map_err(|e| vec![format!("tickets/done: {e}")])?;
    let log = git(LOG_ARGS).map_err(|e| vec![e])?;
    let releases = build(&tickets, &log)?;
    let named = named_tickets(&releases);
    if !named.is_empty() {
        return Err(named);
    }
    let added = added_tickets(root, options.base.as_deref(), git).map_err(|e| vec![e])?;
    if tickets.iter().any(|(file, _)| added.contains(file)) {
        let manifest = fs::read_to_string(root.join("Cargo.toml"))
            .map_err(|e| vec![format!("Cargo.toml: {e}")])?;
        let version = workspace_version(&manifest).map_err(|e| vec![e])?;
        let errors = since_errors(&tickets, &added, &version);
        if !errors.is_empty() {
            return Err(errors);
        }
    }
    let intro = |tag: &str| fs::read_to_string(root.join(INTRO_DIR).join(format!("{tag}.md"))).ok();
    Ok(match (&options.site, options.format) {
        (Some(_), _) => {
            let months = months_before_first_tag(&releases, &tickets, &log)?;
            Output::Pages(site_pages(&releases, &months, &intro))
        }
        (None, Format::Markdown) => Output::Stdout(markdown(&releases, true)),
        (None, Format::KeepAChangelog) => Output::Stdout(match &options.release {
            Some(version) => {
                let archives = options.archives.as_deref().unwrap_or(version);
                let text = release_text(&releases, version, archives, RELEASE_TEXT, &intro)
                    .map_err(|e| vec![e])?;
                if let Some(warning) = intro_warning(&format!("v{version}"), &intro) {
                    // Stdout is the text: GitHub reads a warning from stderr too.
                    eprintln!("{warning}");
                }
                text
            }
            None => keep_a_changelog(&releases),
        }),
    })
}

/// Writes the site's pages below `content`, after clearing the posts' folder
/// of an earlier run.
pub fn write_pages(content: &Path, pages: &[(String, String)]) -> Result<(), String> {
    let posts = content.join(POSTS_DIR);
    if posts.exists() {
        fs::remove_dir_all(&posts).map_err(|e| format!("{}: {e}", posts.display()))?;
    }
    for (path, text) in pages {
        let file = content.join(path);
        if let Some(dir) = file.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        fs::write(&file, text).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticket(id: &str, title: &str, kind: &str, completed: &str, notes: &str) -> (String, String) {
        let slug: String = title
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect();
        (
            format!("{id}-{slug}.md"),
            format!(
                "---\nid: \"{id}\"\ntitle: \"{title}\"\ntype: {kind}\nstatus: done\n\
                 completed: {completed}\n---\n\n# {id} — {title}\n\n## Scope\n\nWork.\n\n\
                 ## Completion notes\n\n{notes}\n"
            ),
        )
    }

    const BREAKING: &str = "- Breaking: shuyi-core: `Timer::new`: pass the step as a `Step`\n\n\
        ```migration\n\
        since: 0.2.0\n\
        what: A timer takes its step as a Step, not a number.\n\
        old: Timer::new(u32)\n\
        new: Timer::new(Step)\n\
        before: |\n  let t = Timer::new(60);\n\
        after: |\n  let t = Timer::new(Step::from_ticks(60));\n\
        find: [\"Timer::new(60)\"]\n\
        ```\n";

    /// Two tags, tickets in six blocks (one with a break and a migration
    /// block, one with no PR), and three Sonar PRs.
    fn fake() -> (Vec<(String, String)>, String) {
        let tickets = vec![
            ticket("2001", "The workspace", "infra", "2026-11-01", "Done."),
            ticket("2801", "The website", "feature", "2026-10-20", "Done."),
            ticket("2301", "Draw the scene", "feature", "2026-11-10", "Done."),
            ticket(
                "2402",
                "Rebind keys at run time",
                "bug",
                "2026-11-20",
                "- Behaviour: shuyi-input: a key held at rebinding no longer fires.\n\
                 - Security: shuyi-assets: a pack index no longer reads past its end \
                 (GHSA-aaaa-bbbb-cccc)",
            ),
            ticket(
                "2101",
                "Fixed-step timers",
                "feature",
                "2026-12-01",
                BREAKING,
            ),
            ticket(
                "2501",
                "A <tool> for [agents]",
                "feature",
                "2026-11-15",
                "Done.",
            ),
            ticket(
                "2203",
                "Hot reload for baked assets",
                "feature",
                "2026-12-05",
                "Done.",
            ),
        ];
        let log = "\
2026-12-05\tHEAD -> main, origin/main\t[2203] Hot reload for baked assets (#41)
2026-12-04\t\tFix SonarCloud code smells, batch 7 (#40)
2026-12-02\t\tBump serde from 1.0.1 to 1.0.2 (#39)
2026-12-01\ttag: v0.2.0\t[2101] Fixed-step timers (#38)
2026-11-20\t\t[2402] Rebind keys at run time (#37)
2026-11-18\t\tsonar(rust): 12 findings (#36)
2026-11-17\t\tsonar(rust): 7 findings (#35)
2026-11-10\t\t[2301] Draw the scene (#34)
2026-11-02\t\tGame 1200: a small game PR (#33)
2026-11-01\ttag: v0.1.0, origin/v0.1.0\t[2001] The workspace (#30)
2026-10-25\t\tsonar(rust): 3 findings (#28)
2026-10-20\t\t[2801] The website (#25)
";
        (tickets, log.to_string())
    }

    fn snapshot(name: &str, actual: &str) {
        let file = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/snapshots")
            .join(name);
        if std::env::var_os("UPDATE_SNAPSHOTS").is_some() {
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(&file, actual).unwrap();
        }
        let expected = fs::read_to_string(&file)
            .unwrap_or_else(|e| panic!("{}: {e} (UPDATE_SNAPSHOTS=1 writes it)", file.display()))
            .replace("\r\n", "\n");
        assert_eq!(
            expected, actual,
            "{name} differs (UPDATE_SNAPSHOTS=1 rewrites it)"
        );
    }

    fn built() -> Vec<Release> {
        let (tickets, log) = fake();
        build(&tickets, &log).unwrap()
    }

    #[test]
    fn groups_by_tag_newest_first_then_by_area() {
        let releases = built();
        let names: Vec<&str> = releases.iter().map(Release::name).collect();
        assert_eq!(names, ["Unreleased", "v0.2.0", "v0.1.0"]);
        let ids = |r: &Release| r.tickets.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&releases[0]), ["2203"]);
        // 2501 has no merge: the first tag dated on or after 2026-11-15.
        assert_eq!(ids(&releases[1]), ["2101", "2301", "2402", "2501"]);
        assert_eq!(ids(&releases[2]), ["2001", "2801"]);
        assert_eq!(releases[1].date.as_deref(), Some("2026-12-01"));
    }

    #[test]
    fn counts_the_prs_with_no_ticket() {
        let releases = built();
        assert_eq!((releases[0].sonar, releases[0].bumps), (1, 1));
        assert_eq!((releases[1].sonar, releases[1].other), (2, 1));
        assert_eq!((releases[2].sonar, releases[2].other), (1, 0));
        assert_eq!(
            counts(&releases[1]),
            ["2 Sonar fixes", "1 other pull request"]
        );
    }

    #[test]
    fn a_ticket_with_no_pr_is_listed_without_a_link() {
        let releases = built();
        let entry = releases[1].tickets.iter().find(|t| t.id == "2501").unwrap();
        assert_eq!(entry.pr, None);
        assert!(!ticket_line(entry).contains("/pull/"));
        let other = releases[1].tickets.iter().find(|t| t.id == "2301").unwrap();
        assert_eq!(other.pr, Some(34));
        assert!(ticket_line(other).contains("/pull/34"));
    }

    #[test]
    fn reads_breaking_lines_and_the_migration_block() {
        let releases = built();
        let entry = &releases[1].tickets[0];
        assert_eq!(
            entry.breaking,
            ["shuyi-core: `Timer::new`: pass the step as a `Step`"]
        );
        assert_eq!(entry.migrations.len(), 1);
        assert_eq!(entry.migrations[0].since, "0.2.0");
        assert_eq!(entry.migrations[0].find, ["Timer::new(60)"]);
    }

    #[test]
    fn a_line_that_says_none_is_in_neither_format() {
        let (name, content) = ticket(
            "2001",
            "The workspace",
            "bug",
            "2026-11-01",
            "Breaking: none.\n- Behaviour: none; why\nSecurity: none",
        );
        let releases = build(
            &[(name, content)],
            "2026-11-01\ttag: v0.1.0\t[2001] The workspace (#30)\n",
        )
        .unwrap();
        for format in [Format::Markdown, Format::KeepAChangelog] {
            let text = notes(&releases[0], format, 3);
            assert!(text.contains("The workspace"), "{text}");
            for word in ["Breaking", "Behaviour", "Security", "none"] {
                assert!(!text.contains(word), "{word}: {text}");
            }
        }
    }

    #[test]
    fn behaviour_lines_get_their_own_section() {
        let releases = built();
        let entry = releases[1].tickets.iter().find(|t| t.id == "2402").unwrap();
        assert_eq!(
            entry.behaviour,
            ["shuyi-input: a key held at rebinding no longer fires."]
        );
        assert_eq!(entry.breaking, Vec::<String>::new());
        let text = notes(&releases[1], Format::Markdown, 3);
        let section = text
            .split("### Behaviour changes\n\n")
            .nth(1)
            .expect("a Behaviour changes section");
        assert!(section.starts_with("- shuyi-input: a key held at rebinding no longer fires. ("));
        assert!(text.find("### Breaking changes") < text.find("### Behaviour changes"));
        // A release with no `Behaviour:` line has no such section.
        assert!(!notes(&releases[0], Format::Markdown, 3).contains("Behaviour changes"));
        let kac = notes(&releases[1], Format::KeepAChangelog, 3);
        assert!(
            kac.contains("- **Behaviour:** shuyi-input: a key held at rebinding no longer fires.")
        );
    }

    #[test]
    fn security_lines_come_first_in_their_own_section() {
        let releases = built();
        let entry = releases[1].tickets.iter().find(|t| t.id == "2402").unwrap();
        let line = "shuyi-assets: a pack index no longer reads past its end (GHSA-aaaa-bbbb-cccc)";
        assert_eq!(entry.security, [line]);
        assert_eq!(entry.behaviour.len(), 1);
        let text = notes(&releases[1], Format::Markdown, 3);
        assert!(text.starts_with("### Security\n\n- shuyi-assets: a pack index"));
        assert!(text.find("### Security") < text.find("### Breaking changes"));
        assert!(releases[1].description().contains("1 security fix"));
        // A release with no `Security:` line has no such section.
        for release in [&releases[0], &releases[2]] {
            assert!(!notes(release, Format::Markdown, 3).contains("Security"));
            assert!(!notes(release, Format::KeepAChangelog, 3).contains("Security"));
            assert!(!release.description().contains("security"));
        }
        let kac = notes(&releases[1], Format::KeepAChangelog, 3);
        assert!(kac.starts_with("### Security\n\n- shuyi-assets: a pack index"));
        assert!(kac.find("### Security") < kac.find("**Breaking:**"));
    }

    #[test]
    fn before_any_tag_the_entries_group_by_month() {
        let (tickets, _) = fake();
        let log =
            "2026-11-10\t\t[2301] Draw the scene (#34)\n2026-10-20\t\t[2801] The website (#25)\n";
        let releases = build(&tickets, log).unwrap();
        let names: Vec<&str> = releases.iter().map(Release::name).collect();
        // The tickets with no merge sort into their `completed` months.
        assert_eq!(names, ["2026-12", "2026-11", "2026-10"]);
        assert_eq!(releases[1].title(), "Changes in November 2026");
        assert_eq!(releases[1].slug().as_deref(), Some("changes-2026-11"));
        assert_eq!(releases[0].tickets.len(), 2);
    }

    #[test]
    fn a_bad_migration_block_names_the_file_and_line() {
        let bad = "- Breaking: shuyi-core: x: y\n\n```migration\nsince: soon\nwhat: w\nold: a\nnew: b\n\
                   before: c\nafter: d\n```\n";
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", bad);
        let err = migrations(&format!("tickets/done/{file}"), &content).unwrap_err();
        assert!(err.starts_with("tickets/done/2101-timers.md:19: "), "{err}");
        assert!(err.contains("`since` is `soon`"), "{err}");

        let unknown = "```migration\nsince: 1.0.0\nwhat: w\nold: a\nnew: b\nbefore: c\nafter: d\nbogus: 1\n```\n";
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", unknown);
        let err = migrations(&file, &content).unwrap_err();
        assert!(err.contains("bogus"), "{err}");

        let open = "```migration\nsince: 1.0.0\n";
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", open);
        assert!(
            migrations(&file, &content)
                .unwrap_err()
                .contains("never closed")
        );
    }

    #[test]
    fn find_strings_must_mark_the_old_code() {
        let wrong = "```migration\nsince: 1.0.0\nwhat: w\nold: a\nnew: b\nbefore: c\nafter: c\nfind: [c]\n```\n";
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", wrong);
        assert!(
            migrations(&file, &content)
                .unwrap_err()
                .contains("is in `after`")
        );
        let missing = wrong.replace("find: [c]", "find: [z]");
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", &missing);
        assert!(
            migrations(&file, &content)
                .unwrap_err()
                .contains("not in `before`")
        );
    }

    #[test]
    fn migration_blocks_outside_the_completion_notes_are_not_read() {
        let content = "---\nid: \"1\"\n---\n\n## Scope\n\n```migration\nnot: yaml: [\n```\n";
        assert_eq!(migrations("x.md", content), Ok(Vec::new()));
    }

    #[test]
    fn an_indented_block_under_a_list_item_is_read() {
        let notes = "- Breaking: a: b: c\n\n  ```migration\n  since: 1.2.3\n  what: w\n  old: a\n  new: b\n  \
                     before: |\n    x\n  after: |\n    y\n  ```\n";
        let (file, content) = ticket("2101", "Timers", "feature", "2026-12-01", notes);
        let found = migrations(&file, &content).unwrap();
        assert_eq!(found[0].before, "x\n");
    }

    #[test]
    fn a_done_ticket_with_no_completed_date_is_an_error() {
        let content = "---\nid: \"2101\"\ntitle: T\ntype: infra\ncompleted:\n---\n\nBody\n";
        let err = build(&[("2101-t.md".to_string(), content.to_string())], "").unwrap_err();
        assert!(err[0].contains("no `completed` date"), "{err:?}");
    }

    #[test]
    fn parses_the_pr_number_and_the_ticket() {
        assert_eq!(subject_pr("[2804] x (#158)"), Some(158));
        assert_eq!(subject_pr("Game 1: x"), None);
        assert_eq!(subject_ticket("[2804] x"), Some("2804"));
        assert_eq!(subject_ticket("Ticket 2804: x"), None);
        assert!(is_release_tag("v1.22.3") && !is_release_tag("v1.2") && !is_release_tag("nightly"));
    }

    #[test]
    fn options_parse() {
        let args = |a: &[&str]| a.iter().map(|s| (*s).to_string()).collect::<Vec<_>>();
        assert!(Options::parse(&args(&[])).is_some());
        let md = Options::parse(&args(&["--format", "markdown"])).unwrap();
        assert_eq!(md.format, Format::Markdown);
        let kac = Options::parse(&args(&["--format", "keep-a-changelog"])).unwrap();
        assert_eq!(kac.format, Format::KeepAChangelog);
        assert!(
            Options::parse(&args(&["--site", "c"]))
                .unwrap()
                .site
                .is_some()
        );
        assert!(Options::parse(&args(&["--site", "c", "--format", "keep-a-changelog"])).is_none());
        assert!(Options::parse(&args(&["--format", "html"])).is_none());
        assert!(Options::parse(&args(&["--site"])).is_none());
        let based = Options::parse(&args(&["--base", "HEAD^1"])).unwrap();
        assert_eq!(based.base.as_deref(), Some("HEAD^1"));
        assert!(Options::parse(&args(&["--base"])).is_none());
        let one = Options::parse(&args(&[
            "--format",
            "keep-a-changelog",
            "--release",
            "0.2.0",
        ]))
        .unwrap();
        assert_eq!(one.release.as_deref(), Some("0.2.0"));
        assert!(Options::parse(&args(&["--release", "0.2.0"])).is_none());
        let rehearsed = Options::parse(&args(&[
            "--format",
            "keep-a-changelog",
            "--release",
            "0.2.0",
            "--archives",
            "0.2.0-pre.abcd1234",
        ]))
        .unwrap();
        assert_eq!(rehearsed.archives.as_deref(), Some("0.2.0-pre.abcd1234"));
        let alone = ["--format", "keep-a-changelog", "--archives", "0.2.0"];
        assert!(Options::parse(&args(&alone)).is_none());
    }

    fn no_intro(_: &str) -> Option<String> {
        None
    }

    /// An introduction for any tag.
    fn intro(tag: &str) -> Option<String> {
        (!tag.is_empty()).then(|| "+++\ndraft = true\n+++\n\nWhat the engine is.\n".to_string())
    }

    #[test]
    fn a_releases_text_ends_with_its_section() {
        let releases = built();
        let whole = keep_a_changelog(&releases);
        let text = release_text(&releases, "0.2.0", "0.2.0", RELEASE_TEXT, &no_intro).unwrap();
        let section = whole.split("\n## [").find(|s| s.starts_with("0.2.0]"));
        let section = section.unwrap().split_once('\n').unwrap().1;
        assert!(text.trim().ends_with(section.trim()), "{text}");
        assert!(!text.contains("## [0."), "{text}");
        let missing =
            release_text(&releases, "9.9.9", "9.9.9", RELEASE_TEXT, &no_intro).unwrap_err();
        assert!(missing.contains("no tag v9.9.9"), "{missing}");
        // `v` belongs to the tag, never to the version.
        assert!(release_text(&releases, "v0.2.0", "v0.2.0", RELEASE_TEXT, &no_intro).is_err());
    }

    #[test]
    fn the_first_releases_text_is_short_and_names_no_ticket() {
        let releases = built();
        let text = release_text(&releases, "0.1.0", "0.1.0", RELEASE_TEXT, &no_intro).unwrap();
        assert!(text.len() < 5_000, "{}", text.len());
        assert!(text.starts_with("### Install\n"), "{text}");
        assert!(
            text.contains("This first release holds 2 tickets"),
            "{text}"
        );
        assert!(text.contains("](https://shuyi.dev/changelog/)"), "{text}");
        for entry in releases.iter().flat_map(|r| &r.tickets) {
            assert!(!text.contains(&escape_md(&entry.title)), "{}", entry.title);
        }
        let text = release_text(&releases, "0.1.0", "0.1.0", RELEASE_TEXT, &intro).unwrap();
        assert!(
            text.starts_with("What the engine is.\n\n### Install\n"),
            "{text}"
        );
    }

    #[test]
    fn a_later_releases_text_has_the_same_start_then_its_section() {
        let releases = built();
        let text = release_text(&releases, "0.2.0", "0.2.0", RELEASE_TEXT, &intro).unwrap();
        assert!(
            text.starts_with("What the engine is.\n\n### Install\n"),
            "{text}"
        );
        for line in LINES {
            assert!(text.contains(&format!("\n{line}\n```")), "{line}: {text}");
        }
        assert!(text.contains("`cargo install --locked shuyi-cli`"));
        assert!(text.contains("`shuyi-0.2.0-x86_64-pc-windows-msvc.zip`"));
        assert!(text.contains("<https://shuyi.dev/news/generated/release-v0-2-0/>"));
        let at = |part: &str| text.find(part).unwrap_or_else(|| panic!("{part}: {text}"));
        assert!(at("release-v0-2-0/>") < at("### Added"));
        assert!(at("### Added") < at("### Changed"));
        assert!(at("### Changed") < at("### Fixed"));
    }

    #[test]
    fn a_releases_text_too_long_for_github_is_cut_after_a_line() {
        let releases = built();
        let long = |_: &str| Some("Words about the release.\n".repeat(20));
        let whole = release_text(&releases, "0.2.0", "0.2.0", RELEASE_TEXT, &long).unwrap();
        assert_eq!(
            release_text(&releases, "0.2.0", "0.2.0", whole.len(), &long).unwrap(),
            whole
        );
        let limit = whole.len() - 1;
        let cut = release_text(&releases, "0.2.0", "0.2.0", limit, &long).unwrap();
        assert!(cut.len() <= limit, "{} over {limit}", cut.len());
        let kept = cut.strip_suffix(CUT).unwrap();
        assert!(kept.ends_with('\n') && whole.starts_with(kept), "{kept}");
        assert!(kept.contains("### Added"), "{kept}");
    }

    #[test]
    fn a_rehearsals_text_names_the_files_it_uploads() {
        let releases = built();
        let archives = "0.2.0-pre.abcd1234";
        let text = release_text(&releases, "0.2.0", archives, RELEASE_TEXT, &no_intro).unwrap();
        for (_, end) in ARCHIVES {
            assert!(
                text.contains(&format!("`shuyi-{archives}-{end}`")),
                "{text}"
            );
        }
        assert!(!text.contains("`shuyi-0.2.0-x86_64"), "{text}");
    }

    #[test]
    fn an_introductions_zola_links_are_whole_addresses_in_a_release() {
        let linked = |_: &str| {
            Some(
                "[a](@/changelog.md) [b](@/learn/_index.md#start) \
                 [c](@/news/2026-11-27-snake/index.md) [d](@/news/2026-11-28-up.md \"Up\") \
                 [e](https://example.org/)"
                    .to_string(),
            )
        };
        let releases = built();
        let text = release_text(&releases, "0.2.0", "0.2.0", RELEASE_TEXT, &linked).unwrap();
        assert!(
            text.starts_with(
                "[a](https://shuyi.dev/changelog/) [b](https://shuyi.dev/learn/#start) \
                 [c](https://shuyi.dev/news/snake/) [d](https://shuyi.dev/news/up/ \"Up\") \
                 [e](https://example.org/)\n"
            ),
            "{text}"
        );
        // The site's post keeps them: Zola resolves them there.
        let pages = site_pages(&releases, &[], &linked);
        let post = pages.iter().find(|(path, _)| path.contains("release-"));
        let post = &post.unwrap().1;
        assert!(post.contains("](@/changelog.md)"), "{post}");
    }

    #[test]
    fn an_introduction_with_crlf_endings_loses_its_front_matter() {
        let crlf = |_: &str| Some("+++\r\ndraft = true\r\n+++\r\n\r\nWords.\r\n".to_string());
        assert_eq!(introduction(&crlf, "v0.2.0").as_deref(), Some("Words."));
    }

    #[test]
    fn a_tag_with_no_introduction_warns() {
        let warning = intro_warning("v0.2.0", &no_intro).unwrap();
        assert!(warning.starts_with("::warning::"), "{warning}");
        assert!(warning.contains("intro/v0.2.0.md"), "{warning}");
        // A file with its front matter alone is no introduction.
        let empty = |_: &str| Some("+++\ndraft = true\n+++\n\n".to_string());
        assert!(intro_warning("v0.2.0", &empty).is_some());
        assert_eq!(intro_warning("v0.2.0", &intro), None);
    }

    /// A ticket with one `migration` block whose `since` is `since`.
    fn with_since(id: &str, since: &str) -> (String, String) {
        ticket(
            id,
            "A break",
            "feature",
            "2026-11-14",
            &BREAKING.replace("since: 0.2.0", &format!("since: {since}")),
        )
    }

    #[test]
    fn a_new_tickets_since_is_the_workspace_version() {
        let equal = with_since("2101", "0.1.0");
        let newer = with_since("2102", "0.2.0");
        let added = vec![equal.0.clone(), newer.0.clone()];
        let errors = since_errors(&[equal, newer.clone()], &added, "0.1.0");
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with(&format!("tickets/done/{}:", newer.0)),
            "{errors:?}"
        );
        assert!(errors[0].contains("`since` is `0.2.0`"), "{errors:?}");
        assert!(errors[0].contains("is `0.1.0`"), "{errors:?}");
        // The fence's line is named.
        let line: usize = errors[0].split(':').nth(1).unwrap().parse().unwrap();
        assert_eq!(
            newer.1.lines().nth(line - 1).map(str::trim),
            Some("```migration")
        );
    }

    #[test]
    fn a_ticket_already_on_main_is_not_checked() {
        let old = with_since("2103", "0.2.0");
        assert_eq!(since_errors(&[old], &[], "0.1.0"), Vec::<String>::new());
    }

    #[test]
    fn the_readme_placeholder_says_what_to_write() {
        let (file, content) = with_since("2104", SINCE_PLACEHOLDER);
        let err = migrations(&file, &content).unwrap_err();
        assert!(err.contains("write the workspace `version`"), "{err}");
    }

    #[test]
    fn workspace_version_reads_the_root_manifest() {
        let manifest = "[workspace]\nmembers = []\n\n[workspace.package]\nversion = \"0.3.1\"\n";
        assert_eq!(workspace_version(manifest), Ok("0.3.1".to_string()));
        assert!(workspace_version("[workspace]\n").is_err());
        assert!(workspace_version("not toml [").is_err());
    }

    #[test]
    fn run_fails_a_moved_ticket_whose_since_is_not_the_workspaces() {
        let root =
            std::env::temp_dir().join(format!("xtask-changelog-since-{}", std::process::id()));
        let done = root.join("tickets").join("done");
        fs::create_dir_all(&done).unwrap();
        fs::write(
            root.join("Cargo.toml"),
            "[workspace.package]\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        let (file, content) = with_since("2105", "0.2.0");
        fs::write(done.join(&file), content).unwrap();
        let diff = format!("tickets/done/{file}\n");
        let git = |args: &[&str]| {
            if args[0] == "log" {
                return Ok("2026-11-14\t\t[2105] A break (#30)\n".to_string());
            }
            assert!(args.contains(&"HEAD^1"), "{args:?}");
            Ok(diff.clone())
        };
        let options = Options {
            site: None,
            format: Format::Markdown,
            base: Some("HEAD^1".into()),
            release: None,
            archives: None,
        };
        let Err(errors) = run(&root, &options, &git) else {
            panic!("a since of 0.2.0 passed");
        };
        assert!(errors[0].contains("`since` is `0.2.0`"), "{errors:?}");
        // Without git's history to compare with, nothing is new.
        let shallow = |args: &[&str]| match args[0] {
            "log" => Ok("2026-11-14\t\t[2105] A break (#30)\n".to_string()),
            _ => Err("no merge base".to_string()),
        };
        let unbased = Options {
            site: None,
            format: Format::Markdown,
            base: None,
            release: None,
            archives: None,
        };
        assert!(run(&root, &unbased, &shallow).is_ok());
        fs::remove_dir_all(&root).unwrap();
    }

    /// A pending merge whose `MERGE_HEAD` can't be read fails the run, not
    /// taken for a clone with no base, where nothing is new (ticket 3940).
    #[test]
    fn added_tickets_fails_on_a_merge_head_it_cant_read() {
        let root =
            std::env::temp_dir().join(format!("xtask-changelog-merge-{}", std::process::id()));
        // A directory where the file goes: it exists, and can't be read.
        fs::create_dir_all(root.join("MERGE_HEAD")).unwrap();
        let git = |args: &[&str]| match args[0] {
            "rev-parse" => Ok("MERGE_HEAD\n".to_string()),
            "merge-base" => Ok("abc\n".to_string()),
            _ => Ok(String::new()),
        };
        let error = added_tickets(&root, None, &git).unwrap_err();
        assert!(error.contains("can't be read"), "{error}");
        // With no merge pending and no base, nothing is new.
        fs::remove_dir_all(root.join("MERGE_HEAD")).unwrap();
        let no_base = |args: &[&str]| match args[0] {
            "rev-parse" => Ok("MERGE_HEAD\n".to_string()),
            _ => Err("no merge base".to_string()),
        };
        assert_eq!(added_tickets(&root, None, &no_base), Ok(Vec::new()));
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn strips_a_posts_front_matter() {
        assert_eq!(
            strip_front_matter("+++\ndraft = true\n+++\n\nHello\n"),
            "Hello\n"
        );
        assert_eq!(strip_front_matter("Hello\n"), "Hello\n");
    }

    #[test]
    fn the_markdown_snapshot() {
        snapshot("changelog-markdown.snap", &markdown(&built(), true));
    }

    #[test]
    fn the_keep_a_changelog_snapshot() {
        snapshot(
            "changelog-keep-a-changelog.snap",
            &keep_a_changelog(&built()),
        );
    }

    /// [`fake`] with one more month before its first tag.
    fn fake_with_september() -> (Vec<(String, String)>, String) {
        let (mut tickets, mut log) = fake();
        tickets.push(ticket(
            "2201",
            "Load assets",
            "feature",
            "2026-09-15",
            "Done.",
        ));
        log.push_str("2026-09-15\t\t[2201] Load assets (#20)\n");
        (tickets, log)
    }

    /// The pages of a tagged history, its months' among them.
    fn pages_of(
        tickets: &[(String, String)],
        log: &str,
        intro: &dyn Fn(&str) -> Option<String>,
    ) -> Vec<(String, String)> {
        let releases = build(tickets, log).unwrap();
        let months = months_before_first_tag(&releases, tickets, log).unwrap();
        site_pages(&releases, &months, intro)
    }

    #[test]
    fn the_site_snapshot() {
        let (tickets, log) = fake_with_september();
        let pages = pages_of(&tickets, &log, &|tag| {
            (tag == "v0.2.0")
                .then(|| "+++\ndraft = true\n+++\n\nThe timers moved to steps.\n".to_string())
        });
        let paths: Vec<&str> = pages.iter().map(|(p, _)| p.as_str()).collect();
        assert_eq!(
            paths,
            [
                "changelog.md",
                "news/generated/_index.md",
                "news/generated/release-v0-2-0.md",
                "news/generated/release-v0-1-0.md",
                "news/generated/changes-2026-11.md",
                "news/generated/changes-2026-10.md",
                "news/generated/changes-2026-09.md"
            ]
        );
        let mut all = String::new();
        for (path, text) in &pages {
            let _ = write!(all, "=== {path} ===\n{text}\n");
        }
        snapshot("changelog-site.snap", &all);
    }

    #[test]
    fn a_month_split_by_the_first_tag_keeps_its_post() {
        let (tickets, log) = fake_with_september();
        // The history as it was when the first tag's commit was its newest.
        let tagged = log.find("2026-11-01\ttag:").unwrap();
        let before = log[tagged..].replace("tag: v0.1.0, origin/v0.1.0", "");
        // Then, the tickets done were those the first release holds.
        let then: Vec<(String, String)> = tickets
            .iter()
            .filter(|(file, _)| {
                ["2001-", "2801-", "2201-"]
                    .iter()
                    .any(|id| file.starts_with(id))
            })
            .cloned()
            .collect();
        let as_then = site_pages(&build(&then, &before).unwrap(), &[], &no_intro);
        let now = pages_of(&tickets, &log, &no_intro);
        for month in ["2026-11", "2026-10", "2026-09"] {
            let path = format!("news/generated/changes-{month}.md");
            let post = |pages: &[(String, String)]| {
                pages
                    .iter()
                    .find(|(p, _)| *p == path)
                    .map_or_else(|| panic!("no {path}"), |(_, text)| text.clone())
            };
            assert_eq!(post(&now), post(&as_then), "{month}");
        }
        // November's post stops at the tag: 2301 is the next release's.
        let november = now.iter().find(|(p, _)| p.ends_with("changes-2026-11.md"));
        let november = &november.unwrap().1;
        assert!(november.contains("The workspace"), "{november}");
        assert!(!november.contains("Draw the scene"), "{november}");
    }

    #[test]
    fn a_later_commit_naming_a_ticket_leaves_its_month_post() {
        let (tickets, log) = fake_with_september();
        let log = format!("2026-12-06\t\t[2801] A fix of the website's words (#42)\n{log}");
        let pages = pages_of(&tickets, &log, &no_intro);
        let october = pages
            .iter()
            .find(|(p, _)| p.ends_with("changes-2026-10.md"));
        let october = &october.unwrap().1;
        assert!(october.contains("/pull/25"), "{october}");
    }

    #[test]
    fn run_reads_the_tickets_and_asks_git_for_the_log() {
        let root = std::env::temp_dir().join(format!("xtask-changelog-{}", std::process::id()));
        let done = root.join("tickets").join("done");
        fs::create_dir_all(&done).unwrap();
        let (file, content) = ticket("2801", "The website", "feature", "2026-10-20", "Done.");
        fs::write(done.join(file), content).unwrap();
        let git = |args: &[&str]| match args[0] {
            "log" => {
                assert!(args.contains(&"--first-parent"));
                Ok("2026-10-20\t\t[2801] The website (#25)\n".to_string())
            }
            // No merge is pending: `MERGE_HEAD`'s path holds no file.
            "rev-parse" => Ok("no-merge-head\n".to_string()),
            "merge-base" => Ok("abc\n".to_string()),
            _ => {
                assert_eq!(
                    args[..5],
                    [
                        "diff",
                        "--name-only",
                        "--no-renames",
                        "--diff-filter=A",
                        "abc"
                    ]
                );
                Ok(String::new())
            }
        };
        let options = Options {
            site: None,
            format: Format::Markdown,
            base: None,
            release: None,
            archives: None,
        };
        let Ok(Output::Stdout(text)) = run(&root, &options, &git) else {
            panic!("no markdown");
        };
        assert!(text.contains("## 2026-10 — 2026-10-20"));
        assert!(text.contains("/pull/25"));

        let site = Options {
            site: Some(root.join("content")),
            format: Format::Markdown,
            base: None,
            release: None,
            archives: None,
        };
        let Ok(Output::Pages(pages)) = run(&root, &site, &git) else {
            panic!("no pages");
        };
        write_pages(&root.join("content"), &pages).unwrap();
        assert!(root.join("content/changelog.md").is_file());
        assert!(
            root.join("content/news/generated/changes-2026-10.md")
                .is_file()
        );
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn a_done_ticket_that_names_a_game_not_out_yet_is_refused_in_each_part() {
        let game = ["Visions", "of", "Shuyi"].join(" ");
        let errors = |title: &str, notes: &str| {
            let tickets = [ticket("2801", title, "feature", "2026-10-20", notes)];
            named_tickets(&build(&tickets, "").unwrap())
        };
        assert_eq!(errors("The website", BREAKING), Vec::<String>::new());
        // The rest of a ticket isn't in the changelog.
        assert_eq!(
            errors("The website", &format!("Made for {game}.")),
            Vec::<String>::new()
        );
        let in_block = BREAKING.replace("A timer takes", &format!("{game}'s timer takes"));
        assert_ne!(in_block, BREAKING);
        for (title, notes) in [
            (format!("{game} waits"), "Done.".to_owned()),
            ("A".to_owned(), format!("Breaking: shuyi-core: `f`: {game}")),
            ("A".to_owned(), format!("Behaviour: shuyi-core: {game}")),
            ("A".to_owned(), format!("Security: shuyi-core: {game}")),
            ("A".to_owned(), in_block),
        ] {
            let found = errors(&title, &notes);
            assert_eq!(found.len(), 1, "{title}: {notes}");
            assert!(found[0].starts_with("tickets/done/2801-"), "{found:?}");
            assert!(!unnamed::names(&found[0]), "{found:?}");
        }
    }

    #[test]
    fn run_writes_a_releases_text_with_no_introduction_file() {
        let root =
            std::env::temp_dir().join(format!("xtask-changelog-text-{}", std::process::id()));
        let done = root.join("tickets").join("done");
        fs::create_dir_all(&done).unwrap();
        let (file, content) = ticket("2801", "The website", "feature", "2026-10-20", "Done.");
        fs::write(done.join(file), content).unwrap();
        let git = |args: &[&str]| match args[0] {
            "log" => Ok("2026-10-20\ttag: v0.1.0\t[2801] The website (#25)\n".to_string()),
            _ => Err("no merge base".to_string()),
        };
        let options = Options {
            site: None,
            format: Format::KeepAChangelog,
            base: None,
            release: Some("0.1.0".into()),
            archives: None,
        };
        let Ok(Output::Stdout(text)) = run(&root, &options, &git) else {
            panic!("no text");
        };
        assert!(text.starts_with("### Install\n"), "{text}");
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn since_must_be_three_numbers() {
        let mut m = Migration {
            since: "1.2.3".into(),
            what: "w".into(),
            old: "a".into(),
            new: "b".into(),
            before: "x y".into(),
            after: "z".into(),
            find: vec!["x".into()],
            line: 0,
        };
        assert_eq!(m.check(), Ok(()));
        for bad in ["1.2", "1.2.3.4", "1..3", "1.x.3", ""] {
            m.since = bad.into();
            assert!(m.check().is_err(), "{bad}");
        }
    }

    #[test]
    fn release_tags_are_v_and_three_numbers() {
        for bad in ["v1.2.3.4", "v1..3", "v1.a.3", "1.2.3", "v.1.2"] {
            assert!(!is_release_tag(bad), "{bad}");
        }
        assert!(is_release_tag("v0.1.0"));
    }

    #[test]
    fn a_ticket_subject_has_four_digits_in_brackets() {
        for bad in ["[abcd] x", "[123] x", "[12345] x", "2804 x", "[2804 x"] {
            assert_eq!(subject_ticket(bad), None, "{bad}");
        }
    }

    #[test]
    fn newer_keeps_the_later_date() {
        let mut date = None;
        newer(&mut date, "2026-10-02");
        newer(&mut date, "2026-10-01");
        assert_eq!(date.as_deref(), Some("2026-10-02"));
        newer(&mut date, "2026-10-03");
        assert_eq!(date.as_deref(), Some("2026-10-03"));
        newer(&mut date, "2026-10-03");
        assert_eq!(date.as_deref(), Some("2026-10-03"));
    }

    #[test]
    fn every_block_has_its_area() {
        let blocks = [
            ("1130", "Carved from the game"),
            ("2001", "Repository and foundation"),
            ("2101", "Core and simulation"),
            ("2201", "Assets and formats"),
            ("2301", "Frame, screens and skins"),
            ("2401", "Input"),
            ("2501", "Tools and AI support"),
            ("2601", "Networking"),
            ("2701", "Game styles and examples"),
            ("2801", "Docs and community"),
            ("2901", "Research"),
            ("3001", "Export targets"),
            ("3101", "3D and HD-2D"),
            ("9901", "Other tickets"),
        ];
        for (id, name) in blocks {
            assert_eq!(area(id).1, name, "{id}");
        }
        assert_eq!(area("2101").0, 21);
    }

    #[test]
    fn escape_md_leaves_code_alone() {
        assert_eq!(escape_md("a <b> [c] `<d>` e"), r"a \<b> \[c\] `<d>` e");
    }

    #[test]
    fn a_ticket_after_every_tag_goes_to_unreleased() {
        let (mut tickets, log) = fake();
        tickets.push(ticket("2999", "Later", "infra", "2027-01-01", "Done."));
        let releases = build(&tickets, &log).unwrap();
        assert_eq!(releases.len(), 3);
        assert_eq!(releases[0].name(), "Unreleased");
        assert!(releases[0].tickets.iter().any(|t| t.id == "2999"));

        // With no commit after the last tag, Unreleased is made first.
        let log = log.lines().skip(2).collect::<Vec<_>>().join(
            "
",
        );
        let releases = build(&tickets, &log).unwrap();
        let names: Vec<&str> = releases.iter().map(Release::name).collect();
        assert_eq!(names, ["Unreleased", "v0.2.0", "v0.1.0"]);
        assert_eq!(releases[0].tickets.len(), 2);
    }

    #[test]
    fn keep_a_changelog_dates_only_the_tags() {
        let (tickets, _) = fake();
        let log = "2026-11-10		[2301] Draw the scene (#34)
";
        let text = keep_a_changelog(&build(&tickets, log).unwrap());
        assert!(
            text.contains(
                "## [2026-11]
"
            ),
            "{text}"
        );
        assert!(!text.contains("## [2026-11] -"), "{text}");
    }

    #[test]
    fn git_runs_and_reports_its_failures() {
        let root = std::env::temp_dir();
        let git = system_git(&root);
        assert!(git(&["--version"]).unwrap().starts_with("git version"));
        assert!(
            git(&["no-such-subcommand"])
                .unwrap_err()
                .contains("no-such-subcommand")
        );
    }
}

//! `cargo xtask ticket-lint`: validates ticket files under `tickets/{open,done}`
//! against the conventions in `tickets/README.md`.
//!
//! Ported from the game's lint (its `crates/xtask/src/tickets.rs`), with this
//! repository's differences: `blocked_by` may name a game ticket as
//! `game#NNNN`, `Parked:` tickets have their own rules, and the valid `type`s
//! are this repository's.
//!
//! It also warns, never fails, on a clause in an open ticket that waits on a
//! ticket already done ("if NNNN is done", ticket 2017): the PR that closed
//! it should have settled the clause (the `work-ticket` skill, §5). And it
//! fails a clause that names an open ticket which never names it back (ticket
//! 2027): if the clause's ticket lands first, nothing tells the other one
//! what was left to it.
//!
//! The warning reads the docs too (`docs/**/*.md`, but not `docs/adr/` or
//! `docs/ROADMAP.md`), and a done ticket with an unticked acceptance box
//! fails (ticket 2023).
//!
//! An open ticket, not parked, that is `status: blocked` with every blocker
//! done fails. And the ticket a PR moves to `done/` (ticket 2059) warns on a
//! line of its completion notes that promises later work and names no ticket,
//! and fails when its body names a `game#NNNN` and no `Game:` line says which
//! game PR or ticket adopts it. It also fails when its completion notes
//! have no `Follow-ups:` line naming the tickets it leaves, or saying
//! `Follow-ups: none` (ticket 3549), and, for a `bug`, when no `Guard:`
//! line names what fails if the problem comes back (ticket 3574, `guard`).
//!
//! A ticket or an ADR whose number the PR's base doesn't have needs a ref
//! reserving it for the PR (ticket 3564, `reserved`): `main.rs` runs that
//! guard beside these rules.
//!
//! An open `feature` or `infra` ticket of effort `high` or above has an
//! estimate of its size, and past 1,000 lines a split point; the PR's done
//! ticket's `Size:` line has a number and a reason (ticket 2053, `size`).
//!
//! While the first release (2005) is open, an open `MVP` ticket it doesn't
//! wait for fails, and so does an open ticket it waits for, directly or
//! through a blocker, whose milestone is neither `MVP` nor
//! `"Engine: public"`. The list *Left before the release* in
//! `docs/ROADMAP.md`, which `cargo xtask roadmap` writes, warns when it
//! differs from `tickets/` (ticket 2099, `release`).
//!
//! A row of `docs/ROADMAP.md` whose first cell is a ticket id warns when
//! its `(done)` mark isn't what `cargo xtask roadmap` writes, and fails when
//! the id is in neither folder, release or not; and an optional `rank:` must
//! be a positive integer (ticket 3514, `marks`; `cargo xtask tickets ready`,
//! `ready`, reads both). The list and the marks only warn because the
//! adr-index bot writes them on `main` after each merge, and a PR leaves
//! them as its base has them (ticket 3906, `roadmap_guard`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::Path;
use std::process::Command;

use serde_norway::Value;

pub mod conflicts;
mod criteria;
pub mod docs;
pub mod doubt;
pub mod footprint;
pub mod graph;
mod guard;
pub(crate) mod marks;
mod moved;
pub mod peers;
mod pr;
pub mod pr_ready;
mod questions;
pub mod ready;
pub(crate) mod release;
pub mod reserved;
pub mod roadmap_guard;
pub mod show;
mod size;
pub mod weights;
use criteria::{check_done_boxes, check_done_progress};
pub use pr::{Pr, PrKind, pr_kind, title_forms};
pub(crate) use size::size_line;

const REQUIRED_KEYS: &[&str] = &[
    "id",
    "title",
    "type",
    "milestone",
    "model",
    "effort",
    "status",
    "blocked_by",
    "nick_input",
];

const VALID_TYPES: &[&str] = &["feature", "infra", "decision", "bug", "research"];
/// The model pairs an open ticket may name (`tickets/README.md`, *Model
/// and effort guidance*; decision of 2026-12-21, ticket 4246).
const VALID_MODELS: &[&str] = &["sonnet-5.6 / gpt-6.1-terra", "opus-5.6 / gpt-6.2-sol"];
/// The pairs before tickets 3949 and 4246, which a done ticket keeps: its
/// `model` line records what it was worked on, so it is never rewritten.
const RETIRED_MODELS: &[&str] = &[
    "haiku-4.5 / gpt-6-luna",
    "sonnet-5 / gpt-6.1-terra",
    "opus-5.5 / gpt-6.1-sol",
    "fable-5.1 / gpt-6-astra",
    "haiku-5.5 / gpt-6-luna",
    "sonnet-5.5 / gpt-6.1-terra",
    "opus-5.5 / gpt-6.2-sol",
    "fable-5.2 / gpt-6.3-astra",
];
const VALID_EFFORTS: &[&str] = &["low", "medium", "high", "xhigh", "max"];
const VALID_STATUSES: &[&str] = &["todo", "in-progress", "blocked", "done"];
const VALID_NICK_INPUTS: &[&str] = &["none", "decision", "setup", "sign-off"];

/// The prefix of a game ticket in `blocked_by`.
const GAME_PREFIX: &str = "game#";
/// The prefix of a parked ticket's title.
const PARKED_TITLE: &str = "Parked:";
/// The start of the note a parked ticket has right under its heading.
const PARKED_NOTE: &str = "> **Parked**";
/// The game repository, for `game#NNNN` ids.
const GAME_REPO: &str = "ibasho-corp/visions-of-shuyi";
/// Shuyi Crew's repository, for `crew#NNNN` ids.
const CREW_REPO: &str = "ibasho-corp/shuyi-crew";

/// A sibling repository whose tickets an engine ticket's `blocked_by` may
/// name: the game's (`game#NNNN`) and Shuyi Crew's (`crew#NNNN`, ADR-0214).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sibling {
    Game,
    Crew,
}

impl Sibling {
    const ALL: [Self; 2] = [Self::Game, Self::Crew];

    const fn prefix(self) -> &'static str {
        match self {
            Self::Game => GAME_PREFIX,
            Self::Crew => moved::CREW_PREFIX,
        }
    }

    const fn repo(self) -> &'static str {
        match self {
            Self::Game => GAME_REPO,
            Self::Crew => CREW_REPO,
        }
    }

    /// Its name in a message: `game ticket`, `Shuyi Crew ticket`.
    const fn name(self) -> &'static str {
        match self {
            Self::Game => "game",
            Self::Crew => "Shuyi Crew",
        }
    }

    /// The option that reads it from a checkout instead of GitHub.
    const fn flag(self) -> &'static str {
        match self {
            Self::Game => "--game-repo",
            Self::Crew => "--crew-repo",
        }
    }

    /// The sibling `dep` names and the id after its prefix, or `None` for
    /// an id of this repository.
    fn of(dep: &str) -> Option<(Self, &str)> {
        Self::ALL
            .into_iter()
            .find_map(|s| dep.strip_prefix(s.prefix()).map(|id| (s, id)))
    }
}

/// Whether `dep` names a sibling's ticket (`game#1300`, `crew#0002`).
fn is_sibling_id(dep: &str) -> bool {
    Sibling::of(dep).is_some()
}

/// Which of the two ticket folders a file lives in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Folder {
    Open,
    Done,
}

impl Folder {
    const fn dirname(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
        }
    }
}

/// The fields pulled out of a ticket's frontmatter that later checks need.
#[derive(Debug, Default, PartialEq, Eq)]
struct TicketFields {
    id: Option<String>,
    /// The title: the PR's done ticket's is compared with the base's (3554),
    /// and the release's list names each ticket by it (2099).
    title: Option<String>,
    /// The milestone: what the first release waits for (ticket 2099).
    milestone: Option<String>,
    status: Option<String>,
    completed: Option<String>,
    /// `type` and `effort`: whether an open ticket needs an estimate
    /// (ticket 2053), and whether a done one needs a `Guard:` line (3574).
    kind: Option<String>,
    effort: Option<String>,
    /// The `model` pair, as written: how Shuyi Crew's `step` starts the
    /// ticket (`tickets graph`, ticket 4063).
    model: Option<String>,
    /// `nick_input`: an open product question needs `decision` (3735).
    nick_input: Option<String>,
    blocked_by: Option<Vec<String>>,
    /// The files and resources the author says it touches (ticket 3567).
    touches: Vec<String>,
    /// Whether the title starts with `Parked:`.
    parked: bool,
    /// The optional `rank:`, lower first: where `tickets ready` puts a
    /// ticket whose place the roadmap doesn't give (ticket 3514).
    rank: Option<u32>,
    /// The body after the frontmatter, CRLF read as LF, and the line it
    /// starts on in the file: the checks of the PR's own ticket read it.
    body: String,
    body_line: usize,
}

/// One ticket file: where it is, what it says, and every problem found in
/// isolation (i.e. not requiring knowledge of other tickets).
struct Ticket {
    /// Path relative to the repo root, for error messages.
    display_path: String,
    folder: Folder,
    fields: TicketFields,
    errors: Vec<String>,
    /// The clauses that wait on other tickets, read from open tickets only.
    clauses: Vec<Clause>,
    /// The ticket ids its body names (`named_ids`).
    names: HashSet<String>,
}

/// A clause in a ticket's body that waits on other tickets, such as "if
/// 2204 is done".
#[derive(Debug, PartialEq, Eq)]
struct Clause {
    /// The clause's first line in the file, frontmatter counted.
    line: usize,
    /// The clause's words, as read.
    text: String,
    /// The ticket ids it waits on.
    ids: Vec<String>,
}

/// Where one sibling's ids are checked.
pub enum RepoSource<'a> {
    /// A local checkout of its repository (`--game-repo <path>`,
    /// `--crew-repo <path>`).
    Checkout(&'a Path),
    /// Its repository on GitHub, through `gh api`.
    GitHub,
}

/// Where each sibling's ids are checked.
pub struct Sources<'a> {
    pub game: RepoSource<'a>,
    pub crew: RepoSource<'a>,
}

impl<'a> Sources<'a> {
    /// Each sibling from its checkout when one is given, else from GitHub.
    pub fn new(game: Option<&'a Path>, crew: Option<&'a Path>) -> Self {
        let source = |path: Option<&'a Path>| path.map_or(RepoSource::GitHub, RepoSource::Checkout);
        Self {
            game: source(game),
            crew: source(crew),
        }
    }

    /// Both siblings from one folder: a test's, which never reaches GitHub.
    #[cfg(test)]
    pub fn at(path: &'a Path) -> Self {
        Self::new(Some(path), Some(path))
    }

    const fn of(&self, sibling: Sibling) -> &RepoSource<'a> {
        match sibling {
            Sibling::Game => &self.game,
            Sibling::Crew => &self.crew,
        }
    }
}

/// One sibling's ticket ids, or why they couldn't be read.
enum RepoTickets {
    /// Every id, and those in its `tickets/done/`.
    Known {
        all: HashSet<String>,
        done: HashSet<String>,
    },
    Unavailable(String),
}

impl RepoTickets {
    fn empty() -> Self {
        Self::Known {
            all: HashSet::new(),
            done: HashSet::new(),
        }
    }
}

/// The siblings' ticket ids, each read only when some ticket names it, and
/// otherwise empty.
struct SiblingTickets {
    game: RepoTickets,
    crew: RepoTickets,
}

impl SiblingTickets {
    #[cfg(test)]
    fn none() -> Self {
        Self {
            game: RepoTickets::empty(),
            crew: RepoTickets::empty(),
        }
    }

    const fn of(&self, sibling: Sibling) -> &RepoTickets {
        match sibling {
            Sibling::Game => &self.game,
            Sibling::Crew => &self.crew,
        }
    }

    /// Whether `dep` is a sibling's ticket in that sibling's `tickets/done/`.
    fn is_done(&self, dep: &str) -> bool {
        Sibling::of(dep).is_some_and(|(sibling, id)| {
            matches!(self.of(sibling), RepoTickets::Known { done, .. } if done.contains(id))
        })
    }

    /// Why `dep`'s sibling couldn't be read, when `dep` is a sibling's id
    /// and it couldn't.
    fn unread(&self, dep: &str) -> Option<&str> {
        let (sibling, _) = Sibling::of(dep)?;
        match self.of(sibling) {
            RepoTickets::Unavailable(why) => Some(why),
            RepoTickets::Known { .. } => None,
        }
    }
}

/// What the lint found: errors fail it, warnings don't.
#[derive(Default)]
pub struct Report {
    pub errors: Vec<String>,
    pub warnings: Vec<String>,
}

/// Runs every ticket-lint rule against `repo_root`. `pr` is the
/// `--pr-branch` and `--pr-title` values, if any, and `base` the revision a
/// ticket-only PR's diff is read against (`--base`). A sibling's ticket ids
/// are read from `sources` only when some `blocked_by` names one.
pub fn run(repo_root: &Path, pr: Option<Pr>, base: Option<&str>, sources: &Sources) -> Report {
    let mut tickets = Vec::new();
    let mut report = Report::default();

    for folder in [Folder::Open, Folder::Done] {
        let dir = repo_root.join("tickets").join(folder.dirname());
        match read_ticket_files(&dir) {
            Ok(files) => {
                for (filename, content) in files {
                    let display_path = format!("tickets/{}/{filename}", folder.dirname());
                    tickets.push(parse_ticket(display_path, folder, &filename, &content));
                }
            }
            Err(e) => report.errors.push(format!("{}: {e}", dir.display())),
        }
    }

    for ticket in &tickets {
        for err in &ticket.errors {
            report
                .errors
                .push(format!("{}: {err}", ticket.display_path));
        }
    }

    report.errors.extend(check_unique_ids(&tickets));
    check_open_questions(&tickets, &mut report);

    let siblings = sibling_ticket_ids(sources, &tickets);
    check_blockers(repo_root, &tickets, &siblings, &mut report);

    if let Some(pr) = pr {
        match pr::lint_kind(pr, &tickets, || changed_files(repo_root, base)) {
            Ok(kind) => {
                if let PrKind::Work(id) = &kind
                    && let Some(done) = tickets
                        .iter()
                        .find(|t| t.folder == Folder::Done && t.fields.id.as_deref() == Some(id))
                {
                    check_prs_done_ticket(done, &tickets, &mut report);
                    let base_title = base_title(repo_root, base, done);
                    report.warnings.extend(criteria::check_title_after_split(
                        done,
                        base_title.as_deref(),
                    ));
                }
                // The changed files: a ticket-only PR's, a post's and a Crew
                // pin PR's are held to them, and any PR's to the Shuyi Crew
                // pin's ledger. Only those kinds read them before the
                // ledger's check (ticket 3772), so for the others git's
                // failure (no repository) leaves them unread, as before.
                let needs_files = matches!(
                    kind,
                    PrKind::TicketsOnly(_) | PrKind::Post | PrKind::CrewPin { .. }
                );
                match changed_files(repo_root, base) {
                    Ok(changed) => {
                        // Any PR that changes the Shuyi Crew pin's ledger
                        // keeps its history; a Crew pin PR's title is its
                        // last move, and each other file it changes is a
                        // fix a row names (ticket 3772).
                        let at_base = |path: &str| file_at_base(repo_root, base, path);
                        report.errors.extend(crate::crew::check_ledger_kept(
                            repo_root, &changed, &at_base,
                        ));
                        if let PrKind::CrewPin { from, to } = &kind {
                            report.errors.extend(crate::crew::check_pin_pr(
                                repo_root, from, to, &changed, &at_base,
                            ));
                        }
                        report
                            .errors
                            .extend(pr::check_pr(&tickets, &kind, &changed));
                    }
                    Err(e) if needs_files => report.errors.push(e),
                    // The checks that read no file still run: a work PR's
                    // ticket must be in done/.
                    Err(_) => report.errors.extend(pr::check_pr(&tickets, &kind, &[])),
                }
            }
            Err(e) => report.errors.push(e),
        }
    }

    report.errors.extend(check_mirrors(&tickets));
    match crate::decisions::known_ids(repo_root) {
        Ok(known) => report.errors.extend(check_decision_ids(&tickets, &known)),
        Err(e) => report.errors.push(e),
    }
    report.errors.extend(footprint::lint(repo_root, &tickets));
    let unestimated = fs::read_to_string(repo_root.join(size::UNESTIMATED))
        .map_or_default(|text| size::unestimated_ids(&text));
    let (errors, warnings) = size::check_estimates(&tickets, &unestimated);
    report.errors.extend(errors);
    report.warnings.extend(warnings);
    release::lint(repo_root, &tickets, &mut report);
    report.errors.extend(check_known_bugs(repo_root, &tickets));
    // The flaky gates' ledger names open tickets only (ticket 2064).
    let ids_in = |folder: Folder| -> HashSet<&str> {
        tickets
            .iter()
            .filter(|t| t.folder == folder)
            .filter_map(|t| t.fields.id.as_deref())
            .collect()
    };
    report.errors.extend(crate::flaky::lint(
        repo_root,
        &ids_in(Folder::Open),
        &ids_in(Folder::Done),
    ));
    match read_docs(repo_root) {
        Ok(docs) => report.warnings.extend(check_clauses(&tickets, &docs)),
        Err(e) => {
            report.errors.push(format!("docs: {e}"));
            report.warnings.extend(check_clauses(&tickets, &[]));
        }
    }
    report
}

/// The bugs that public texts name, and each open release ticket that lacks
/// one (ticket 4730).
fn check_known_bugs(repo_root: &Path, tickets: &[Ticket]) -> Vec<String> {
    let plans: Vec<crate::known_bugs::Plan> = tickets
        .iter()
        .filter(|t| t.folder == Folder::Open)
        .filter_map(|t| {
            Some(crate::known_bugs::Plan {
                path: &t.display_path,
                title: t.fields.title.as_deref()?,
                blocked_by: release::blockers(t),
            })
        })
        .collect();
    crate::known_bugs::lint(repo_root, &plans)
}

/// Each ticket's `## Open questions` (tickets 3735 and 3947), its errors
/// prefixed with its path.
fn check_open_questions(tickets: &[Ticket], report: &mut Report) {
    for ticket in tickets {
        let errors = questions::check(
            ticket.folder,
            ticket.fields.nick_input.as_deref(),
            &ticket.fields.body,
            ticket.fields.body_line,
        );
        let path = &ticket.display_path;
        report
            .errors
            .extend(errors.into_iter().map(|e| format!("{path}: {e}")));
    }
}

pub(crate) fn read_ticket_files(dir: &Path) -> std::io::Result<Vec<(String, String)>> {
    let mut files = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        if Path::new(name).extension().is_none_or(|ext| ext != "md") || name == "README.md" {
            continue;
        }
        let content = fs::read_to_string(entry.path())?;
        files.push((name.to_string(), content));
    }
    files.sort_by(|a, b| a.0.cmp(&b.0));
    Ok(files)
}

/// What is wrong with a ticket's file name: its shape, and a path from the
/// repository's root too long for a game's Windows checkout (ticket 2071).
fn filename_errors(folder: Folder, filename: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if !is_valid_ticket_filename(filename) {
        errors.push(format!(
            "filename `{filename}` must match `^\\d{{4}}-[a-z0-9-]+\\.md$`"
        ));
    }
    let repo_path = format!("tickets/{}/{filename}", folder.dirname());
    errors.extend(crate::paths::path_error(&repo_path));
    errors
}

/// The frontmatter's fields the later checks read; the body is set apart.
fn read_fields(map: &serde_norway::Mapping) -> TicketFields {
    TicketFields {
        id: scalar_string(map, "id"),
        title: scalar_string(map, "title"),
        milestone: scalar_string(map, "milestone"),
        status: scalar_string(map, "status"),
        completed: scalar_string(map, "completed"),
        kind: scalar_string(map, "type"),
        effort: scalar_string(map, "effort"),
        model: scalar_string(map, "model"),
        nick_input: scalar_string(map, "nick_input"),
        ..TicketFields::default()
    }
}

fn parse_ticket(display_path: String, folder: Folder, filename: &str, content: &str) -> Ticket {
    let mut errors = filename_errors(folder, filename);

    let mut fields = TicketFields::default();
    // A checkout with CRLF line endings reads the same as one with LF.
    let content = content.replace("\r\n", "\n");
    let (clauses, names) = read_body(folder, &content);

    match extract_frontmatter(&content) {
        None => errors.push("missing or malformed frontmatter (no `---` delimiters)".to_string()),
        Some((fm_text, body)) => match serde_norway::from_str::<Value>(fm_text) {
            Err(e) => errors.push(format!("frontmatter is not valid YAML: {e}")),
            Ok(value) => {
                let Value::Mapping(map) = &value else {
                    errors.push("frontmatter must be a YAML mapping".to_string());
                    return Ticket {
                        display_path,
                        folder,
                        fields,
                        errors,
                        clauses,
                        names,
                    };
                };

                for key in REQUIRED_KEYS {
                    if !map.contains_key(Value::from(*key)) {
                        errors.push(format!("frontmatter is missing required key `{key}`"));
                    }
                }

                fields = read_fields(map);
                fields.blocked_by = read_blocked_by(map, &mut errors);
                fields.touches = read_touches(map, &mut errors);
                fields.rank = read_rank(map, &mut errors);

                if let Some(id) = &fields.id {
                    if let Some(stem) = filename.strip_suffix(".md") {
                        let prefix = stem.split('-').next().unwrap_or(stem);
                        if prefix != id {
                            errors.push(format!(
                                "`id: \"{id}\"` does not match filename prefix `{prefix}`"
                            ));
                        }
                    }
                } else if map.contains_key(Value::from("id")) {
                    errors.push("`id` must be a string".to_string());
                }

                check_enum(map, "type", VALID_TYPES, &mut errors);
                check_model(map, folder, &mut errors);
                check_enum(map, "effort", VALID_EFFORTS, &mut errors);
                check_enum(map, "status", VALID_STATUSES, &mut errors);
                check_enum(map, "nick_input", VALID_NICK_INPUTS, &mut errors);

                fields.body = body.to_string();
                fields.body_line = first_line_of(&content, body);
                fields.parked =
                    scalar_string(map, "title").is_some_and(|t| t.starts_with(PARKED_TITLE));
                if fields.parked {
                    errors.extend(check_parked(fields.status.as_deref(), body));
                }

                match folder {
                    Folder::Done => {
                        errors.extend(check_done_boxes(body, first_line_of(&content, body)));
                        errors.extend(check_done_progress(body, first_line_of(&content, body)));
                        if fields.status.as_deref() != Some("done") {
                            errors.push(
                                "tickets in `tickets/done/` must have `status: done`".to_string(),
                            );
                        }
                        if fields.completed.as_deref().is_none_or(str::is_empty) {
                            errors.push(
                                "tickets in `tickets/done/` must have a `completed:` date"
                                    .to_string(),
                            );
                        }
                    }
                    Folder::Open => {
                        if fields.status.as_deref() == Some("done") {
                            errors.push(
                                "tickets in `tickets/open/` must not have `status: done`"
                                    .to_string(),
                            );
                        }
                    }
                }
            }
        },
    }

    Ticket {
        display_path,
        folder,
        fields,
        errors,
        clauses,
        names,
    }
}

/// What later checks read from a ticket's body: its clauses, and the ids it
/// names. Done tickets are history: their clauses are never read.
fn read_body(folder: Folder, content: &str) -> (Vec<Clause>, HashSet<String>) {
    let Some((_, body)) = extract_frontmatter(content) else {
        return (Vec::new(), HashSet::new());
    };
    let clauses = match folder {
        Folder::Open => find_clauses(body, first_line_of(content, body)),
        Folder::Done => Vec::new(),
    };
    (clauses, named_ids(body))
}

/// The line, counted from 1, on which `body` (a suffix of `content`) starts.
fn first_line_of(content: &str, body: &str) -> usize {
    let before = &content[..content.len() - body.len()];
    before.matches('\n').count() + 1
}

/// One word of a ticket's body: lower-cased and its edges stripped of
/// Markdown and punctuation, whether a comma was among what was stripped from
/// its end, and its line.
struct Word {
    text: String,
    comma: bool,
    /// Whether a full stop, `!` or `?` ended the word: a sentence ends here.
    stop: bool,
    /// Whether the word is in a Markdown table row.
    cell: bool,
    line: usize,
}

/// What is stripped from a word's edges.
fn is_edge(c: char) -> bool {
    matches!(
        c,
        '*' | '_' | '`' | '(' | ')' | '[' | ']' | '{' | '}' | ',' | ':' | ';' | '.'
    )
}

/// The words of `body` outside fenced code blocks, each with its line.
/// `first_line` is the body's first line in the file.
fn words(body: &str, first_line: usize) -> Vec<Word> {
    let mut words = Vec::new();
    let mut fenced = false;
    for (n, line) in body.lines().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
            continue;
        }
        if fenced {
            continue;
        }
        let cell = line.trim_start().starts_with('|');
        for raw in line.split_whitespace() {
            let tail = &raw[raw.trim_end_matches(is_edge).len()..];
            let bare = raw.trim_end_matches(['!', '?']);
            words.push(Word {
                // A typographic apostrophe reads as the plain one.
                text: raw.trim_matches(is_edge).to_lowercase().replace('’', "'"),
                comma: tail.contains(','),
                stop: tail.contains('.') || bare.len() != raw.len(),
                cell,
                line: first_line + n,
            });
        }
    }
    words
}

/// Whether `words`, from `at`, read `expected` word for word.
fn reads(words: &[Word], at: usize, expected: &[&str]) -> bool {
    expected
        .iter()
        .enumerate()
        .all(|(i, e)| words.get(at + i).is_some_and(|w| w.text == *e))
}

/// The ids from `at`: one four-digit id, or several joined by `,`, `and` or
/// `or`. Returns them and the index of the word after the last one; no ids
/// when the word at `at` isn't one.
fn ids_at(words: &[Word], at: usize) -> (Vec<String>, usize) {
    let mut ids = Vec::new();
    let mut end = at;
    // Whether the next word may be an id: the first one, or one after a
    // comma or a joining word. A `for` over the words, so it always ends.
    let mut open = true;
    for (i, word) in words.iter().enumerate().skip(at) {
        let joins = matches!(word.text.as_str(), "and" | "or");
        if open && is_four_digits(&word.text) {
            ids.push(word.text.clone());
            end = i + 1;
            open = word.comma;
        } else if joins && i == end && !ids.is_empty() {
            open = true;
        } else {
            break;
        }
    }
    (ids, end)
}

/// The clause `words[start..end]`, which waits on `ids`.
fn clause(words: &[Word], start: usize, end: usize, ids: Vec<String>) -> Clause {
    let last = end - 1;
    let text = words[start..end]
        .iter()
        .zip(start..)
        .map(|(w, i)| {
            if w.comma && i < last {
                format!("{},", w.text)
            } else {
                w.text.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ");
    Clause {
        line: words[start].line,
        text,
        ids,
    }
}

/// What can follow the ids after `if`.
const AFTER_IF: &[&[&str]] = &[
    &["is", "done"],
    &["are", "done"],
    &["is", "not", "done"],
    &["are", "not", "done"],
    &["isn't", "done"],
    &["aren't", "done"],
    &["has", "landed"],
    &["have", "landed"],
    &["hasn't", "landed"],
    &["haven't", "landed"],
];
/// What can follow the ids after `when`.
const AFTER_WHEN: &[&[&str]] = &[&["is", "done"]];
/// What can follow the ids after `once`.
const AFTER_ONCE: &[&[&str]] = &[
    &["lands"],
    &["land"],
    &["is", "done"],
    &["are", "done"],
    &["has", "landed"],
    &["have", "landed"],
];
/// What can follow the ids after `until`.
const AFTER_UNTIL: &[&[&str]] = &[&["exists"], &["exist"], &["lands"], &["is", "done"]];
/// What can follow `if it`.
const AFTER_IF_IT: &[&[&str]] = &[&["is", "done"], &["is", "not", "done"], &["has", "landed"]];

/// What can follow the ids after the clause's first word.
fn after_forms(word: &str) -> Option<&'static [&'static [&'static str]]> {
    match word {
        "if" => Some(AFTER_IF),
        "when" => Some(AFTER_WHEN),
        "once" => Some(AFTER_ONCE),
        "until" => Some(AFTER_UNTIL),
        _ => None,
    }
}

/// The length of the first of `forms` that `words` read from `at`.
fn form_at(words: &[Word], at: usize, forms: &[&[&str]]) -> Option<usize> {
    forms
        .iter()
        .find(|form| reads(words, at, form))
        .map(|form| form.len())
}

/// The id before `words[start]` that "`<id>'s …, if it is done`" is about:
/// the nearest id in the same sentence, bare or with `'s`.
fn owner_id(words: &[Word], start: usize) -> Option<usize> {
    (0..start).rev().take_while(|&i| !words[i].stop).find(|&i| {
        let text = words[i].text.as_str();
        is_four_digits(text.strip_suffix("'s").unwrap_or(text))
    })
}

/// The clause that starts at `words[start]`, if one does, in one of the
/// forms `find_clauses` names.
fn clause_at(words: &[Word], start: usize) -> Option<Clause> {
    let word = words[start].text.as_str();
    if is_four_digits(word) && words[start].comma && reads(words, start + 1, &["if", "done"]) {
        return Some(clause(words, start, start + 3, vec![word.to_string()]));
    }
    if word == "if" && reads(words, start + 1, &["it"]) {
        let len = form_at(words, start + 2, AFTER_IF_IT)?;
        let owner = owner_id(words, start)?;
        let text = words[owner].text.as_str();
        let id = text.strip_suffix("'s").unwrap_or(text).to_string();
        return Some(clause(words, owner, start + 2 + len, vec![id]));
    }
    let (ids, end) = match word {
        "either" if reads(words, start, &["either", "order", "with"]) => ids_at(words, start + 3),
        "either" if reads(words, start, &["either", "order", "works", "with"]) => {
            ids_at(words, start + 4)
        }
        "waits" | "wait" if reads(words, start + 1, &["for"]) => ids_at(words, start + 2),
        _ => {
            let forms = after_forms(word)?;
            let (ids, end) = ids_at(words, start + 1);
            let len = form_at(words, end, forms)?;
            (ids, end + len)
        }
    };
    (!ids.is_empty()).then(|| clause(words, start, end, ids))
}

/// The clauses in `body` that wait on other tickets, in exactly these forms,
/// in any case, across line breaks and Markdown emphasis:
///
/// 1. `either order with <ids>` (and `either order works with <ids>`);
/// 2. `if <ids>` then `is done` / `are done` / `is not done` / `are not done`
///    / `isn't done` / `aren't done` / `has landed` / `have landed` /
///    `hasn't landed` / `haven't landed`;
/// 3. `when <ids> is done`;
/// 4. `<id>, if done`, as in "the book (NNNN, if done)";
/// 5. `waits for <ids>` (and `wait for <ids>`);
/// 6. `once <ids>` then `lands` / `land` / `is done` / `are done` / `has
///    landed` / `have landed`;
/// 7. `until <ids>` then `exists` / `exist` / `lands` / `is done`;
/// 8. `<id>'s …, if it is done` (or `if it has landed`): the id is the
///    nearest one before `if it` in the same sentence.
///
/// `<ids>` is one four-digit id, or several joined by `,`, `and` or `or`.
/// Fenced code blocks are skipped. `first_line` is the body's first line in
/// the file.
fn find_clauses(body: &str, first_line: usize) -> Vec<Clause> {
    let words = words(body, first_line);
    (0..words.len())
        .filter_map(|start| clause_at(&words, start))
        .collect()
}

/// The clauses of a doc: those of `find_clauses`, and `ticket <id> adds`
/// inside a table cell, a promise that ticket's PR should have settled.
fn find_doc_clauses(content: &str) -> Vec<Clause> {
    let words = words(content, 1);
    let mut found: Vec<Clause> = (0..words.len())
        .filter_map(|start| clause_at(&words, start))
        .collect();
    for start in 0..words.len() {
        let [ticket, id, adds] = [start, start + 1, start + 2].map(|i| words.get(i));
        if let (Some(t), Some(i), Some(a)) = (ticket, id, adds)
            && t.cell
            && t.text == "ticket"
            && is_four_digits(&i.text)
            && a.text == "adds"
        {
            found.push(clause(&words, start, start + 3, vec![i.text.clone()]));
        }
    }
    found.sort_by_key(|c| c.line);
    found
}

/// A doc under `docs/` and the clauses in it.
struct Doc {
    /// Path relative to the repo root, for warnings.
    display_path: String,
    clauses: Vec<Clause>,
}

/// One warning per file, line and id for each clause of an open ticket or a
/// doc that waits on a ticket in `tickets/done/`.
fn check_clauses(tickets: &[Ticket], docs: &[Doc]) -> Vec<String> {
    let done: HashSet<&str> = tickets
        .iter()
        .filter(|t| t.folder == Folder::Done)
        .filter_map(|t| t.fields.id.as_deref())
        .collect();
    let sources = tickets
        .iter()
        .map(|t| (&t.display_path, &t.clauses))
        .chain(docs.iter().map(|d| (&d.display_path, &d.clauses)));
    let mut seen = HashSet::new();
    let mut warnings = Vec::new();
    for (path, clauses) in sources {
        for clause in clauses {
            for id in clause.ids.iter().filter(|id| done.contains(id.as_str())) {
                if seen.insert((path, clause.line, id)) {
                    warnings.push(format!(
                        "{path}:{}: \"{}\": {id} is done, so settle the clause (work-ticket §5)",
                        clause.line, clause.text
                    ));
                }
            }
        }
    }
    warnings
}

/// The `.md` files under `docs/`, below it too, except `docs/adr/` and
/// `docs/ROADMAP.md`: ADRs are records of their time, the roadmap lists done
/// tickets on purpose. Sorted by path; no `docs/` has none.
fn read_docs(repo_root: &Path) -> std::io::Result<Vec<Doc>> {
    fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
        for entry in fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                if path.file_name().is_none_or(|n| n != "adr") {
                    walk(&path, out)?;
                }
            } else if path.extension().is_some_and(|e| e == "md")
                && path.file_name().is_none_or(|n| n != "ROADMAP.md")
            {
                out.push(path);
            }
        }
        Ok(())
    }
    let docs_dir = repo_root.join("docs");
    let mut paths = Vec::new();
    if docs_dir.is_dir() {
        walk(&docs_dir, &mut paths)?;
    }
    paths.sort();
    paths
        .into_iter()
        .map(|path| {
            let content = fs::read_to_string(&path)?.replace("\r\n", "\n");
            let display_path = path
                .strip_prefix(repo_root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            Ok(Doc {
                display_path,
                clauses: find_doc_clauses(&content),
            })
        })
        .collect()
}

/// The ticket ids `body` names: each run of exactly four ASCII digits that
/// isn't part of a longer word and doesn't follow `#` or `-` (`game#1131`,
/// `ADR-0005`). "1134's" names 1134.
///
/// `body` is cut into words of letters, digits, `_`, `#` and `-`; a word
/// names an id when it starts with exactly four digits and no letter, digit
/// or `_` follows them ("2206-2207" names 2206 only).
fn named_ids(body: &str) -> HashSet<String> {
    let joined = |c: char| c.is_ascii_alphanumeric() || c == '_';
    body.split(|c: char| !(joined(c) || matches!(c, '#' | '-')))
        .filter_map(|word| {
            let rest = word.trim_start_matches(|c: char| c.is_ascii_digit());
            let named = word.len() - rest.len() == 4 && !rest.starts_with(joined);
            named.then(|| word[..4].to_string())
        })
        .collect()
}

/// One error per file, line and id for each clause of an open ticket that
/// names another open ticket, not in its `blocked_by`, whose body never names
/// it back. If the clause's ticket lands first it moves to `done/`, where the
/// other's closing PR never looks (`work-ticket` §5), so whatever it left to
/// the other is lost unless the other says so.
fn check_mirrors(tickets: &[Ticket]) -> Vec<String> {
    let open: HashMap<&str, &Ticket> = tickets
        .iter()
        .filter(|t| t.folder == Folder::Open)
        .filter_map(|t| Some((t.fields.id.as_deref()?, t)))
        .collect();
    let mut seen = HashSet::new();
    let mut errors = Vec::new();
    for ticket in tickets.iter().filter(|t| t.folder == Folder::Open) {
        let Some(id) = ticket.fields.id.as_deref() else {
            continue;
        };
        let blockers = ticket.fields.blocked_by.as_deref().unwrap_or_default();
        for clause in &ticket.clauses {
            for other in &clause.ids {
                let Some(back) = open.get(other.as_str()) else {
                    continue;
                };
                if other == id || blockers.contains(other) || back.names.contains(id) {
                    continue;
                }
                if seen.insert((&ticket.display_path, clause.line, other)) {
                    errors.push(format!(
                        "{}:{}: \"{}\": {other} never names {id}, so write the other side \
                         there (write-ticket, Check the dependency chain)",
                        ticket.display_path, clause.line, clause.text
                    ));
                }
            }
        }
    }
    errors
}

/// Each `D-YYYY-MM-DD.N` a ticket names that `docs/decisions.md` doesn't
/// hold (ticket 3917): a decision is cited by an id it has.
fn check_decision_ids(tickets: &[Ticket], known: &BTreeSet<String>) -> Vec<String> {
    let mut errors = Vec::new();
    for ticket in tickets {
        for (line, id) in crate::decisions::id_refs(&ticket.fields.body) {
            if !known.contains(&id) {
                errors.push(format!(
                    "{}:{}: names {id}, which {} doesn't hold; cite a rule by its id there",
                    ticket.display_path,
                    ticket.fields.body_line + line - 1,
                    crate::decisions::DECISIONS
                ));
            }
        }
    }
    errors
}

/// A `Parked:` ticket has `status: blocked` and a `> **Parked**` note as the
/// first thing under its `# ` heading (`tickets/README.md`, *Parked tickets*).
fn check_parked(status: Option<&str>, body: &str) -> Vec<String> {
    let mut errors = Vec::new();
    if status != Some("blocked") {
        errors.push(format!(
            "a `{PARKED_TITLE}` ticket must have `status: blocked`, not `{}`",
            status.unwrap_or("(none)")
        ));
    }
    let mut lines = body.lines().skip_while(|l| !l.starts_with("# "));
    let has_heading = lines.next().is_some();
    let note = lines.find(|l| !l.trim().is_empty());
    if !has_heading || !note.is_some_and(|l| l.starts_with(PARKED_NOTE)) {
        errors.push(format!(
            "a `{PARKED_TITLE}` ticket must have a `{PARKED_NOTE}` note right under its `# ` heading"
        ));
    }
    errors
}

fn check_enum(map: &serde_norway::Mapping, key: &str, valid: &[&str], errors: &mut Vec<String>) {
    let Some(value) = scalar_string(map, key) else {
        return;
    };
    if !valid.contains(&value.as_str()) {
        errors.push(format!(
            "`{key}: {value}` is not one of {valid:?} (see tickets/README.md)"
        ));
    }
}

/// The `model:` line: one of the current pairs, or in `done/` a retired one.
fn check_model(map: &serde_norway::Mapping, folder: Folder, errors: &mut Vec<String>) {
    let retired = scalar_string(map, "model").is_some_and(|m| RETIRED_MODELS.contains(&m.as_str()));
    if retired && matches!(folder, Folder::Done) {
        return;
    }
    check_enum(map, "model", VALID_MODELS, errors);
}

/// The `blocked_by:` list; an error when it is not a list of strings.
fn read_blocked_by(map: &serde_norway::Mapping, errors: &mut Vec<String>) -> Option<Vec<String>> {
    let blocked_by = string_list(map, "blocked_by");
    if map.contains_key(Value::from("blocked_by"))
        && blocked_by.is_none()
        && !matches!(
            map.get(Value::from("blocked_by")),
            Some(Value::Sequence(seq)) if seq.is_empty()
        )
    {
        errors.push("`blocked_by` must be a list of ticket id strings".to_string());
    }
    blocked_by
}

/// The `touches:` list (ticket 3567), empty without one; an error when it
/// is not a list of strings.
fn read_touches(map: &serde_norway::Mapping, errors: &mut Vec<String>) -> Vec<String> {
    let touches = string_list(map, "touches");
    if touches.is_none() && map.contains_key(Value::from("touches")) {
        errors.push("`touches` must be a list of globs and resource ids".to_string());
    }
    touches.unwrap_or_default()
}

/// The optional `rank:` (ticket 3514); an error when it is there and not a
/// positive integer.
fn read_rank(map: &serde_norway::Mapping, errors: &mut Vec<String>) -> Option<u32> {
    let value = map.get(Value::from("rank"))?;
    let rank = match value {
        Value::Number(n) => n.as_u64().and_then(|n| u32::try_from(n).ok()),
        _ => None,
    }
    .filter(|&n| n > 0);
    if rank.is_none() {
        let shown = scalar_string(map, "rank").unwrap_or_else(|| "…".to_owned());
        errors.push(format!(
            "`rank: {shown}` must be a positive integer, lower first (tickets/README.md)"
        ));
    }
    rank
}

/// Reads `map[key]` as a plain scalar string, if present and scalar.
fn scalar_string(map: &serde_norway::Mapping, key: &str) -> Option<String> {
    match map.get(Value::from(key))? {
        Value::String(s) => Some(s.clone()),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

/// Reads `map[key]` as a list of plain strings, if present and every element
/// is a string.
fn string_list(map: &serde_norway::Mapping, key: &str) -> Option<Vec<String>> {
    let Value::Sequence(seq) = map.get(Value::from(key))? else {
        return None;
    };
    seq.iter()
        .map(|v| match v {
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .collect()
}

/// Exactly four ASCII digits.
fn is_four_digits(s: &str) -> bool {
    s.len() == 4 && s.bytes().all(|b| b.is_ascii_digit())
}

/// `NNNN-slug.md`: exactly four ASCII digits, a hyphen, then one or more
/// lowercase-kebab characters.
fn is_valid_ticket_filename(name: &str) -> bool {
    let Some(stem) = name.strip_suffix(".md") else {
        return false;
    };
    let bytes = stem.as_bytes();
    if bytes.len() < 6 || bytes[4] != b'-' || !bytes[..4].iter().all(u8::is_ascii_digit) {
        return false;
    }
    let slug = &stem[5..];
    !slug.is_empty()
        && slug
            .chars()
            .all(|c| c.is_ascii_digit() || c.is_ascii_lowercase() || c == '-')
}

/// Splits a ticket into the YAML text between the first `---` line and the
/// next line that starts with `---`, and the body after that line.
pub(crate) fn extract_frontmatter(content: &str) -> Option<(&str, &str)> {
    let after_open = content.strip_prefix("---\n")?;
    let end = after_open.find("\n---")?;
    let rest = &after_open[end + 1..];
    let body = rest.split_once('\n').map_or("", |(_, body)| body);
    Some((&after_open[..end], body))
}

fn check_unique_ids(tickets: &[Ticket]) -> Vec<String> {
    let mut seen: HashSet<&str> = HashSet::new();
    let mut errors = Vec::new();
    for ticket in tickets {
        let Some(id) = &ticket.fields.id else {
            continue;
        };
        if !seen.insert(id.as_str()) {
            errors.push(format!(
                "{}: duplicate ticket id `{id}`",
                ticket.display_path
            ));
        }
    }
    errors
}

/// The checks of what tickets name as blockers and of moved ids: each
/// `blocked_by` id exists, no open ticket writes a moved id bare (ADR-0210),
/// and no ticket is `blocked` on done blockers.
fn check_blockers(
    repo_root: &Path,
    tickets: &[Ticket],
    siblings: &SiblingTickets,
    report: &mut Report,
) {
    let moved = moved::read(repo_root).unwrap_or_else(|e| {
        report.errors.push(e);
        moved::Moved::new()
    });
    report.errors.extend(moved::check_bare_ids(tickets, &moved));
    let (errors, warnings) = check_blocked_by_exists(tickets, siblings, &moved);
    report.errors.extend(errors);
    report.warnings.extend(warnings);
    report
        .errors
        .extend(check_blocked_with_done_blockers(tickets, siblings));
}

/// Every `blocked_by` id is a ticket of this repository, or a sibling's
/// (`game#NNNN`, `crew#NNNN`: the engine's development may wait on Shuyi
/// Crew, ADR-0214) that its repository has. An id in `moved` is reported by
/// [`moved::check_bare_ids`] instead. Returns the errors and the warnings (a
/// sibling's id that can't be checked).
fn check_blocked_by_exists(
    tickets: &[Ticket],
    siblings: &SiblingTickets,
    moved: &moved::Moved,
) -> (Vec<String>, Vec<String>) {
    let known_ids: HashSet<&str> = tickets
        .iter()
        .filter_map(|t| t.fields.id.as_deref())
        .collect();

    let mut errors = Vec::new();
    let mut warnings = Vec::new();
    for ticket in tickets {
        let Some(blocked_by) = &ticket.fields.blocked_by else {
            continue;
        };
        for dep in blocked_by {
            let path = &ticket.display_path;
            if moved.contains_key(dep) {
                // An open ticket: `moved::check_bare_ids` says which form to
                // write. A done ticket: history, which may name it bare.
            } else if let Some((sibling, id)) = Sibling::of(dep) {
                if !is_four_digits(id) {
                    errors.push(format!(
                        "{path}: `blocked_by` entry `{dep}` must be `{}NNNN`",
                        sibling.prefix()
                    ));
                    continue;
                }
                match siblings.of(sibling) {
                    RepoTickets::Known { all, .. } if !all.contains(id) => {
                        errors.push(format!(
                            "{path}: `blocked_by` references unknown {} ticket `{dep}`",
                            sibling.name()
                        ));
                    }
                    RepoTickets::Known { .. } => {}
                    RepoTickets::Unavailable(why) => warnings.push(format!(
                        "{path}: `blocked_by` entry `{dep}` not checked: {why}"
                    )),
                }
            } else if !known_ids.contains(dep.as_str()) {
                errors.push(format!(
                    "{path}: `blocked_by` references unknown ticket id `{dep}`"
                ));
            }
        }
    }
    (errors, warnings)
}

/// The siblings' ticket ids, each read from `sources` only when a
/// `blocked_by` of `tickets` names it.
fn sibling_ticket_ids(sources: &Sources, tickets: &[Ticket]) -> SiblingTickets {
    let named = |sibling: Sibling| {
        tickets
            .iter()
            .filter_map(|t| t.fields.blocked_by.as_ref())
            .flatten()
            .any(|dep| dep.starts_with(sibling.prefix()))
    };
    let read = |sibling: Sibling| {
        if named(sibling) {
            repo_ticket_ids(sibling, sources.of(sibling))
        } else {
            RepoTickets::empty()
        }
    };
    SiblingTickets {
        game: read(Sibling::Game),
        crew: read(Sibling::Crew),
    }
}

/// One sibling's ticket ids, from the file names in its `tickets/open` and
/// `tickets/done`.
fn repo_ticket_ids(sibling: Sibling, source: &RepoSource) -> RepoTickets {
    let mut all = HashSet::new();
    let mut done = HashSet::new();
    for folder in [Folder::Open, Folder::Done] {
        let listed = match source {
            RepoSource::Checkout(root) => list_dir(&root.join("tickets").join(folder.dirname())),
            RepoSource::GitHub => list_on_github(sibling, folder.dirname()),
        };
        match listed {
            Ok(found) => {
                let ids = ticket_ids_from_names(&found);
                if folder == Folder::Done {
                    done.extend(ids.iter().cloned());
                }
                all.extend(ids);
            }
            Err(why) => return RepoTickets::Unavailable(why),
        }
    }
    RepoTickets::Known { all, done }
}

/// An error for each open ticket, not parked, that is `status: blocked`
/// though every one of its `blocked_by` ids is done (ticket 2059): this
/// repository's in `tickets/done/`, a sibling's (`game#`, `crew#`) in its
/// own when the lint could read it. Nothing would ever pick such a ticket
/// up. A ticket with no `blocked_by` is waiting on something no ticket
/// names, and passes.
fn check_blocked_with_done_blockers(tickets: &[Ticket], siblings: &SiblingTickets) -> Vec<String> {
    let done_here: HashSet<&str> = tickets
        .iter()
        .filter(|t| t.folder == Folder::Done)
        .filter_map(|t| t.fields.id.as_deref())
        .collect();
    let is_done = |dep: &String| {
        if is_sibling_id(dep) {
            siblings.is_done(dep)
        } else {
            done_here.contains(dep.as_str())
        }
    };
    tickets
        .iter()
        .filter(|t| t.folder == Folder::Open && !t.fields.parked)
        .filter(|t| t.fields.status.as_deref() == Some("blocked"))
        .filter_map(|t| {
            let deps = t.fields.blocked_by.as_deref()?;
            (!deps.is_empty() && deps.iter().all(is_done)).then(|| {
                format!(
                    "{}: `status: blocked`, but every blocker is done ({}); set `status: todo`, \
                     or name what still blocks it in `blocked_by`",
                    t.display_path,
                    deps.join(", ")
                )
            })
        })
        .collect()
}

/// What in a done ticket's completion notes promises later work (ticket
/// 2059, `AGENTS.md` rule 2), matched as whole words in any case.
const FOLLOW_UP_PHRASES: &[&str] = &[
    "worth a ticket",
    "for now",
    "follow-up",
    "follow-ups",
    "later",
    "not yet",
    "out of scope",
    "todo",
];

/// What starts a line or bullet that promises nothing a ticket would hold.
const NO_TICKET: &str = "No ticket:";

/// The units of a ticket's completion notes, outside fenced code blocks and
/// with inline code dropped: each bullet with its indented lines, and each
/// other line alone. Each comes with its first line, counted from the body's
/// first line `first_line`.
fn notes_units(body: &str, first_line: usize) -> Vec<(usize, String)> {
    let mut units: Vec<(usize, String)> = Vec::new();
    let mut in_notes = false;
    let mut fenced = false;
    // The indent of the bullet the last unit is, if it is one.
    let mut bullet: Option<usize> = None;
    for (n, line) in body.lines().enumerate() {
        if line.starts_with("# ") || line.starts_with("## ") {
            in_notes = line.trim_end() == COMPLETION_NOTES;
            bullet = None;
            continue;
        }
        if !in_notes {
            continue;
        }
        let text = line.trim_start();
        if text.starts_with("```") {
            fenced = !fenced;
            bullet = None;
            continue;
        }
        if fenced || text.is_empty() {
            bullet = None;
            continue;
        }
        let indent = line.len() - text.len();
        let text = without_inline_code(text);
        let marker = text.starts_with("- ")
            || text.starts_with("* ")
            || text.starts_with("+ ")
            || text
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        match (marker, bullet, units.last_mut()) {
            (false, Some(at), Some((_, unit))) if indent > at => {
                unit.push(' ');
                unit.push_str(&text);
            }
            _ => {
                bullet = marker.then_some(indent);
                units.push((first_line + n, text));
            }
        }
    }
    units
}

/// `text` without its `` `…` `` spans: a phrase in code is quoted, not
/// promised. A span opens with a run of backticks and closes with the next
/// run of the same length, as in `CommonMark`, so a double-backtick span
/// may hold a single backtick; a run that nothing closes is a literal
/// backtick and stays (ticket 3554).
fn without_inline_code(text: &str) -> String {
    let run_at = |at: usize| text[at..].bytes().take_while(|&b| b == b'`').count();
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    while let Some(found) = text[at..].find('`') {
        let open = at + found;
        // An escaped backtick (`\``, after an odd run of backslashes) opens
        // nothing: it is text, and the run's other backticks go on.
        let slashes = text[at..open]
            .bytes()
            .rev()
            .take_while(|&b| b == b'\\')
            .count();
        if slashes % 2 == 1 {
            out.push_str(&text[at..=open]);
            at = open + 1;
            continue;
        }
        let len = run_at(open);
        out.push_str(&text[at..open]);
        let mut search = open + len;
        let close = loop {
            let Some(next) = text[search..].find('`') else {
                break None;
            };
            let start = search + next;
            let n = run_at(start);
            if n == len {
                break Some(start + n);
            }
            search = start + n;
        };
        if let Some(end) = close {
            at = end;
        } else {
            out.push_str(&text[open..open + len]);
            at = open + len;
        }
    }
    out.push_str(&text[at..]);
    out
}

/// Whether lower-cased `text` holds `phrase` as whole words.
fn has_phrase(text: &str, phrase: &str) -> bool {
    let word = |c: char| c.is_alphanumeric() || c == '-';
    text.match_indices(phrase).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + phrase.len()..].chars().next();
        !before.is_some_and(word) && !after.is_some_and(word)
    })
}

/// Whether `text` names a ticket: one of `known` (this repository's ids),
/// a `game#NNNN`, or a `crew#NNNN` (Shuyi Crew's, ADR-0214).
fn names_a_ticket(text: &str, known: &HashSet<&str>) -> bool {
    named_ids(text).iter().any(|id| known.contains(id.as_str()))
        || names_prefixed(text, GAME_PREFIX)
        || names_prefixed(text, moved::CREW_PREFIX)
}

/// Whether `text` holds `prefix` followed by exactly four digits, as a
/// word of its own (`game#1131`, not `crew#37011`, `crew#3701draft` or
/// `xcrew#3701`).
fn names_prefixed(text: &str, prefix: &str) -> bool {
    let joined = |c: char| c.is_alphanumeric() || c == '_';
    text.match_indices(prefix).any(|(at, _)| {
        let id = at + prefix.len();
        !text[..at].ends_with(joined)
            && text.get(id..id + 4).is_some_and(is_four_digits)
            && !text[id + 4..].starts_with(joined)
    })
}

/// The checks of the ticket a PR moves to `done/`: its follow-ups (2059,
/// 3549), where its criteria not done went (3554), its game adopter (2059),
/// a bug's guard (3574) and its size (2053).
fn check_prs_done_ticket(done: &Ticket, tickets: &[Ticket], report: &mut Report) {
    let known = tickets
        .iter()
        .filter_map(|t| t.fields.id.as_deref())
        .collect();
    report.warnings.extend(check_prose_follow_ups(done, &known));
    report.errors.extend(check_follow_ups_line(done, &known));
    report
        .errors
        .extend(criteria::check_not_done_targets(done, &known));
    report.errors.extend(check_game_adopter(done));
    report.errors.extend(guard::check_guard_line(done));
    if let Err(e) = size_line(&done.fields.body) {
        report.errors.push(format!("{}: {e}", done.display_path));
    }
}

/// A warning for each line or bullet of a done ticket's completion notes
/// that promises later work in one of [`FOLLOW_UP_PHRASES`] and names no
/// ticket (ticket 2059). `known` is every ticket id of this repository. A
/// line or bullet that starts `No ticket: <why>` passes, and so does the
/// `Follow-ups:` line, which [`check_follow_ups_line`] reads.
fn check_prose_follow_ups(ticket: &Ticket, known: &HashSet<&str>) -> Vec<String> {
    let mut warnings = Vec::new();
    for (line, unit) in notes_units(&ticket.fields.body, ticket.fields.body_line) {
        let bare = unit
            .trim_start_matches(|c: char| matches!(c, '-' | '*' | '+' | '.') || c.is_ascii_digit())
            .trim_start();
        if bare
            .strip_prefix(NO_TICKET)
            .is_some_and(|why| !why.trim().is_empty())
            || bare.starts_with(FOLLOW_UPS)
            || names_a_ticket(&unit, known)
        {
            continue;
        }
        let lower = unit.to_lowercase();
        if let Some(phrase) = FOLLOW_UP_PHRASES.iter().find(|p| has_phrase(&lower, p)) {
            warnings.push(format!(
                "{}:{line}: \"{phrase}\" promises later work but names no ticket; write it \
                 (write-ticket) and name its id on the line, or start the line `{NO_TICKET} \
                 <why>` (AGENTS.md rule 2)",
                ticket.display_path
            ));
        }
    }
    warnings
}

/// The mark of the line that lists a done ticket's follow-ups (ticket 3549).
const FOLLOW_UPS: &str = "Follow-ups:";

/// What follows [`FOLLOW_UPS`] when a ticket leaves nothing to do.
const NO_FOLLOW_UPS: &str = "none";

/// An error when a done ticket's completion notes have no `Follow-ups:` line
/// that names the tickets it leaves (ids of `known`, or `game#NNNN`) or says
/// `Follow-ups: none` (ticket 3549, `work-ticket` §5.2). The line is there
/// even when nothing follows, so its absence is never read as "none".
fn check_follow_ups_line(ticket: &Ticket, known: &HashSet<&str>) -> Option<String> {
    let lists = |line: String| {
        let rest = line[FOLLOW_UPS.len()..].trim();
        let none = rest.get(..NO_FOLLOW_UPS.len()).is_some_and(|word| {
            word.eq_ignore_ascii_case(NO_FOLLOW_UPS)
                && !rest[NO_FOLLOW_UPS.len()..].starts_with(char::is_alphanumeric)
        });
        none || names_a_ticket(rest, known)
    };
    let body = &ticket.fields.body;
    (!notes_lines(body, FOLLOW_UPS).into_iter().any(lists)).then(|| {
        format!(
            "{}: no `{FOLLOW_UPS}` line in its completion notes names the tickets it leaves; \
             write `{FOLLOW_UPS} NNNN, MMMM` or `{FOLLOW_UPS} {NO_FOLLOW_UPS}` (work-ticket §5)",
            ticket.display_path
        )
    })
}

/// What follows `Game:` when the game takes nothing from a ticket.
const NOTHING_TO_ADOPT: &str = "nothing to adopt";

/// An error when a done ticket's body names a game ticket (`game#NNNN`)
/// and no `Game:` line of its completion notes names the game PR
/// (`visions-of-shuyi#N`, or its `…/pull/N` link) or game ticket
/// (`game#NNNN`) that adopts the change, or says `Game: nothing to adopt,
/// <why>` (ticket 2059, `work-ticket` §5.2).
fn check_game_adopter(ticket: &Ticket) -> Option<String> {
    let body = &ticket.fields.body;
    if !names_prefixed(body, GAME_PREFIX) {
        return None;
    }
    let adopts = |line: String| {
        let rest = line["Game:".len()..].trim();
        let reason = rest.strip_prefix(NOTHING_TO_ADOPT).map(|why| {
            why.trim_start_matches([',', ':', ';', '—', '-', ' '])
                .trim()
        });
        reason.is_some_and(|why| !why.is_empty())
            || names_prefixed(rest, GAME_PREFIX)
            || ["visions-of-shuyi#", "visions-of-shuyi/pull/"]
                .iter()
                .any(|pr| {
                    rest.match_indices(pr).any(|(at, _)| {
                        rest[at + pr.len()..].starts_with(|c: char| c.is_ascii_digit())
                    })
                })
    };
    (!notes_lines(body, "Game:").into_iter().any(adopts)).then(|| {
        format!(
            "{}: names a game ticket, but no `Game:` line in its completion notes names \
             the game PR (`ibasho-corp/visions-of-shuyi#N`) or game ticket (`game#NNNN`) that \
             adopts it; or write `Game: {NOTHING_TO_ADOPT}, <why>` (work-ticket §5)",
            ticket.display_path
        )
    })
}

fn list_dir(dir: &Path) -> Result<Vec<String>, String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    // An entry that can't be read leaves the listing incomplete: the folder
    // is unread, never read as lacking that ticket.
    let mut names = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        names.extend(entry.file_name().into_string().ok());
    }
    Ok(names)
}

/// One folder's file names through `gh api` (the contents API lists up to
/// 1000 files in a folder). What it does with `gh`'s answer is
/// `gh_listing`, tested without `gh`.
fn list_on_github(sibling: Sibling, folder: &str) -> Result<Vec<String>, String> {
    let output = Command::new("gh")
        .args([
            "api",
            &format!("repos/{}/contents/tickets/{folder}", sibling.repo()),
            "--jq",
            ".[].name",
        ])
        .output()
        .map_err(|e| {
            format!(
                "`gh` is not available ({e}); pass {} <path>",
                sibling.flag()
            )
        })?;
    gh_listing(
        sibling,
        folder,
        output.status.success(),
        &output.stdout,
        &output.stderr,
    )
}

/// The file names `gh api --jq '.[].name'` printed, one per line, or why it
/// failed.
fn gh_listing(
    sibling: Sibling,
    folder: &str,
    success: bool,
    stdout: &[u8],
    stderr: &[u8],
) -> Result<Vec<String>, String> {
    if !success {
        return Err(format!(
            "`gh api` could not list {}'s tickets/{folder} ({}); pass {} <path>",
            sibling.repo(),
            String::from_utf8_lossy(stderr).trim(),
            sibling.flag()
        ));
    }
    Ok(String::from_utf8_lossy(stdout)
        .lines()
        .map(str::to_string)
        .collect())
}

/// The ids of the ticket files among `names`.
fn ticket_ids_from_names(names: &[String]) -> HashSet<String> {
    names
        .iter()
        .filter(|n| is_valid_ticket_filename(n))
        .map(|n| n[..4].to_string())
        .collect()
}

/// The output of `git <args>` run in `repo_root`, or why it failed.
fn git(repo_root: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo_root)
        .output()
        .map_err(|e| format!("git doesn't run: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `base`, or where the working tree left `origin/main`, else `main`, a
/// pending merge's included (ticket 3940).
fn base_rev(repo_root: &Path, base: Option<&str>) -> Result<String, String> {
    match base {
        Some(base) => Ok(base.to_string()),
        None => crate::pr_base::pr_base(repo_root, "origin/main")
            .or_else(|_| crate::pr_base::pr_base(repo_root, "main")),
    }
}

/// The text of `path` as `base` has it (the same base as
/// [`changed_files`]): `Ok(None)` when it has no such file, `Err` when git
/// couldn't say.
fn file_at_base(
    repo_root: &Path,
    base: Option<&str>,
    path: &str,
) -> Result<Option<String>, String> {
    let rev = base_rev(repo_root, base)?;
    let listed = git(repo_root, &["ls-tree", "--name-only", &rev, "--", path])?;
    if listed.trim().is_empty() {
        return Ok(None);
    }
    git(repo_root, &["show", &format!("{rev}:{path}")]).map(Some)
}

/// The files the head changed from `base` (or from where it left
/// `origin/main`, else `main`), the working tree's included. A rename is
/// both its paths (`--no-renames`), and a path is read as it is, unquoted
/// and with its spaces (`-z`): a ticket-only PR's paths are checked against
/// each (ticket 3753).
fn changed_files(repo_root: &Path, base: Option<&str>) -> Result<Vec<String>, String> {
    let base = base_rev(repo_root, base)?;
    Ok(git(
        repo_root,
        &["diff", "--name-only", "--no-renames", "-z", &base],
    )?
    .split('\0')
    .filter(|path| !path.is_empty())
    .map(str::to_string)
    .collect())
}

/// The title the PR's done ticket had on the base, in `tickets/open/`, or
/// `None` when the base has no such file or git can't say (ticket 3554).
fn base_title(repo_root: &Path, base: Option<&str>, done: &Ticket) -> Option<String> {
    let filename = done.display_path.rsplit('/').next()?;
    let rev = base_rev(repo_root, base).ok()?;
    let content = git(
        repo_root,
        &["show", &format!("{rev}:tickets/open/{filename}")],
    )
    .ok()?;
    parse_ticket(String::new(), Folder::Open, filename, &content)
        .fields
        .title
}

/// A work-in-progress push's lint (`--wip`, the pre-push hook's
/// `SHUYI_WIP_PUSH=1`, ticket 3741): on a `t<NNNN>-` `branch` whose ticket
/// is still in `tickets/open/`, drops from `report` only the error that the
/// ticket isn't done, and warns instead. Every other error stays; CI never
/// passes `--wip`.
pub fn work_in_progress(repo_root: &Path, branch: &str, report: &mut Report) {
    let Some(id) = ticket_id_from_branch(branch) else {
        return;
    };
    let prefix = format!("{id}-");
    let open = read_ticket_files(&repo_root.join("tickets/open"))
        .is_ok_and(|files| files.iter().any(|(name, _)| name.starts_with(&prefix)));
    let skipped = pr::not_done(id);
    if open && report.errors.contains(&skipped) {
        report.errors.retain(|e| *e != skipped);
        report.warnings.push(format!(
            "work in progress (--wip): ticket {id} is still open, which CI fails until the PR \
             moves it to tickets/done/"
        ));
    }
}

/// The ticket a branch named `t<NNNN>-<slug>` is for, or `None` for any
/// other branch (`main`, `sonar/…`, `dependabot/…`, `game-NNNN-…`).
pub(crate) fn ticket_id_from_branch(branch: &str) -> Option<&str> {
    let rest = branch.strip_prefix('t')?;
    let (id, _slug) = rest.split_once('-')?;
    is_four_digits(id).then_some(id)
}

/// The heading of the section a ticket's `Breaking:` lines go in.
const COMPLETION_NOTES: &str = "## Completion notes";

/// Whether a line says there is nothing (`Breaking: none, why`): the first word
/// after its `mark` is `none`, in any case. A word is letters, digits, `_` and
/// `-`, so `nonempty` and `none_of` aren't.
pub(crate) fn says_none(line: &str, mark: &str) -> bool {
    line.strip_prefix(mark)
        .unwrap_or(line)
        .trim_start()
        .split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '-'))
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("none"))
}

/// The lines of `mark` that say something.
fn said_lines(body: &str, mark: &str) -> Vec<String> {
    let mut lines = notes_lines(body, mark);
    lines.retain(|line| !says_none(line, mark));
    lines
}

/// The `Breaking:` lines of a ticket (ADR-0038): each line under `## Completion
/// notes` that starts with `Breaking:`, after an optional `- ` list marker,
/// returned whole from `Breaking:` on ([`notes_lines`]). Lines in any other section don't count, and
/// neither does one that [says there is none](says_none).
pub(crate) fn breaking_lines(body: &str) -> Vec<String> {
    said_lines(body, "Breaking:")
}

/// The `Behaviour:` lines of a ticket (ticket 2066), read as [`breaking_lines`]
/// reads the `Breaking:` lines: a change a game sees with no break of the
/// public API (a validation, a default, an error's text, a label, an order).
pub(crate) fn behaviour_lines(body: &str) -> Vec<String> {
    said_lines(body, "Behaviour:")
}

/// The `Security:` lines of a ticket (ticket 3512, ADR-0244 §6), read as
/// [`breaking_lines`] reads the `Breaking:` lines: a hole the ticket fixed,
/// with its crates and its advisory's id.
pub(crate) fn security_lines(body: &str) -> Vec<String> {
    said_lines(body, "Security:")
}

/// Each line under `## Completion notes` that starts with `mark`, after an
/// optional `- ` list marker, returned from `mark` on. The marks of the
/// docs' rules are read with it (`crate::docs_rules::waived`, ticket 3534).
///
/// Each is read to its end, its wrapped lines joined by a space (ticket
/// 4084): a blank line, a list marker, a fence, a heading or the next mark
/// ends it ([`ends_a_line`]).
pub(crate) fn notes_lines(body: &str, mark: &str) -> Vec<String> {
    wrapped_notes_lines(body, mark)
        .into_iter()
        .map(|lines| lines.join(" "))
        .collect()
}

/// [`notes_lines`], each as the lines it is wrapped over, trimmed.
pub(crate) fn wrapped_notes_lines<'a>(body: &'a str, mark: &str) -> Vec<Vec<&'a str>> {
    let mut in_notes = false;
    // Whether the last line of `found` may go on.
    let mut open = false;
    let mut found: Vec<Vec<&str>> = Vec::new();
    // `lines` drops a CR before each LF too.
    for line in body.lines() {
        if line.starts_with("# ") || line.starts_with("## ") {
            in_notes = line.trim_end() == COMPLETION_NOTES;
            open = false;
            continue;
        }
        if !in_notes {
            continue;
        }
        let line = line.trim();
        let text = line.strip_prefix("- ").unwrap_or(line);
        if text.starts_with(mark) {
            found.push(vec![text]);
            open = true;
        } else if ends_a_line(line) {
            open = false;
        } else if open && let Some(last) = found.last_mut() {
            last.push(line);
        }
    }
    found
}

/// Whether `line`, trimmed, ends the marked line above it: it is blank, or
/// starts a list item, a fence, a heading, another mark or the "No break."
/// that notes say in place of one. As in Markdown,
/// a number starts a list after text only when it is 1, so a wrapped
/// "in 2026. Then" goes on.
fn ends_a_line(line: &str) -> bool {
    let heading = line.trim_start_matches('#');
    line.is_empty()
        || ["- ", "* ", "+ ", "1. ", "1) ", "```", "~~~"]
            .iter()
            .any(|start| line.starts_with(start))
        || matches!(line, "-" | "*" | "+")
        || (heading.len() < line.len() && heading.starts_with(' '))
        || line.starts_with("No break")
        || starts_a_mark(line)
}

/// Whether `line` starts with a mark (`Book:`, `No break:`, `**Tests:**`):
/// one to three words, the first with a capital, then a `:` and a space or
/// the line's end. Any such word counts, not only the marks a check reads:
/// the notes have more of them than a list would keep up with.
fn starts_a_mark(line: &str) -> bool {
    let line = line.trim_start_matches('*');
    let Some((mark, rest)) = line.split_once(':') else {
        return false;
    };
    let rest = rest.trim_start_matches('*');
    (rest.is_empty() || rest.starts_with(' '))
        && mark.starts_with(|c: char| c.is_ascii_uppercase())
        && mark
            .chars()
            .all(|c| c.is_ascii_alphabetic() || matches!(c, ' ' | '-'))
        && mark.split(' ').count() <= 3
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn ticket(id: &str, folder: Folder, status: &str, blocked_by: &[&str]) -> Ticket {
        Ticket {
            display_path: format!("tickets/{}/{id}-x.md", folder.dirname()),
            folder,
            fields: TicketFields {
                id: Some(id.to_string()),
                status: Some(status.to_string()),
                completed: None,
                blocked_by: Some(blocked_by.iter().map(|s| (*s).to_string()).collect()),
                ..TicketFields::default()
            },
            errors: Vec::new(),
            clauses: Vec::new(),
            names: HashSet::new(),
        }
    }

    fn known(all: &[&str], done: &[&str]) -> RepoTickets {
        let set = |ids: &[&str]| ids.iter().map(|s| (*s).to_string()).collect();
        RepoTickets::Known {
            all: set(all),
            done: set(done),
        }
    }

    /// The game's tickets `ids`, none done; Shuyi Crew's none.
    fn game(ids: &[&str]) -> SiblingTickets {
        SiblingTickets {
            game: known(ids, &[]),
            ..SiblingTickets::none()
        }
    }

    /// Shuyi Crew's tickets `all`, of which `done` are done; the game's none.
    fn crew(all: &[&str], done: &[&str]) -> SiblingTickets {
        SiblingTickets {
            crew: known(all, done),
            ..SiblingTickets::none()
        }
    }

    // -- filename --

    #[test]
    fn accepts_valid_filenames() {
        assert!(is_valid_ticket_filename("0106-branch-protection.md"));
        assert!(is_valid_ticket_filename("0001-a.md"));
        assert!(is_valid_ticket_filename("0001-a1-b2.md"));
    }

    #[test]
    fn rejects_bad_filenames() {
        assert!(!is_valid_ticket_filename("106-branch-protection.md")); // 3 digits
        assert!(!is_valid_ticket_filename("01006-branch-protection.md")); // 5 digits
        assert!(!is_valid_ticket_filename("0106_branch_protection.md")); // underscores
        assert!(!is_valid_ticket_filename("0106-Branch.md")); // uppercase
        assert!(!is_valid_ticket_filename("0106-.md")); // empty slug
        assert!(!is_valid_ticket_filename("0106-branch-protection.txt")); // wrong ext
        assert!(!is_valid_ticket_filename("readme.md"));
    }

    #[test]
    fn a_file_name_too_long_for_a_windows_checkout_is_flagged() {
        // `tickets/open/` is 13 characters, so a name of 138 is 151 in all.
        let long = format!("2106-{}.md", "x".repeat(130));
        let ticket = parse_ticket("p".to_string(), Folder::Open, &long, VALID_FRONTMATTER);
        assert!(
            ticket.errors.iter().any(|e| e.contains("over 150")),
            "{:?}",
            ticket.errors
        );
        let short = format!("2106-{}.md", "x".repeat(129));
        let ticket = parse_ticket("p".to_string(), Folder::Open, &short, VALID_FRONTMATTER);
        assert!(
            !ticket.errors.iter().any(|e| e.contains("over 150")),
            "{:?}",
            ticket.errors
        );
    }

    // -- frontmatter extraction --

    #[test]
    fn extracts_frontmatter_between_delimiters() {
        let content = "---\nid: \"1\"\nfoo: bar\n---\n\n# body\n";
        assert_eq!(
            extract_frontmatter(content),
            Some(("id: \"1\"\nfoo: bar", "\n# body\n"))
        );
    }

    #[test]
    fn missing_delimiters_returns_none() {
        assert_eq!(extract_frontmatter("# no frontmatter here\n"), None);
        assert_eq!(extract_frontmatter("id: \"1\"\n---\n"), None);
    }

    // -- full parse_ticket: required keys / values --

    const VALID_FRONTMATTER: &str = "\
---
id: \"2106\"
title: \"Test ticket\"
type: infra
milestone: MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: [\"2102\", \"game#1131\"]
nick_input: none
completed:
---

# body
";

    #[test]
    fn routes_by_exact_provider_pairs_and_rejects_ambiguous_or_mismatched_models() {
        for model in VALID_MODELS {
            let fm = VALID_FRONTMATTER.replace(
                "model: sonnet-5.6 / gpt-6.1-terra",
                &format!("model: {model}"),
            );
            let ticket = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
            assert!(ticket.errors.is_empty(), "{model}: {:?}", ticket.errors);
        }
        for model in [
            "mechanical",
            "implementation",
            "reasoning",
            "creative",
            "opus-5.6",
            "gpt-6.1-sol",
            "opus-5.6 / gpt-6.3-astra",
            "sonnet-5.6 / gpt-6.2-sol",
            "fable-5.2 / gpt-6.2-sol",
            "haiku-5.5 / gpt-6.1-terra",
            "unknown",
        ] {
            let fm = VALID_FRONTMATTER.replace(
                "model: sonnet-5.6 / gpt-6.1-terra",
                &format!("model: {model}"),
            );
            let ticket = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
            assert!(
                ticket.errors.iter().any(|e| e.contains("`model:")),
                "{model}: {:?}",
                ticket.errors
            );
        }
    }

    #[test]
    fn retired_pairs_pass_in_done_only() {
        for model in RETIRED_MODELS {
            let fm = VALID_FRONTMATTER.replace(
                "model: sonnet-5.6 / gpt-6.1-terra",
                &format!("model: {model}"),
            );
            let open = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
            assert!(
                open.errors.iter().any(|e| e.contains("`model:")),
                "{model} in open/: {:?}",
                open.errors
            );
            let done = parse_ticket("p".to_string(), Folder::Done, "2106-x.md", &fm);
            assert!(
                !done.errors.iter().any(|e| e.contains("`model:")),
                "{model} in done/: {:?}",
                done.errors
            );
        }
        // A current pair passes in done/ too.
        let done = parse_ticket(
            "p".to_string(),
            Folder::Done,
            "2106-x.md",
            VALID_FRONTMATTER,
        );
        assert!(
            !done.errors.iter().any(|e| e.contains("`model:")),
            "{:?}",
            done.errors
        );
    }

    #[test]
    fn accepts_well_formed_open_ticket() {
        let t = parse_ticket(
            "tickets/open/2106-x.md".to_string(),
            Folder::Open,
            "2106-x.md",
            VALID_FRONTMATTER,
        );
        assert!(t.errors.is_empty(), "unexpected errors: {:?}", t.errors);
        assert_eq!(t.fields.id.as_deref(), Some("2106"));
        assert_eq!(
            t.fields.blocked_by.as_deref(),
            Some(["2102".to_string(), "game#1131".to_string()].as_slice())
        );
    }

    #[test]
    fn accepts_crlf_line_endings() {
        let crlf = VALID_FRONTMATTER.replace('\n', "\r\n");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &crlf);
        assert!(t.errors.is_empty(), "unexpected errors: {:?}", t.errors);
    }

    #[test]
    fn flags_missing_required_key() {
        let fm = "---\nid: \"2106\"\ntitle: x\n---\n";
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("missing required key `type`"))
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("missing required key `blocked_by`"))
        );
    }

    #[test]
    fn flags_malformed_yaml() {
        let fm = "---\nid: \"2106\n---\n";
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", fm);
        assert!(t.errors.iter().any(|e| e.contains("not valid YAML")));
    }

    #[test]
    fn flags_bad_enum_value() {
        let fm = VALID_FRONTMATTER.replace("type: infra", "type: sidequest");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
        assert!(t.errors.iter().any(|e| e.contains("`type: sidequest`")));
    }

    #[test]
    fn accepts_each_type_of_this_repository() {
        for ty in ["feature", "infra", "decision", "bug", "research"] {
            let fm = VALID_FRONTMATTER.replace("type: infra", &format!("type: {ty}"));
            let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
            assert!(t.errors.is_empty(), "type {ty}: {:?}", t.errors);
        }
    }

    #[test]
    fn rejects_the_games_types_this_repository_dropped() {
        for ty in ["design-decision", "content", "tuning", "playtest"] {
            let fm = VALID_FRONTMATTER.replace("type: infra", &format!("type: {ty}"));
            let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
            assert!(
                t.errors
                    .iter()
                    .any(|e| e.contains(&format!("`type: {ty}`"))),
                "type {ty} was accepted"
            );
        }
    }

    #[test]
    fn flags_blocked_by_that_is_not_a_list() {
        let fm = VALID_FRONTMATTER.replace(
            "blocked_by: [\"2102\", \"game#1131\"]",
            "blocked_by: \"2102\"",
        );
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must be a list of ticket id strings"))
        );
    }

    #[test]
    fn flags_id_filename_mismatch() {
        let t = parse_ticket(
            "tickets/open/2107-x.md".to_string(),
            Folder::Open,
            "2107-x.md",
            VALID_FRONTMATTER,
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("does not match filename prefix"))
        );
    }

    #[test]
    fn open_ticket_cannot_be_status_done() {
        let fm = VALID_FRONTMATTER.replace("status: todo", "status: done");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must not have `status: done`"))
        );
    }

    #[test]
    fn done_ticket_requires_status_done_and_completed_date() {
        let fm = VALID_FRONTMATTER.replace("status: todo", "status: done");
        let t = parse_ticket("p".to_string(), Folder::Done, "2106-x.md", &fm);
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must have a `completed:` date"))
        );

        let fm_ok = fm.replace("completed:", "completed: 2026-09-25");
        let t_ok = parse_ticket("p".to_string(), Folder::Done, "2106-x.md", &fm_ok);
        assert!(
            t_ok.errors.is_empty(),
            "unexpected errors: {:?}",
            t_ok.errors
        );
    }

    #[test]
    fn done_ticket_wrong_status_is_flagged() {
        let t = parse_ticket(
            "p".to_string(),
            Folder::Done,
            "2106-x.md",
            VALID_FRONTMATTER, // status: todo
        );
        assert!(
            t.errors
                .iter()
                .any(|e| e.contains("must have `status: done`"))
        );
    }

    // -- parked tickets --

    fn parked(status: &str, body: &str) -> String {
        VALID_FRONTMATTER
            .replace("\"Test ticket\"", "\"Parked: test ticket\"")
            .replace("status: todo", &format!("status: {status}"))
            .replace("\n# body\n", body)
    }

    const PARKED_BODY: &str =
        "\n# 2106 — Test\n\n> **Parked** (Nick, 2026-10-17): later.\n\n## Context\n";

    #[test]
    fn accepts_a_parked_ticket_with_its_note() {
        let t = parse_ticket(
            "p".to_string(),
            Folder::Open,
            "2106-x.md",
            &parked("blocked", PARKED_BODY),
        );
        assert!(t.errors.is_empty(), "unexpected errors: {:?}", t.errors);
    }

    #[test]
    fn a_parked_ticket_must_be_blocked() {
        let t = parse_ticket(
            "p".to_string(),
            Folder::Open,
            "2106-x.md",
            &parked("todo", PARKED_BODY),
        );
        assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
        assert!(t.errors[0].contains("must have `status: blocked`, not `todo`"));
    }

    #[test]
    fn a_parked_ticket_needs_the_note_right_under_its_heading() {
        let missing = "\n# 2106 — Test\n\n## Context\n";
        let late = "\n# 2106 — Test\n\nSome text first.\n\n> **Parked**: later.\n";
        let no_heading = "\n> **Parked**: later.\n";
        for body in [missing, late, no_heading] {
            let t = parse_ticket(
                "p".to_string(),
                Folder::Open,
                "2106-x.md",
                &parked("blocked", body),
            );
            assert_eq!(t.errors.len(), 1, "body {body:?}: {:?}", t.errors);
            assert!(t.errors[0].contains("`> **Parked**` note right under"));
        }
    }

    #[test]
    fn a_ticket_not_parked_has_no_parked_rules() {
        let fm = VALID_FRONTMATTER.replace("status: todo", "status: blocked");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &fm);
        assert!(t.errors.is_empty(), "unexpected errors: {:?}", t.errors);
    }

    // -- cross-file checks --

    #[test]
    fn detects_duplicate_ids() {
        let tickets = vec![
            ticket("2100", Folder::Open, "todo", &[]),
            ticket("2100", Folder::Open, "todo", &[]),
        ];
        let errors = check_unique_ids(&tickets);
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("duplicate ticket id `2100`"));
    }

    #[test]
    fn detects_unknown_blocked_by() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["2099"])];
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &game(&[]), &moved::Moved::new());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("unknown ticket id `2099`"));
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    /// The engine's development may wait on Shuyi Crew (ADR-0214): a
    /// `crew#` blocker is checked against Shuyi Crew's tickets, as a `game#`
    /// one is against the game's.
    #[test]
    fn a_crew_ticket_shuyi_crew_has_is_a_blocker() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["crew#0002"])];
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &crew(&["0002"], &[]), &moved::Moved::new());
        assert!(errors.is_empty(), "{errors:?}");
        assert!(warnings.is_empty(), "{warnings:?}");

        let (errors, _) =
            check_blocked_by_exists(&tickets, &crew(&["0001"], &[]), &moved::Moved::new());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("unknown Shuyi Crew ticket `crew#0002`"),
            "{errors:?}"
        );

        for dep in ["crew#02", "crew#00021", "crew#"] {
            let tickets = vec![ticket("2100", Folder::Open, "todo", &[dep])];
            let (errors, _) =
                check_blocked_by_exists(&tickets, &crew(&["0002"], &[]), &moved::Moved::new());
            assert!(
                errors[0].contains("must be `crew#NNNN`"),
                "{dep}: {errors:?}"
            );
        }
    }

    /// Offline, a `crew#` blocker warns and isn't checked, as a `game#` one.
    #[test]
    fn warns_and_skips_when_shuyi_crew_is_unavailable() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["crew#0002"])];
        let siblings = SiblingTickets {
            crew: RepoTickets::Unavailable("no gh".to_string()),
            ..SiblingTickets::none()
        };
        let (errors, warnings) = check_blocked_by_exists(&tickets, &siblings, &moved::Moved::new());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(warnings[0].contains("`crew#0002` not checked: no gh"));
    }

    /// A `crew#` blocker is done only in Shuyi Crew's `tickets/done/`.
    #[test]
    fn a_crew_blocker_counts_as_done_only_in_shuyi_crews_done_folder() {
        let tickets = vec![ticket("2102", Folder::Open, "blocked", &["crew#0002"])];
        let errors = check_blocked_with_done_blockers(&tickets, &crew(&["0002"], &["0002"]));
        assert_eq!(errors.len(), 1, "{errors:?}");
        for open_or_unknown in [
            crew(&["0002"], &[]),
            // A game ticket of the same number, done, is another ticket.
            game_with_done(&["0002"]),
        ] {
            let errors = check_blocked_with_done_blockers(&tickets, &open_or_unknown);
            assert!(errors.is_empty(), "{errors:?}");
        }
    }

    /// Each sibling is read only when a `blocked_by` names it, from its own
    /// source.
    #[test]
    fn each_sibling_is_read_only_when_named() {
        let game_root = make_temp_tickets_dir("sibling-game");
        fs::write(game_root.join("tickets/done/1131-a.md"), "").unwrap();
        let crew_root = make_temp_tickets_dir("sibling-crew");
        fs::write(crew_root.join("tickets/done/0002-b.md"), "").unwrap();
        let sources = Sources::new(Some(&game_root), Some(&crew_root));

        let both = [ticket(
            "2100",
            Folder::Open,
            "todo",
            &["game#1131", "crew#0002"],
        )];
        let read = sibling_ticket_ids(&sources, &both);
        assert!(read.is_done("game#1131") && read.is_done("crew#0002"));
        assert!(!read.is_done("crew#1131") && !read.is_done("1131"));

        let nowhere = std::env::temp_dir().join("xtask-no-such-sibling-checkout");
        let no_crew = Sources::new(Some(&game_root), Some(&nowhere));
        let game_only = [ticket("2100", Folder::Open, "todo", &["game#1131"])];
        let read = sibling_ticket_ids(&no_crew, &game_only);
        assert!(read.is_done("game#1131"));
        assert_eq!(read.unread("crew#0002"), None, "Shuyi Crew wasn't named");
        let read = sibling_ticket_ids(&no_crew, &both);
        assert!(read.unread("crew#0002").is_some());
        let _ = fs::remove_dir_all(&game_root);
        let _ = fs::remove_dir_all(&crew_root);
    }

    /// A moved id in `blocked_by` is left to `moved::check_bare_ids`, which
    /// names the form to write, and a done ticket's is history.
    #[test]
    fn a_moved_blocker_is_not_an_unknown_id() {
        let moved = moved::parse(r#"{ "3701": "crew" }"#).unwrap();
        let tickets = vec![
            ticket("2100", Folder::Open, "todo", &["3701"]),
            ticket("2101", Folder::Done, "done", &["3701"]),
        ];
        let (errors, _) = check_blocked_by_exists(&tickets, &game(&[]), &moved);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn allows_blocked_by_that_exists() {
        let tickets = vec![
            ticket("2100", Folder::Done, "done", &[]),
            ticket("2101", Folder::Open, "todo", &["2100"]),
        ];
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &game(&[]), &moved::Moved::new());
        assert!(errors.is_empty(), "{errors:?}");
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn a_plain_id_is_never_looked_up_in_the_game() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["1131"])];
        let (errors, _) = check_blocked_by_exists(&tickets, &game(&["1131"]), &moved::Moved::new());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("unknown ticket id `1131`"));
    }

    #[test]
    fn allows_a_game_ticket_the_game_has() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["game#1131"])];
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &game(&["1131"]), &moved::Moved::new());
        assert!(errors.is_empty(), "{errors:?}");
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn detects_a_game_ticket_the_game_lacks() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["game#9999"])];
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &game(&["1131"]), &moved::Moved::new());
        assert_eq!(errors.len(), 1);
        assert!(errors[0].contains("unknown game ticket `game#9999`"));
        assert!(warnings.is_empty(), "{warnings:?}");
    }

    #[test]
    fn detects_a_malformed_game_id() {
        for dep in ["game#131", "game#11311", "game#abcd", "game#"] {
            let tickets = vec![ticket("2100", Folder::Open, "todo", &[dep])];
            let (errors, _) =
                check_blocked_by_exists(&tickets, &game(&["1131"]), &moved::Moved::new());
            assert_eq!(errors.len(), 1, "{dep}");
            assert!(errors[0].contains("must be `game#NNNN`"), "{dep}");
        }
    }

    #[test]
    fn warns_and_skips_when_the_game_is_unavailable() {
        let tickets = vec![ticket("2100", Folder::Open, "todo", &["game#9999"])];
        let unavailable = SiblingTickets {
            game: RepoTickets::Unavailable("no gh".to_string()),
            ..SiblingTickets::none()
        };
        let (errors, warnings) =
            check_blocked_by_exists(&tickets, &unavailable, &moved::Moved::new());
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(warnings.len(), 1);
        assert!(warnings[0].contains("`game#9999` not checked: no gh"));
    }

    #[test]
    fn game_ids_come_from_ticket_file_names_only() {
        let names = [
            "1131-the-code.md",
            "0903-x.md",
            "README.md",
            "TEMPLATE.md",
            "notes.txt",
        ]
        .map(str::to_string);
        let ids = ticket_ids_from_names(&names);
        let expected: HashSet<String> = ["1131", "0903"].map(str::to_string).into();
        assert_eq!(ids, expected);
    }

    #[test]
    fn game_ids_from_a_local_checkout() {
        let root = make_temp_tickets_dir("game-checkout");
        fs::write(root.join("tickets/open/1131-a.md"), "").unwrap();
        fs::write(root.join("tickets/done/0903-b.md"), "").unwrap();
        let RepoTickets::Known { all, done } =
            repo_ticket_ids(Sibling::Game, &RepoSource::Checkout(&root))
        else {
            panic!("the checkout was not read");
        };
        let expected: HashSet<String> = ["1131", "0903"].map(str::to_string).into();
        assert_eq!(all, expected);
        let expected: HashSet<String> = ["0903"].map(str::to_string).into();
        assert_eq!(done, expected);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn gh_listing_reads_one_name_per_line() {
        assert_eq!(
            gh_listing(
                Sibling::Game,
                "open",
                true,
                b"1131-a.md
README.md
",
                b""
            ),
            Ok(vec!["1131-a.md".to_string(), "README.md".to_string()])
        );
    }

    #[test]
    fn gh_listing_says_why_gh_failed() {
        let why = gh_listing(
            Sibling::Game,
            "done",
            false,
            b"1131-a.md
",
            b" HTTP 404
",
        )
        .unwrap_err();
        assert!(why.contains("tickets/done (HTTP 404)"), "{why}");
        assert!(why.contains("--game-repo"), "{why}");
        let why = gh_listing(Sibling::Crew, "done", false, b"", b"HTTP 404").unwrap_err();
        assert!(
            why.contains("ibasho-corp/shuyi-crew's tickets/done"),
            "{why}"
        );
        assert!(why.contains("--crew-repo"), "{why}");
    }

    #[test]
    fn a_missing_game_checkout_is_unavailable() {
        let root = std::env::temp_dir().join("xtask-no-such-game-checkout");
        assert!(matches!(
            repo_ticket_ids(Sibling::Game, &RepoSource::Checkout(&root)),
            RepoTickets::Unavailable(_)
        ));
    }

    // -- blocked with every blocker done --

    fn game_with_done(done: &[&str]) -> SiblingTickets {
        SiblingTickets {
            game: known(done, done),
            ..SiblingTickets::none()
        }
    }

    #[test]
    fn a_blocked_ticket_whose_blockers_are_all_done_fails_naming_them() {
        let tickets = vec![
            ticket("2100", Folder::Done, "done", &[]),
            ticket("2101", Folder::Done, "done", &[]),
            ticket("2102", Folder::Open, "blocked", &["2100", "2101"]),
        ];
        let errors = check_blocked_with_done_blockers(&tickets, &game(&[]));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("tickets/open/2102-x.md"), "{errors:?}");
        assert!(errors[0].contains("(2100, 2101)"), "{errors:?}");
        assert!(errors[0].contains("`status: todo`"), "{errors:?}");
    }

    #[test]
    fn a_blocked_ticket_with_one_blocker_open_passes() {
        let tickets = vec![
            ticket("2100", Folder::Done, "done", &[]),
            ticket("2101", Folder::Open, "todo", &[]),
            ticket("2102", Folder::Open, "blocked", &["2100", "2101"]),
        ];
        let errors = check_blocked_with_done_blockers(&tickets, &game(&[]));
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn parked_unblocked_or_blockerless_tickets_pass() {
        let mut parked = ticket("2102", Folder::Open, "blocked", &["2100"]);
        parked.fields.parked = true;
        let tickets = vec![
            ticket("2100", Folder::Done, "done", &[]),
            parked,
            ticket("2103", Folder::Open, "todo", &["2100"]),
            ticket("2104", Folder::Open, "blocked", &[]),
        ];
        let errors = check_blocked_with_done_blockers(&tickets, &game(&[]));
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn a_game_blocker_counts_as_done_only_in_the_games_done_folder() {
        let tickets = vec![ticket("2102", Folder::Open, "blocked", &["game#1245"])];
        let errors = check_blocked_with_done_blockers(&tickets, &game_with_done(&["1245"]));
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(errors[0].contains("game#1245"), "{errors:?}");
        for open_or_unknown in [
            game(&["1245"]),
            SiblingTickets {
                game: RepoTickets::Unavailable("no gh".to_string()),
                ..SiblingTickets::none()
            },
        ] {
            let errors = check_blocked_with_done_blockers(&tickets, &open_or_unknown);
            assert!(errors.is_empty(), "{errors:?}");
        }
    }

    // -- decision ids (ticket 3917) --

    #[test]
    fn a_decision_id_the_decisions_hold_passes_and_an_unknown_one_fails() {
        let mut t = ticket("2106", Folder::Open, "todo", &[]);
        t.fields.body = "# 2106 — X\n\nPer `D-2026-10-14.2` and D-2026-10-14.9.\n\nNot an id: \
                         CD-2026-10-14.2, D-2026-10-14, D-YYYY-MM-DD.N.\n"
            .to_owned();
        t.fields.body_line = 7;
        let known: BTreeSet<String> = ["D-2026-10-14.2".to_owned()].into();
        let errors = check_decision_ids(std::slice::from_ref(&t), &known);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("tickets/open/2106-x.md:9: names D-2026-10-14.9"),
            "{errors:?}"
        );
        let both: BTreeSet<String> = ["D-2026-10-14.2", "D-2026-10-14.9"]
            .map(str::to_owned)
            .into();
        assert_eq!(check_decision_ids(&[t], &both), Vec::<String>::new());
    }

    // -- follow-ups promised in prose --

    /// A done ticket whose body is a heading, a Scope section and `notes`
    /// as its completion notes, which start on line 9.
    fn done_with_notes(notes: &str) -> Ticket {
        let mut t = ticket("2106", Folder::Done, "done", &[]);
        t.fields.body =
            format!("# 2106 — X\n\n## Scope\n\nLater, for now.\n\n## Completion notes\n\n{notes}");
        t.fields.body_line = 1;
        t
    }

    fn follow_ups(notes: &str) -> Vec<String> {
        let known: HashSet<&str> = ["2061", "2106"].into();
        check_prose_follow_ups(&done_with_notes(notes), &known)
    }

    #[test]
    fn a_promise_with_no_ticket_warns_naming_the_line() {
        let warnings = follow_ups("Done.\n\nThe crash is worth a ticket if it comes back.\n");
        assert_eq!(warnings.len(), 1, "{warnings:?}");
        assert!(
            warnings[0].starts_with("tickets/done/2106-x.md:11: \"worth a ticket\""),
            "{warnings:?}"
        );
    }

    #[test]
    fn each_phrase_warns_in_any_case() {
        for phrase in [
            "worth a ticket",
            "For now",
            "a follow-up",
            "follow-ups",
            "LATER",
            "not yet",
            "out of scope",
            "TODO",
        ] {
            assert_eq!(follow_ups(&format!("- {phrase}\n")).len(), 1, "{phrase}");
        }
    }

    #[test]
    fn a_ticket_id_or_no_ticket_silences_it() {
        for notes in [
            "The crash is worth a ticket if it comes back, now 2061.\n",
            "- The crash, for now: game#1245 does it.\n",
            "No ticket: the crash was the runner's, and it is gone.\n",
            "- No ticket: rare enough to leave for now.\n",
            "1. No ticket: never seen again, so not yet worth one.\n",
            "Follow-ups: none.\n",
        ] {
            assert!(follow_ups(notes).is_empty(), "{notes}");
        }
    }

    #[test]
    fn an_empty_no_ticket_or_an_unknown_id_still_warns() {
        for notes in [
            "Later, perhaps. No ticket: it may never come back.\n",
            "No ticket:\n- later\n",
            "Measured on 2026-11-08; the rest later.\n",
        ] {
            assert_eq!(follow_ups(notes).len(), 1, "{notes}");
        }
    }

    #[test]
    fn a_bullet_reads_its_indented_lines_but_a_paragraph_line_stands_alone() {
        let bullet = "- The flaky test is worth a ticket if it comes\n  back: 2061.\n";
        let warnings = follow_ups(bullet);
        assert!(warnings.is_empty(), "{warnings:?}");
        let paragraph = "The flaky test is worth a ticket if it comes\nback: 2061.\n";
        assert_eq!(follow_ups(paragraph).len(), 1);
        let next_bullet = "- The flaky test is for now\n- left, 2061.\n";
        assert_eq!(follow_ups(next_bullet).len(), 1);
    }

    #[test]
    fn whole_words_outside_code_only() {
        for notes in [
            "Collateral, translated, todos.\n",
            "The lint looks for `for now` and `later`.\n",
            "```yaml\nlater: for now\n```\n",
        ] {
            assert!(follow_ups(notes).is_empty(), "{notes}");
        }
    }

    // -- the game's adopter --

    fn adopter(body: &str) -> Option<String> {
        let mut t = ticket("2106", Folder::Done, "done", &[]);
        t.fields.body = body.to_string();
        check_game_adopter(&t)
    }

    #[test]
    fn a_ticket_naming_a_game_ticket_needs_its_adopter() {
        let body = "# X\n\nThe game asked (game#1245).\n\n## Completion notes\n\nDone.\n";
        let error = adopter(body).expect("no Game: line");
        assert!(error.contains("`Game:` line"), "{error}");
        for game in [
            "Game: ibasho-corp/visions-of-shuyi#88 moves the pin.",
            "- Game: https://github.com/ibasho-corp/visions-of-shuyi/pull/88",
            "Game: game#1252 moves the pin.",
            "Game: nothing to adopt, the game never calls it.",
            "Game: nothing to adopt — the lint is the engine's own.",
        ] {
            assert_eq!(adopter(&format!("{body}\n{game}\n")), None, "{game}");
        }
        for not_enough in [
            "Game: nothing to adopt",
            "Game: the game will pick it up.",
            "Game: ibasho-corp/visions-of-shuyi#N",
            "Game: crew#3701 adopts it.",
        ] {
            assert!(adopter(&format!("{body}\n{not_enough}\n")).is_some());
        }
        let elsewhere = "# X\n\nGame: game#1252\n\ngame#1245\n\n## Completion notes\n\nDone.\n";
        assert!(adopter(elsewhere).is_some());
    }

    #[test]
    fn a_ticket_naming_no_game_ticket_needs_no_adopter() {
        assert_eq!(
            adopter("# X\n\nThe game's 1245.\n\n## Completion notes\n"),
            None
        );
        // A Shuyi Crew ticket is not the game's (ADR-0210).
        assert_eq!(
            adopter("# X\n\n## Completion notes\n\nFollow-ups: crew#3701\n"),
            None
        );
    }

    // -- the Follow-ups: line --

    fn follow_ups_line(notes: &str) -> Option<String> {
        let known: HashSet<&str> = ["2061", "2106"].into();
        check_follow_ups_line(&done_with_notes(notes), &known)
    }

    #[test]
    fn a_done_ticket_needs_a_follow_ups_line_even_when_none_follow() {
        let error = follow_ups_line("Done.\n").expect("no Follow-ups: line");
        assert!(error.contains("`Follow-ups:` line"), "{error}");
        for notes in [
            "Done.\n\nFollow-ups: none.\n",
            "Follow-ups: None\n",
            "- Follow-ups: none, the lint covers it all.\n",
            "Follow-ups: 2061.\n",
            "Follow-ups: game#1252 moves the pin.\n",
        ] {
            assert_eq!(follow_ups_line(notes), None, "{notes}");
        }
        for not_enough in [
            "Follow-ups:\n",
            "Follow-ups: nonetheless later.\n",
            "Follow-ups: a ticket for the crash.\n",
            "Follow-ups: 9999.\n",
            "Follow-up: none.\n",
            "No follow-ups.\n",
        ] {
            assert!(follow_ups_line(not_enough).is_some(), "{not_enough}");
        }
    }

    #[test]
    fn a_follow_ups_line_outside_the_notes_does_not_count() {
        let mut t = ticket("2106", Folder::Done, "done", &[]);
        t.fields.body = "# X\n\nFollow-ups: none.\n\n## Completion notes\n\nDone.\n".to_string();
        assert!(check_follow_ups_line(&t, &HashSet::new()).is_some());
    }

    /// Where git can't read the diff (no repository here), the checks that
    /// read no file still run (ticket 3772).
    #[test]
    fn a_work_prs_missing_ticket_fails_without_a_diff() {
        let root = make_temp_tickets_dir("run-pr-no-diff");
        let pr = Pr {
            branch: "claude/x-1a2b",
            title: Some("[9999] X"),
        };
        let report = run(&root, Some(pr), None, &Sources::at(&root));
        assert!(
            report
                .errors
                .iter()
                .any(|e| e.contains("no ticket with that id exists")),
            "{:?}",
            report.errors
        );
    }

    #[test]
    fn run_checks_the_prs_done_ticket_only() {
        let root = make_temp_tickets_dir("run-pr-ticket");
        let done = VALID_FRONTMATTER
            .replace("blocked_by: [\"2102\", \"game#1131\"]", "blocked_by: []")
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-11-11")
            + "\nFor game#1245.\n\n## Completion notes\n\nThe rest later.\n\nFollow-ups: none.\n";
        fs::write(root.join("tickets/done/2106-x.md"), &done).unwrap();
        fs::write(
            root.join("tickets/done/2107-y.md"),
            done.replace("2106", "2107"),
        )
        .unwrap();
        let pr = Pr {
            branch: "claude/x-1a2b",
            title: Some("[2106] X"),
        };
        let report = run(&root, Some(pr), None, &Sources::at(&root));
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        assert!(
            report.errors[0].contains("2106-x.md"),
            "{:?}",
            report.errors
        );
        assert_eq!(report.warnings.len(), 1, "{:?}", report.warnings);
        assert!(
            report.warnings[0].contains("2106-x.md:20:"),
            "{:?}",
            report.warnings
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// A work-in-progress push skips the not-done check of its open ticket,
    /// and nothing else (ticket 3741).
    #[test]
    fn work_in_progress_skips_only_the_open_tickets_not_done_check() {
        let root = make_temp_tickets_dir("wip");
        fs::write(root.join("tickets/open/2106-x.md"), VALID_FRONTMATTER).unwrap();
        let other = "tickets/open/2106-x.md: something else".to_owned();
        let report = || Report {
            errors: vec![pr::not_done("2106"), other.clone()],
            warnings: Vec::new(),
        };
        let mut wip = report();
        work_in_progress(&root, "t2106-x", &mut wip);
        assert_eq!(wip.errors, std::slice::from_ref(&other));
        assert!(wip.warnings[0].contains("--wip"), "{:?}", wip.warnings);
        // Another ticket's branch, or a ticket not in open/, keeps the error.
        for branch in ["t2107-y", "claude/x-1a2b"] {
            let mut kept = report();
            work_in_progress(&root, branch, &mut kept);
            assert_eq!(kept.errors.len(), 2, "{branch}");
        }
        let _ = fs::remove_dir_all(&root);
    }

    // -- the branch --

    #[test]
    fn ticket_id_from_branch_parses_prefix() {
        assert_eq!(ticket_id_from_branch("t2304-pathfinding"), Some("2304"));
        assert_eq!(ticket_id_from_branch("t304-pathfinding"), None);
        assert_eq!(ticket_id_from_branch("main"), None);
        assert_eq!(ticket_id_from_branch("t2304"), None);
    }

    // -- Breaking: lines --

    #[test]
    fn breaking_lines_reads_the_completion_notes_with_or_without_a_marker() {
        let body = "# 2100 — A\n\n## Scope\n\nBreaking: shuyi-ui: not here\n\n\
                    ## Completion notes\n\nDone.\n\n\
                    Breaking: shuyi-core: `Grid::new`: pass the size.\n\
                    - Breaking: shuyi-ui, shuyi-app: `Frame`: build it with `Frame::new`.\n\
                    Not Breaking: this one.\n";
        assert_eq!(
            breaking_lines(body),
            vec![
                "Breaking: shuyi-core: `Grid::new`: pass the size.",
                "Breaking: shuyi-ui, shuyi-app: `Frame`: build it with `Frame::new`.",
            ]
        );
    }

    #[test]
    fn behaviour_lines_read_the_completion_notes_and_not_the_breaking_lines() {
        let body = "# 2100 — A\n\n## Scope\n\nBehaviour: shuyi-ui: not here\n\n\
                    ## Completion notes\n\n\
                    Breaking: shuyi-core: `Grid::new`: pass the size.\n\
                    - Behaviour: shuyi-assets: a `.dlg` line may hold any printable text.\r\n\
                    Not Behaviour: this one.\n";
        assert_eq!(
            behaviour_lines(body),
            vec!["Behaviour: shuyi-assets: a `.dlg` line may hold any printable text."]
        );
        assert_eq!(
            breaking_lines(body),
            vec!["Breaking: shuyi-core: `Grid::new`: pass the size."]
        );
    }

    #[test]
    fn security_lines_read_the_completion_notes_only() {
        let body = "# 3600 — A\r\n\r\n## Scope\r\n\r\nSecurity: shuyi-ui: not here\r\n\r\n\
                    ## Completion notes\r\n\r\n\
                    Breaking: shuyi-core: `Grid::new`: pass the size.\r\n\
                    Behaviour: shuyi-assets: a short pack is refused.\r\n\
                    Security: shuyi-assets: a pack index no longer reads past its end (GHSA-aaaa-bbbb-cccc)\r\n\
                    - Security: shuyi-script, shuyi: a script no longer opens a file (GHSA-dddd-eeee-ffff)\r\n\
                    Not Security: this one.\r\n\r\n\
                    ## Later\r\n\r\nSecurity: shuyi-net: nor here\r\n";
        assert_eq!(
            security_lines(body),
            vec![
                "Security: shuyi-assets: a pack index no longer reads past its end (GHSA-aaaa-bbbb-cccc)",
                "Security: shuyi-script, shuyi: a script no longer opens a file (GHSA-dddd-eeee-ffff)",
            ]
        );
        assert_eq!(behaviour_lines(body).len(), 1);
        assert_eq!(breaking_lines(body).len(), 1);
        assert_eq!(
            security_lines("## Scope\n\nSecurity: shuyi-core: `f`.\n"),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn breaking_lines_reads_crlf_line_endings() {
        let body = "## Completion notes\r\n\r\n- Breaking: shuyi-core: `f`: call `g`.\r\n";
        assert_eq!(
            breaking_lines(body),
            vec!["Breaking: shuyi-core: `f`: call `g`."]
        );
    }

    #[test]
    fn breaking_lines_stop_at_the_next_section() {
        let body = "## Completion notes\n\nBreaking: shuyi-core: `f`: call `g`.\n\n\
                    ## Later\n\nBreaking: shuyi-ui: `h`: gone.\n";
        assert_eq!(
            breaking_lines(body),
            vec!["Breaking: shuyi-core: `f`: call `g`."]
        );
    }

    #[test]
    fn a_marked_line_is_read_to_its_end() {
        let whole = "Behaviour: shuyi-ui: the label reads `Paused`, in 2026. Then it is gone.";
        let wrapped =
            "- Behaviour: shuyi-ui: the label reads\n  `Paused`, in\n  2026. Then\n  it is gone.";
        for after in [
            "",
            "\n",
            "\n\nMore of the notes.",
            "\n- An item.",
            "\n  * An item in it.",
            "\n+ An item.",
            "\n1. An item.",
            "\n```migration\nsince: 0.2.0\n```",
            "\n~~~\ncode\n~~~",
            "\n### A heading\nMore.",
            "\n## Later\nMore.",
            "\nBook: none, a label.",
            "\n- Book: none, a label.",
            "\nNo break: nothing public.",
            "\nNo break.",
            "\n**Tests:** two.",
            "\nSound parity:\nnone.",
        ] {
            let body = format!("## Completion notes\n\nDone.\n\n{wrapped}{after}");
            assert_eq!(behaviour_lines(&body), [whole], "{after:?}");
            let crlf = body.replace('\n', "\r\n");
            assert_eq!(behaviour_lines(&crlf), [whole], "{after:?}");
        }
        // What only looks like an end goes on.
        for on in [
            "*Options* reads it.",
            "#123 did it.",
            "-1 is refused.",
            "`a`: a name.",
            "says: no.",
            "The four words here: none.",
            "Path::new is called.",
        ] {
            let body = format!("## Completion notes\n\nBreaking: shuyi-ui: `f`:\n{on}\n");
            assert_eq!(
                breaking_lines(&body),
                [format!("Breaking: shuyi-ui: `f`: {on}")]
            );
        }
    }

    #[test]
    fn a_done_tickets_wrapped_line_is_read_to_its_full_stop() {
        let notes = include_str!("../../../tickets/done/2429-games-that-take-no-controller.md");
        assert_eq!(
            behaviour_lines(notes),
            [
                "Behaviour: shuyi: `action_set!`'s compile error for a word that is no flag of an \
                 action now lists `optional` and `optional repeat` beside `repeat`."
            ]
        );
    }

    #[test]
    fn breaking_lines_are_none_without_completion_notes() {
        assert_eq!(
            breaking_lines("## Scope\n\nBreaking: shuyi-core: `f`: call `g`.\n"),
            Vec::<&str>::new()
        );
    }

    #[test]
    fn a_marks_lines_are_read_from_the_completion_notes_only() {
        let body = "## Scope\n\nBook: not here\n\n## Completion notes\n\n\
                    - Book: none, a helper the tests call made public.\n\
                    Breaking: shuyi-core: `f`: call `g`.\n";
        assert_eq!(
            notes_lines(body, "Book:"),
            vec!["Book: none, a helper the tests call made public."]
        );
        assert_eq!(
            breaking_lines(body),
            vec!["Breaking: shuyi-core: `f`: call `g`."]
        );
    }

    #[test]
    fn a_line_says_none_by_its_first_word_alone() {
        for rest in [
            "none",
            "none.",
            "None (why)",
            "NONE, why",
            "none; why",
            "none: why",
            "none; shuyi-core: `f`",
        ] {
            assert!(
                says_none(&format!("Breaking: {rest}"), "Breaking:"),
                "{rest}"
            );
        }
        for rest in [
            "nonempty: `f`: call `g`.",
            "none_of: `f`: call `g`.",
            "none-such: `f`: call `g`.",
            "shuyi-core: none of it is left.",
            "",
        ] {
            assert!(
                !says_none(&format!("Breaking: {rest}"), "Breaking:"),
                "{rest}"
            );
        }
    }

    #[test]
    fn a_none_line_is_no_line_of_any_of_the_three_marks() {
        type Reader = fn(&str) -> Vec<String>;
        let readers: [(&str, Reader); 3] = [
            ("Breaking:", breaking_lines),
            ("Behaviour:", behaviour_lines),
            ("Security:", security_lines),
        ];
        for (mark, lines) in readers {
            let body = format!(
                "## Completion notes\n\n{mark} none.\n- {mark} none: why\n\
                 {mark} None (why)\n{mark} shuyi-core: `f`: call `g`.\n"
            );
            assert_eq!(lines(&body), [format!("{mark} shuyi-core: `f`: call `g`.")]);
        }
        // Another mark's "none" is an answer, and is read.
        let body = "## Completion notes\n\nBook: none, a test.\n";
        assert_eq!(notes_lines(body, "Book:"), ["Book: none, a test."]);
    }

    // -- clauses about other tickets --

    /// The ids of each clause `find_clauses` finds in `body`.
    fn clause_ids(body: &str) -> Vec<Vec<String>> {
        find_clauses(body, 1).into_iter().map(|c| c.ids).collect()
    }

    fn ids(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn finds_each_form_in_any_case() {
        for (body, text) in [
            ("Either order with 2204: fine.", "either order with 2204"),
            (
                "EITHER ORDER WORKS WITH 2204.",
                "either order works with 2204",
            ),
            ("Then, if 2204 is done, use it.", "if 2204 is done"),
            ("If 2204 IS DONE use it.", "if 2204 is done"),
            ("if 2204 are done", "if 2204 are done"),
            ("When 2204 is done, use it.", "when 2204 is done"),
            ("the book (2204, if done).", "2204, if done"),
            ("The book (2204, IF DONE).", "2204, if done"),
            ("Its example waits for 2204.", "waits for 2204"),
            ("They Wait For 2204: x", "wait for 2204"),
            ("If 2204 has landed, x.", "if 2204 has landed"),
            ("If 2204 hasn't landed, x.", "if 2204 hasn't landed"),
            ("If 2204 hasn’t landed, x.", "if 2204 hasn't landed"),
            ("if 2204 haven't landed", "if 2204 haven't landed"),
            ("if 2204 isn't done", "if 2204 isn't done"),
            ("if 2204 is not done", "if 2204 is not done"),
            ("if 2204 aren't done", "if 2204 aren't done"),
            ("if 2204 are not done", "if 2204 are not done"),
            ("Once 2204 lands, x.", "once 2204 lands"),
            ("once 2204 land", "once 2204 land"),
            ("once 2204 is done", "once 2204 is done"),
            ("once 2204 are done", "once 2204 are done"),
            ("once 2204 has landed", "once 2204 has landed"),
            ("once 2204 have landed", "once 2204 have landed"),
            ("until 2204 exists", "until 2204 exists"),
            ("until 2204 exist", "until 2204 exist"),
            ("until 2204 lands", "until 2204 lands"),
            ("until 2204 is done", "until 2204 is done"),
            (
                "Then 2204's float ban covers it if it is done.",
                "2204's float ban covers it if it is done",
            ),
            (
                "Then 2204 covers it, if it is not done.",
                "2204 covers it, if it is not done",
            ),
            (
                "Then 2204 covers it, if it has landed.",
                "2204 covers it, if it has landed",
            ),
        ] {
            let found = find_clauses(body, 1);
            assert_eq!(found.len(), 1, "{body}: {found:?}");
            assert_eq!(found[0].text, text, "{body}");
            assert_eq!(found[0].ids, ids(&["2204"]), "{body}");
        }
    }

    #[test]
    fn reads_ids_joined_by_commas_and_or() {
        assert_eq!(
            clause_ids("if 2001, 2002 and 2003 are done"),
            vec![ids(&["2001", "2002", "2003"])]
        );
        assert_eq!(
            clause_ids("either order with 2001 or 2002."),
            vec![ids(&["2001", "2002"])]
        );
        assert_eq!(
            clause_ids("Either order with 2001, 2002, and 2003: x"),
            vec![ids(&["2001", "2002", "2003"])]
        );
        let found = find_clauses("if 2001, 2002 and 2003 are done", 1);
        assert_eq!(found[0].text, "if 2001, 2002 and 2003 are done");
    }

    #[test]
    fn ids_stop_where_no_id_follows() {
        assert_eq!(
            clause_ids("either order with 2001 and the rest."),
            vec![ids(&["2001"])]
        );
        assert_eq!(
            clause_ids("either order with 2001, then x"),
            vec![ids(&["2001"])]
        );
        let found = find_clauses("either order with 2001 and the rest", 1);
        assert_eq!(found[0].text, "either order with 2001");
        assert_eq!(
            clause_ids("either order with 2001 and and 2002"),
            vec![ids(&["2001"])]
        );
        assert_eq!(
            clause_ids("either order with 2001 2002"),
            vec![ids(&["2001"])]
        );
        assert_eq!(
            clause_ids("either order with 2001 the 2002"),
            vec![ids(&["2001"])]
        );
        let left = clause_ids("either order with and 2001");
        assert!(left.is_empty(), "{left:?}");
        let left = clause_ids("if 2001 2002 is done");
        assert!(left.is_empty(), "{left:?}");
        let left = clause_ids("if 2001 then is done");
        assert!(left.is_empty(), "{left:?}");
    }

    #[test]
    fn the_new_forms_read_several_ids() {
        assert_eq!(
            clause_ids("if 2204 and 2205 have landed"),
            vec![ids(&["2204", "2205"])]
        );
        assert_eq!(
            clause_ids("once 2204, 2205 are done"),
            vec![ids(&["2204", "2205"])]
        );
    }

    #[test]
    fn the_nearest_id_before_if_it_is_the_one() {
        let found = find_clauses("2001 is old. 2002's x and 2003's y, if it is done.", 1);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].ids, ids(&["2003"]));
    }

    #[test]
    fn needs_the_whole_form() {
        for body in [
            "once upon a time",
            "once 2204",
            "once 2204 is ready",
            "until 22044 exists",
            "until 2204",
            "until 2204 ends",
            "if it is done",
            "2204. If it is done",
            "2204 is old. It is fine if it is done",
            "2204's x, if it is ready",
            "if 2204 has",
            "if 2204 is not",
            "when 2204 has landed",
            "if 2204 is",
            "if 2204 is ready",
            "if 2204 were done",
            "when 2204 are done",
            "when 2204",
            "if done",
            "if 22044 is done",
            "if two is done",
            "either order",
            "either order with",
            "either way with 2204",
            "either order about 2204",
            "either order works for 2204",
            "2204 if done",
            "2204, if",
            "2204, when done",
            "2204, if ready",
            "abcd, if done",
            "then 2204 is done",
            "2204",
            "waits for the 2204",
            "waiting for 2204",
            "waits 2204",
            "wait on 2204",
            "waits for 22044",
            "waits for",
        ] {
            assert!(find_clauses(body, 1).is_empty(), "{body}");
        }
    }

    #[test]
    fn reads_ids_after_waits_for_as_after_either_order() {
        assert_eq!(
            clause_ids("waits for 1140, 2529 and 1145: x"),
            vec![ids(&["1140", "2529", "1145"])]
        );
    }

    #[test]
    fn a_clause_may_run_across_lines_and_emphasis() {
        let body = "Intro.\n- **Either order\nwith 2204:** text.\n";
        let found = find_clauses(body, 10);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].line, 11);
        assert_eq!(found[0].ids, ids(&["2204"]));
        assert_eq!(clause_ids("If `2204`\nis _done_, x"), vec![ids(&["2204"])]);
        assert_eq!(clause_ids("(**2204**), if done"), vec![ids(&["2204"])]);
    }

    #[test]
    fn skips_fenced_code_blocks() {
        let body =
            "```text\nif 2204 is done\n```\n  ```\nif 2205 is done\n  ```\nif 2206 is done\n";
        let found = find_clauses(body, 1);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].ids, ids(&["2206"]));
        assert_eq!(found[0].line, 7);
    }

    #[test]
    fn counts_the_frontmatter_in_the_line() {
        let content = VALID_FRONTMATTER.replace("# body", "# body\n\nif 2204 is done");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &content);
        assert_eq!(t.clauses.len(), 1);
        assert_eq!(t.clauses[0].line, 16);
        let crlf = content.replace('\n', "\r\n");
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &crlf);
        assert_eq!(t.clauses[0].line, 16);
    }

    #[test]
    fn a_done_ticket_has_no_clauses() {
        let content = VALID_FRONTMATTER.replace("# body", "if 2204 is done");
        let t = parse_ticket("p".to_string(), Folder::Done, "2106-x.md", &content);
        assert!(t.clauses.is_empty(), "{:?}", t.clauses);
    }

    fn with_clauses(id: &str, folder: Folder, body: &str) -> Ticket {
        Ticket {
            clauses: find_clauses(body, 1),
            ..ticket(id, folder, "todo", &[])
        }
    }

    #[test]
    fn warns_on_done_ids_only() {
        let tickets = vec![
            ticket("2001", Folder::Done, "done", &[]),
            ticket("2002", Folder::Open, "todo", &[]),
            ticket("2003", Folder::Done, "done", &[]),
            with_clauses(
                "2100",
                Folder::Open,
                "x\nif 2001, 2002 and 2003 are done, y; 2003 is old. 2002, if done",
            ),
        ];
        let warnings = check_clauses(&tickets, &[]);
        assert_eq!(
            warnings,
            vec![
                "tickets/open/2100-x.md:2: \"if 2001, 2002 and 2003 are done\": 2001 is done, \
                 so settle the clause (work-ticket §5)",
                "tickets/open/2100-x.md:2: \"if 2001, 2002 and 2003 are done\": 2003 is done, \
                 so settle the clause (work-ticket §5)",
            ]
        );
    }

    #[test]
    fn warns_once_per_file_line_and_id() {
        let tickets = vec![
            ticket("2001", Folder::Done, "done", &[]),
            with_clauses(
                "2100",
                Folder::Open,
                "if 2001 is done (2001, if done)\nif 2001 is done",
            ),
            with_clauses("2101", Folder::Open, "if 2001 is done"),
        ];
        let warnings = check_clauses(&tickets, &[]);
        assert_eq!(warnings.len(), 3, "{warnings:#?}");
        assert!(warnings[0].starts_with("tickets/open/2100-x.md:1: "));
        assert!(warnings[1].starts_with("tickets/open/2100-x.md:2: "));
        assert!(warnings[2].starts_with("tickets/open/2101-x.md:1: "));
    }

    #[test]
    fn run_warns_on_a_stale_clause_without_failing() {
        let root = make_temp_tickets_dir("run-stale-clause");
        let open = VALID_FRONTMATTER
            .replace("\"2102\", \"game#1131\"", "")
            .replace(
                "# body",
                "# body\n\nIf 2102 is done, x.\n\n```\nif 2102 is done\n```",
            );
        fs::write(root.join("tickets/open/2106-x.md"), open).unwrap();
        let done = VALID_FRONTMATTER
            .replace("2106", "2102")
            .replace("\"2102\", \"game#1131\"", "")
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-10-21")
            .replace("# body", "if 2106 is done");
        fs::write(root.join("tickets/done/2102-x.md"), done).unwrap();

        let report = run(&root, None, None, &Sources::at(&root));
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(
            report.warnings,
            vec![
                "tickets/open/2106-x.md:16: \"if 2102 is done\": 2102 is done, so settle the \
                 clause (work-ticket §5)"
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    // -- the docs --

    #[test]
    fn a_doc_clause_and_a_table_promise_warn_when_done() {
        let content = "x
| a | nothing yet (ticket 2001 adds `docs.rs`) |
ticket 2001 adds y
                       Once 2002 lands, z.
";
        let found = find_doc_clauses(content);
        let lines: Vec<_> = found.iter().map(|c| (c.line, c.ids.clone())).collect();
        assert_eq!(lines, vec![(2, ids(&["2001"])), (4, ids(&["2002"]))]);
        let docs = vec![Doc {
            display_path: "docs/README.md".to_string(),
            clauses: found,
        }];
        let tickets = vec![ticket("2001", Folder::Done, "done", &[])];
        let warnings = check_clauses(&tickets, &docs);
        assert_eq!(
            warnings,
            vec![
                "docs/README.md:2: \"ticket 2001 adds\": 2001 is done, so settle the clause (work-ticket §5)"
            ]
        );
    }

    #[test]
    fn run_reads_the_docs_except_adrs_and_the_roadmap() {
        let root = make_temp_tickets_dir("run-docs");
        fs::create_dir_all(root.join("docs/adr")).unwrap();
        let done = VALID_FRONTMATTER
            .replace("2106", "2102")
            .replace("\"2102\", \"game#1131\"", "")
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-10-21");
        fs::write(root.join("tickets/done/2102-x.md"), done).unwrap();
        let clause = "If 2102 has landed, x.
";
        fs::write(root.join("docs/README.md"), clause).unwrap();
        fs::write(root.join("docs/adr/0001-x.md"), clause).unwrap();
        fs::write(root.join("docs/ROADMAP.md"), clause).unwrap();
        let report = run(&root, None, None, &Sources::at(&root));
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        assert_eq!(
            report.warnings,
            vec![
                "docs/README.md:1: \"if 2102 has landed\": 2102 is done, so settle the clause (work-ticket §5)"
            ]
        );
        let _ = fs::remove_dir_all(&root);
    }

    // -- a done ticket's boxes --

    #[test]
    fn parse_fails_a_done_ticket_with_an_unticked_box_only() {
        let done = VALID_FRONTMATTER
            .replace("status: todo", "status: done")
            .replace("completed:", "completed: 2026-10-21");
        let open_box = done.replace(
            "# body",
            "## Acceptance criteria

- [ ] a",
        );
        let t = parse_ticket("p".to_string(), Folder::Done, "2106-x.md", &open_box);
        assert_eq!(t.errors.len(), 1, "{:?}", t.errors);
        let t = parse_ticket("p".to_string(), Folder::Open, "2106-x.md", &open_box);
        assert!(
            t.errors.iter().all(|e| !e.contains("acceptance")),
            "{:?}",
            t.errors
        );
    }

    // -- clauses written on both sides --

    #[test]
    fn named_ids_are_words_of_four_digits() {
        let body = "Builds on 1134's skills, 2204, (2205) and 2206-2207; 2208–2209.\n\
                    Not ADR-0005, game#1131, SH0001, v2210, 22111, 2212s or 2213_x.";
        let expected: HashSet<String> = ["1134", "2204", "2205", "2206", "2208", "2209"]
            .map(str::to_string)
            .into();
        assert_eq!(named_ids(body), expected);
        assert_eq!(named_ids("2204"), ["2204".to_string()].into());
        assert!(named_ids("").is_empty());
    }

    fn naming(id: &str, folder: Folder, blocked_by: &[&str], body: &str) -> Ticket {
        Ticket {
            clauses: if folder == Folder::Open {
                find_clauses(body, 1)
            } else {
                Vec::new()
            },
            names: named_ids(body),
            ..ticket(id, folder, "todo", blocked_by)
        }
    }

    #[test]
    fn fails_a_clause_the_other_open_ticket_never_names_back() {
        let tickets = vec![
            naming(
                "2100",
                Folder::Open,
                &[],
                "x\nIts example waits for 2101 and 2102.",
            ),
            naming("2101", Folder::Open, &[], "Particles."),
            naming(
                "2102",
                Folder::Open,
                &[],
                "Either order with 2100: if 2100 is done, x.",
            ),
        ];
        assert_eq!(
            check_mirrors(&tickets),
            vec![
                "tickets/open/2100-x.md:2: \"waits for 2101 and 2102\": 2101 never names \
                 2100, so write the other side there (write-ticket, Check the dependency chain)"
            ]
        );
    }

    #[test]
    fn a_mirrored_clause_passes() {
        let tickets = vec![
            naming(
                "2100",
                Folder::Open,
                &[],
                "Either order with 2101: if not, 2101 adds x.",
            ),
            naming(
                "2101",
                Folder::Open,
                &[],
                "If 2100's skill exists, add x to it.",
            ),
        ];
        let errors = check_mirrors(&tickets);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn a_clause_on_a_blocker_a_done_ticket_or_itself_needs_no_other_side() {
        let tickets = vec![
            naming("2001", Folder::Done, &[], "Done."),
            naming("2101", Folder::Open, &[], "Particles."),
            naming(
                "2100",
                Folder::Open,
                &["2101"],
                "if 2101 is done, x; either order with 2001; if 2100 is done, y",
            ),
        ];
        let errors = check_mirrors(&tickets);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn a_done_tickets_clauses_are_not_read() {
        let mut done = naming("2100", Folder::Done, &[], "");
        done.clauses = find_clauses("either order with 2101", 1);
        let tickets = vec![done, naming("2101", Folder::Open, &[], "Particles.")];
        let errors = check_mirrors(&tickets);
        assert!(errors.is_empty(), "{errors:?}");
    }

    #[test]
    fn fails_once_per_file_line_and_id() {
        let tickets = vec![
            naming("2100", Folder::Open, &[], "if 2101 is done (2101, if done)"),
            naming("2101", Folder::Open, &[], "Particles."),
        ];
        assert_eq!(check_mirrors(&tickets).len(), 1);
    }

    #[test]
    fn run_fails_on_a_one_way_clause() {
        let root = make_temp_tickets_dir("run-one-way");
        let open = |id: &str, body: &str| {
            VALID_FRONTMATTER
                .replace("2106", id)
                .replace("\"2102\", \"game#1131\"", "")
                .replace("# body", body)
        };
        fs::write(
            root.join("tickets/open/2106-x.md"),
            open("2106", "Either order with 2107: if not, 2107 adds x."),
        )
        .unwrap();
        fs::write(root.join("tickets/open/2107-x.md"), open("2107", "y")).unwrap();
        let report = run(&root, None, None, &Sources::at(&root));
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        assert!(
            report.errors[0].starts_with("tickets/open/2106-x.md:14: \"either order with 2107\""),
            "{:?}",
            report.errors
        );

        fs::write(
            root.join("tickets/open/2107-x.md"),
            open("2107", "Either order with 2106: if 2106 is done, add x."),
        )
        .unwrap();
        let report = run(&root, None, None, &Sources::at(&root));
        assert!(report.errors.is_empty(), "{:?}", report.errors);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reads_each_tickets_open_questions() {
        let root = make_temp_tickets_dir("run-open-questions");
        let open = |id: &str, body: &str| {
            VALID_FRONTMATTER
                .replace("2106", id)
                .replace("\"2102\", \"game#1131\"", "")
                .replace("# body", body)
        };
        let good = "## Open questions\n\n\
                    - Q1 [fact] Which crate? | default: xtask | open\n\
                    - Q2 [technical] (needs Q1) One module? | default: yes | open\n";
        let bad = "## Open questions\n\n\
                   - Q1 [product] Which name? | default: Shuyi | settled by agent: the Scope\n";
        fs::write(root.join("tickets/open/2106-x.md"), open("2106", good)).unwrap();
        fs::write(root.join("tickets/open/2107-x.md"), open("2107", bad)).unwrap();
        let report = run(&root, None, None, &Sources::at(&root));
        assert_eq!(report.errors.len(), 1, "{:?}", report.errors);
        assert!(
            report.errors[0].starts_with("tickets/open/2107-x.md: line 16: Q1 is a product"),
            "{:?}",
            report.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    // -- end to end over the real repo --

    #[test]
    fn real_repo_tickets_pass() {
        let repo_root = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .expect("xtask is at <repo>/crates/xtask");
        // Without the game: its ids are checked by `cargo xtask ticket-lint`.
        let no_game = repo_root.join("target/xtask-no-game");
        let report = run(repo_root, None, None, &Sources::at(&no_game));
        assert!(
            report.errors.is_empty(),
            "ticket-lint errors: {:#?}",
            report.errors
        );
    }

    // -- reading a directory for real (not just in-memory frontmatter) --

    fn make_temp_tickets_dir(unique: &str) -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!(
            "xtask-ticket-lint-test-{unique}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("tickets/open")).unwrap();
        fs::create_dir_all(root.join("tickets/done")).unwrap();
        root
    }

    #[test]
    fn run_warns_on_a_stale_release_list_until_roadmap_rewrites_it() {
        let root = make_temp_tickets_dir("run-release-list");
        fs::create_dir_all(root.join("docs")).unwrap();
        let roadmap = "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n\nText.\n";
        fs::write(root.join(release::ROADMAP), roadmap).unwrap();
        let ticket = |id: &str, blocked_by: &str| {
            VALID_FRONTMATTER
                .replace("2106", id)
                .replace("[\"2102\", \"game#1131\"]", blocked_by)
        };
        fs::write(
            root.join("tickets/open/2005-x.md"),
            ticket("2005", "[\"2100\"]"),
        )
        .unwrap();
        fs::write(root.join("tickets/open/2100-x.md"), ticket("2100", "[]")).unwrap();

        let stale = run(&root, None, None, &Sources::at(&root));
        assert!(stale.errors.is_empty(), "{:?}", stale.errors);
        let warned = roadmap_warnings(&stale);
        assert_eq!(warned.len(), 1, "{warned:?}");
        assert!(
            warned[0].contains("the adr-index bot writes it"),
            "{warned:?}"
        );

        release::run(&root).unwrap();
        let written = fs::read_to_string(root.join(release::ROADMAP)).unwrap();
        assert!(
            written.contains("| 2100 | Test ticket | ready |"),
            "{written}"
        );
        let fresh = run(&root, None, None, &Sources::at(&root));
        assert!(fresh.errors.is_empty(), "{:?}", fresh.errors);
        assert_eq!(roadmap_warnings(&fresh), Vec::<&str>::new());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_warns_on_an_unmarked_done_row_until_roadmap_marks_it() {
        let root = make_temp_tickets_dir("run-roadmap-marks");
        fs::create_dir_all(root.join("docs")).unwrap();
        let roadmap =
            "# Roadmap\n\n| Ticket | What |\n| --- | --- |\n| 2100 | Done |\n| 2101 | Open |\n";
        fs::write(root.join(release::ROADMAP), roadmap).unwrap();
        let ticket = |id: &str| {
            VALID_FRONTMATTER
                .replace("2106", id)
                .replace("[\"2102\", \"game#1131\"]", "[]")
        };
        // The release is done: the marks are checked all the same.
        let done = |id: &str| {
            ticket(id)
                .replace("status: todo", "status: done")
                .replace("completed:", "completed: 2026-12-03")
        };
        fs::write(root.join("tickets/done/2005-x.md"), done("2005")).unwrap();
        fs::write(root.join("tickets/done/2100-x.md"), done("2100")).unwrap();
        fs::write(root.join("tickets/open/2101-x.md"), ticket("2101")).unwrap();

        let stale = run(&root, None, None, &Sources::at(&root));
        assert!(stale.errors.is_empty(), "{:?}", stale.errors);
        let warned = roadmap_warnings(&stale);
        assert_eq!(warned.len(), 1, "{warned:?}");
        assert!(
            warned[0].starts_with("docs/ROADMAP.md:5: 2100 is done"),
            "{warned:?}"
        );

        release::run(&root).unwrap();
        let written = fs::read_to_string(root.join(release::ROADMAP)).unwrap();
        assert_eq!(written, roadmap.replace("| 2100 |", "| 2100 (done) |"));
        let fresh = run(&root, None, None, &Sources::at(&root));
        assert!(fresh.errors.is_empty(), "{:?}", fresh.errors);
        assert_eq!(roadmap_warnings(&fresh), Vec::<&str>::new());

        // A row naming no ticket comes from a PR's own diff: an error.
        fs::write(
            root.join(release::ROADMAP),
            format!("{written}| 9999 | Gone |\n"),
        )
        .unwrap();
        let unknown = run(&root, None, None, &Sources::at(&root));
        assert_eq!(unknown.errors.len(), 1, "{:?}", unknown.errors);
        assert!(
            unknown.errors[0].contains("the row of 9999"),
            "{:?}",
            unknown.errors
        );
        let _ = fs::remove_dir_all(&root);
    }

    /// The lint's warnings about `docs/ROADMAP.md`.
    fn roadmap_warnings(report: &Report) -> Vec<&str> {
        report
            .warnings
            .iter()
            .map(String::as_str)
            .filter(|w| w.starts_with(release::ROADMAP))
            .collect()
    }

    #[test]
    fn read_ticket_files_skips_non_md_and_readme() {
        let root = make_temp_tickets_dir("read-skips");
        let dir = root.join("tickets/open");
        fs::write(dir.join("2100-a.md"), "a").unwrap();
        fs::write(dir.join("notes.txt"), "not a ticket").unwrap();
        fs::write(dir.join("README.md"), "not a ticket either").unwrap();

        let files = read_ticket_files(&dir).unwrap();

        assert_eq!(
            files.into_iter().map(|(name, _)| name).collect::<Vec<_>>(),
            vec!["2100-a.md".to_string()]
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_reports_real_errors_from_a_directory_tree() {
        let root = make_temp_tickets_dir("run-real-errors");
        let open_dir = root.join("tickets/open");
        fs::write(open_dir.join("notes.txt"), "ignored, wrong extension").unwrap();
        fs::write(
            open_dir.join("2200-bad.md"),
            "---\nid: \"2200\"\n---\n\n# body\n",
        )
        .unwrap();

        let report = run(&root, None, None, &Sources::at(&root));
        let errors = report.errors;

        assert!(!errors.is_empty(), "{errors:?}");
        assert!(
            errors
                .iter()
                .any(|e| e.contains("missing required key `title`")),
            "errors: {errors:#?}"
        );
        assert!(
            !errors.iter().any(|e| e.contains("notes.txt")),
            "notes.txt should have been skipped, not linted: {errors:#?}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn run_checks_game_ids_against_a_checkout() {
        let root = make_temp_tickets_dir("run-game-ids");
        let game_root = make_temp_tickets_dir("run-game-ids-game");
        fs::write(game_root.join("tickets/done/1131-x.md"), "").unwrap();
        let ticket = VALID_FRONTMATTER.replace("\"2102\", ", "");
        fs::write(root.join("tickets/open/2106-x.md"), &ticket).unwrap();
        let ok = run(&root, None, None, &Sources::at(&game_root));
        assert!(
            ok.errors.is_empty() && ok.warnings.is_empty(),
            "{:?}",
            ok.errors
        );

        fs::write(
            root.join("tickets/open/2106-x.md"),
            ticket.replace("game#1131", "game#1132"),
        )
        .unwrap();
        let bad = run(&root, None, None, &Sources::at(&game_root));
        assert_eq!(bad.errors.len(), 1, "{:?}", bad.errors);
        assert!(bad.errors[0].contains("unknown game ticket `game#1132`"));

        let missing = run(&root, None, None, &Sources::at(&root.join("nowhere")));
        assert!(missing.errors.is_empty(), "{:?}", missing.errors);
        assert_eq!(missing.warnings.len(), 1);
        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&game_root);
    }

    // -- scalar_string / string_list on raw YAML values --

    fn mapping_from(yaml: &str) -> serde_norway::Mapping {
        match serde_norway::from_str::<Value>(yaml).unwrap() {
            Value::Mapping(m) => m,
            other => panic!("expected a mapping, got {other:?}"),
        }
    }

    #[test]
    fn scalar_string_reads_every_scalar_kind() {
        let map = mapping_from("s: hello\nn: 42\nb: true\nl: [1, 2]\n");
        assert_eq!(scalar_string(&map, "s"), Some("hello".to_string()));
        assert_eq!(scalar_string(&map, "n"), Some("42".to_string()));
        assert_eq!(scalar_string(&map, "b"), Some("true".to_string()));
        assert_eq!(scalar_string(&map, "l"), None);
        assert_eq!(scalar_string(&map, "missing"), None);
    }

    #[test]
    fn string_list_requires_a_sequence_of_strings() {
        let map = mapping_from("l: [\"a\", \"b\"]\nmixed: [\"a\", 1]\nnot_a_list: x\n");
        assert_eq!(
            string_list(&map, "l"),
            Some(vec!["a".to_string(), "b".to_string()])
        );
        assert_eq!(string_list(&map, "mixed"), None);
        assert_eq!(string_list(&map, "not_a_list"), None);
        assert_eq!(string_list(&map, "missing"), None);
    }

    /// A rename is both its paths, so code moved into `tickets/` is not a
    /// ticket-only change, and a name keeps its spaces and isn't quoted for a
    /// letter outside ASCII (ticket 3753).
    #[test]
    fn changed_files_names_both_sides_of_a_rename() {
        let root = std::env::temp_dir().join(format!("xtask-changed-files-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("crates")).unwrap();
        let run = |args: &[&str]| {
            let mut all = vec!["-c", "user.name=t", "-c", "user.email=t@example.com"];
            all.extend_from_slice(args);
            git(&root, &all).unwrap()
        };
        run(&["init", "-q", "--initial-branch=main"]);
        fs::write(root.join("crates/a.rs"), "fn main() {}\n".repeat(20)).unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "base"]);
        let base = run(&["rev-parse", "HEAD"]).trim().to_string();
        fs::create_dir_all(root.join("tickets")).unwrap();
        run(&["mv", "crates/a.rs", "tickets/a.md"]);
        fs::write(root.join(" spaced.md"), "x\n").unwrap();
        fs::write(root.join("tickets/notes-\u{e9}.md"), "x\n").unwrap();
        run(&["add", "."]);
        run(&["commit", "-q", "-m", "move"]);
        let mut changed = changed_files(&root, Some(&base)).unwrap();
        changed.sort();
        let _ = fs::remove_dir_all(&root);
        assert_eq!(
            changed,
            [
                " spaced.md",
                "crates/a.rs",
                "tickets/a.md",
                "tickets/notes-\u{e9}.md"
            ]
        );
    }
}

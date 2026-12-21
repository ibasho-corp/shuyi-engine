//! `cargo xtask tickets ready [--all] [--game-repo <path>] [--crew-repo
//! <path>]` (ticket 3514): the tickets that can start, one a line (id,
//! milestone, title), in the order a session takes them.
//!
//! Ready is as `tickets/README.md` says: an open ticket, `status: todo` and
//! not parked, whose every `blocked_by` id is done, a sibling's in its own
//! `tickets/done/`: a `game#NNNN` in the game's, a `crew#NNNN` in Shuyi
//! Crew's (ticket 3771). The waits are 2099's ([`release::waits_for`]).
//! The siblings' ids are read, from `gh api` or a checkout as the lint
//! reads them, only when a ticket waits on nothing else. When one can't be
//! read, the tickets that wait only on siblings' ids, one of them unread,
//! are printed after the rest under a heading that says so and why: never
//! dropped, never counted ready. `--all` adds the other open tickets, each
//! with what it waits for.
//!
//! The order: a ticket with a `rank:` first, lower first; then by the first
//! line of `docs/ROADMAP.md` whose ticket row names it; then by id.
//!
//! `--json` answers the same listing as a [`Report`], versioned as
//! `crate::ticket_commands` says (ticket 3770).

use std::cmp::Reverse;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use std::collections::HashSet;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use super::{
    Folder, SiblingTickets, Sources, Ticket, TicketFields, is_sibling_id, marks, release,
    sibling_ticket_ids,
};

/// One line of the listing.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Row<'a> {
    pub id: &'a str,
    pub milestone: &'a str,
    pub title: &'a str,
    /// What it waits for (`after 2100, game#1300`, `in progress`), or
    /// `None` when it is ready.
    pub why: Option<String>,
    /// The ids it waits for (`2100`, `game#1300`), none when it waits for
    /// no ticket.
    pub waits: Vec<&'a str>,
    /// Its `rank:`.
    pub rank: Option<u32>,
    /// The line of the first `docs/ROADMAP.md` row naming it.
    pub first_line: Option<usize>,
    /// Its frontmatter, which `tickets graph` reads apart (ticket 4063).
    pub fields: &'a TicketFields,
    /// Its file, from the repository's root (`tickets/open/2100-x.md`).
    pub path: &'a str,
}

/// The listing: the ready tickets, those that wait only on game tickets
/// that couldn't be read (with why), and the other open tickets.
#[derive(Debug, Default)]
pub(super) struct Listing<'a> {
    pub ready: Vec<Row<'a>>,
    pub unread: Option<(String, Vec<Row<'a>>)>,
    pub waiting: Vec<Row<'a>>,
}

fn is_candidate(ticket: &Ticket) -> bool {
    ticket.fields.status.as_deref() == Some("todo") && !ticket.fields.parked
}

/// The ids two tickets share, which fail the lint (`check_unique_ids`):
/// neither ticket is ever ready.
fn shared_ids(tickets: &[Ticket]) -> HashSet<&str> {
    let mut seen = HashSet::new();
    tickets
        .iter()
        .filter_map(|t| t.fields.id.as_deref())
        .filter(|id| !seen.insert(*id))
        .collect()
}

fn done_ids(tickets: &[Ticket]) -> HashSet<&str> {
    tickets
        .iter()
        .filter(|t| t.folder == Folder::Done)
        .filter_map(|t| t.fields.id.as_deref())
        .collect()
}

/// The listing of `tickets`, ordered by their `rank`, then `roadmap`'s
/// rows. `siblings` is called only when some candidate waits on nothing but
/// siblings' tickets (`game#`, `crew#`), or, with `all`, when any open
/// ticket names one, so the waiting rows leave out those that are done.
pub(super) fn ready<'a>(
    tickets: &'a [Ticket],
    roadmap: &str,
    all: bool,
    siblings: impl FnOnce() -> SiblingTickets,
) -> Listing<'a> {
    let open = release::open_by_id(tickets);
    let first = marks::first_rows(roadmap);
    let mut ordered: Vec<(&str, &Ticket)> = open.iter().map(|(id, t)| (*id, *t)).collect();
    ordered.sort_by_key(|(id, t)| {
        let line = first.get(id).copied();
        (
            Reverse(t.fields.rank.is_some()),
            t.fields.rank,
            Reverse(line.is_some()),
            line,
            *id,
        )
    });

    let shared = shared_ids(tickets);
    let fails_lint = |id: &str, t: &Ticket| !t.errors.is_empty() || shared.contains(id);
    let done = done_ids(tickets);
    // 2099's waits, and a blocker in neither folder (a lint error of its
    // own): a missing ticket is never done.
    let all_waits = |t: &'a Ticket| -> Vec<&'a str> {
        let mut waits = release::waits_for(t, &open);
        waits.extend(
            release::blockers(t)
                .iter()
                .map(String::as_str)
                .filter(|dep| {
                    !is_sibling_id(dep) && !open.contains_key(dep) && !done.contains(dep)
                }),
        );
        waits
    };
    let engine_waits = |t: &'a Ticket| all_waits(t).into_iter().any(|dep| !is_sibling_id(dep));
    let sibling_waits = |t: &Ticket| release::blockers(t).iter().any(|dep| is_sibling_id(dep));
    let needs_siblings = ordered
        .iter()
        .any(|(_, t)| sibling_waits(t) && (all || (is_candidate(t) && !engine_waits(t))));
    let siblings = needs_siblings.then(siblings);
    let unread_why = |dep: &str| siblings.as_ref().and_then(|s| s.unread(dep));

    let mut listing = Listing::default();
    let mut unread = Vec::new();
    let mut whys: Vec<&str> = Vec::new();
    for (id, ticket) in ordered {
        let waits: Vec<&str> = all_waits(ticket)
            .into_iter()
            .filter(|dep| !siblings.as_ref().is_some_and(|s| s.is_done(dep)))
            .collect();
        let candidate = is_candidate(ticket);
        // It waits only on siblings' tickets that couldn't be read: it may
        // be ready, and nothing can tell. One open where it was read, or an
        // engine ticket, keeps it plainly waiting.
        let only_unread = !waits.is_empty() && waits.iter().all(|dep| unread_why(dep).is_some());
        // A ticket the lint fails (a malformed `blocked_by` reads as none)
        // is never counted ready.
        let why = if fails_lint(id, ticket) {
            Some("fails the ticket lint: run `cargo xtask ticket-lint`".to_owned())
        } else if ticket.fields.parked {
            Some("parked".to_owned())
        } else if ticket.fields.status.as_deref() == Some("in-progress") {
            Some("in progress".to_owned())
        } else if !waits.is_empty() {
            Some(format!("after {}", waits.join(", ")))
        } else if !candidate {
            Some(format!(
                "status: {}",
                ticket.fields.status.as_deref().unwrap_or("none")
            ))
        } else {
            None
        };
        let row = Row {
            id,
            milestone: ticket.fields.milestone.as_deref().unwrap_or("none"),
            title: ticket.fields.title.as_deref().unwrap_or_default(),
            why,
            waits,
            rank: ticket.fields.rank,
            first_line: first.get(id).copied(),
            fields: &ticket.fields,
            path: &ticket.display_path,
        };
        if row.why.is_none() {
            listing.ready.push(row);
        } else if candidate && only_unread && !fails_lint(id, ticket) {
            for why in row.waits.iter().filter_map(|dep| unread_why(dep)) {
                if !whys.contains(&why) {
                    whys.push(why);
                }
            }
            unread.push(row);
        } else {
            listing.waiting.push(row);
        }
    }
    if !unread.is_empty() {
        listing.unread = Some((whys.join("; "), unread));
    }
    listing
}

fn line(text: &mut String, row: &Row) {
    let _ = write!(text, "{}  {}  {}", row.id, row.milestone, row.title);
    if let Some(why) = &row.why {
        let _ = write!(text, "  ({why})");
    }
    text.push('\n');
}

/// The listing as the command prints it on stdout; the waiting tickets
/// only with `all`. The tickets that wait on siblings' unread tickets are
/// [`render_unread`]'s, on stderr: a tool reads stdout's first lines as the
/// ready list, or `No ticket is ready.` alone as none (Shuyi Crew's
/// `items`, ticket 3772).
pub(super) fn render(listing: &Listing, all: bool) -> String {
    let mut text = String::new();
    if listing.ready.is_empty() {
        text.push_str("No ticket is ready.\n");
    }
    for row in &listing.ready {
        line(&mut text, row);
    }
    if all && !listing.waiting.is_empty() {
        text.push_str("\nNot ready:\n");
        for row in &listing.waiting {
            line(&mut text, row);
        }
    }
    text
}

/// `tickets ready --json`'s answer (ticket 3770): the listing, owned.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Report {
    /// The ready tickets, in the order a session takes them.
    pub ready: Vec<Ready>,
    /// The tickets that wait only on siblings' tickets (`game#`, `crew#`), one
    /// of which couldn't be read:
    /// not counted ready. Absent when there are none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unread: Option<Unread>,
    /// With `--all`, the other open tickets and what each waits for.
    /// Absent without `--all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub waiting: Option<Vec<Waiting>>,
}

/// A ready ticket.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Ready {
    pub id: String,
    pub title: String,
    /// Its place in the order, from 1: the order `ready` prints.
    pub position: u32,
    /// Its `rank:` field.
    pub rank: Option<u32>,
    /// The line of the first `docs/ROADMAP.md` row naming it, from 1.
    pub roadmap_row: Option<u32>,
}

/// A ticket that isn't ready.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Waiting {
    pub id: String,
    pub title: String,
    /// The ids it still waits for (`2100`, `game#1300`, `crew#0002`), whatever `reason`
    /// names first (a parked ticket may wait for one too); none when it
    /// waits for no ticket.
    pub waits_for: Vec<String>,
    /// Why it isn't ready, as the text prints it (`after 2100`, `parked`).
    pub reason: String,
}

/// The tickets that wait only on siblings' tickets, one of which couldn't be
/// read.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct Unread {
    /// Why the siblings' tickets couldn't be read, one reason a sibling, `; `
    /// between them.
    pub why: String,
    pub tickets: Vec<Waiting>,
}

fn waiting(row: &Row) -> Waiting {
    Waiting {
        id: row.id.to_owned(),
        title: row.title.to_owned(),
        waits_for: row.waits.iter().map(|&id| id.to_owned()).collect(),
        reason: row.why.clone().unwrap_or_default(),
    }
}

/// The listing as `--json`'s report; the waiting tickets only with `all`.
pub(super) fn report(listing: &Listing, all: bool) -> Report {
    Report {
        ready: listing
            .ready
            .iter()
            .zip(1..)
            .map(|(row, position)| Ready {
                id: row.id.to_owned(),
                title: row.title.to_owned(),
                position,
                rank: row.rank,
                roadmap_row: row.first_line.and_then(|line| u32::try_from(line).ok()),
            })
            .collect(),
        unread: listing.unread.as_ref().map(|(why, rows)| Unread {
            why: why.clone(),
            tickets: rows.iter().map(waiting).collect(),
        }),
        waiting: all.then(|| listing.waiting.iter().map(waiting).collect()),
    }
}

/// The tickets that wait only on siblings' tickets that couldn't be read,
/// with why: a warning, for stderr. Empty when every sibling was read.
pub(super) fn render_unread(listing: &Listing) -> String {
    let mut text = String::new();
    if let Some((why, rows)) = &listing.unread {
        let _ = writeln!(
            text,
            "Waiting only on tickets of the game or Shuyi Crew, which couldn't be read ({why}); \
             not counted ready:"
        );
        for row in rows {
            line(&mut text, row);
        }
    }
    text
}

/// `cargo xtask tickets ready [--json]`: the listing of `repo_root`'s
/// tickets, as text or JSON, for stdout, and, as text, the tickets
/// [`render_unread`] lists, for stderr.
pub fn run(
    repo_root: &Path,
    all: bool,
    json: bool,
    sources: &Sources,
) -> Result<(String, String), String> {
    let tickets = release::read_tickets(repo_root)?;
    let roadmap = fs::read_to_string(repo_root.join(release::ROADMAP))
        .map_err(|e| format!("{}: {e}", release::ROADMAP))?;
    let listing = ready(&tickets, &roadmap, all, || {
        sibling_ticket_ids(sources, &tickets)
    });
    if json {
        Ok((
            crate::ticket_commands::to_json(report(&listing, all))?,
            String::new(),
        ))
    } else {
        Ok((render(&listing, all), render_unread(&listing)))
    }
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::HashSet;

    use super::super::{Folder, RepoTickets, parse_ticket};
    use super::*;

    /// A ticket parsed from its file, as `tickets/size.rs`'s tests do.
    fn parse(id: &str, folder: Folder, extra: &str) -> Ticket {
        let mut fields = format!(
            "id: \"{id}\"\ntype: infra\nmilestone: MVP\n\
             model: sonnet-5.5 / gpt-6.1-terra\neffort: medium\nnick_input: none\ncompleted:\n"
        );
        if !extra.contains("title:") {
            let _ = writeln!(fields, "title: \"Ticket {id}\"");
        }
        if !extra.contains("status:") {
            let status = if folder == Folder::Done {
                "done"
            } else {
                "todo"
            };
            let _ = writeln!(fields, "status: {status}");
        }
        if !extra.contains("blocked_by:") {
            fields.push_str("blocked_by: []\n");
        }
        fields.push_str(extra);
        let content = format!("---\n{fields}---\n\n# {id}\n\n> **Parked** or not.\n");
        let ticket = parse_ticket(
            format!("tickets/{}/{id}-x.md", folder.dirname()),
            folder,
            &format!("{id}-x.md"),
            &content,
        );
        assert!(
            ticket.errors.iter().all(|e| e.contains("completed")),
            "{:?}",
            ticket.errors
        );
        ticket
    }

    fn open(id: &str, extra: &str) -> Ticket {
        parse(id, Folder::Open, extra)
    }

    fn done(id: &str) -> Ticket {
        parse(id, Folder::Done, "")
    }

    fn done_in(done: &[&str]) -> RepoTickets {
        let done: HashSet<String> = done.iter().map(|s| (*s).to_owned()).collect();
        RepoTickets::Known {
            all: done.clone(),
            done,
        }
    }

    /// The game's tickets `done`, done; Shuyi Crew's none.
    fn known(done: &[&str]) -> SiblingTickets {
        SiblingTickets {
            game: done_in(done),
            ..SiblingTickets::none()
        }
    }

    /// The game couldn't be read; Shuyi Crew's none.
    fn game_unread(why: &str) -> SiblingTickets {
        SiblingTickets {
            game: RepoTickets::Unavailable(why.to_owned()),
            ..SiblingTickets::none()
        }
    }

    fn ids<'a>(rows: &[Row<'a>]) -> Vec<&'a str> {
        rows.iter().map(|r| r.id).collect()
    }

    #[test]
    fn only_todo_tickets_with_every_blocker_done_are_ready() {
        let tickets = [
            done("2100"),
            open("2101", "blocked_by: [\"2100\"]\n"),
            open("2102", "blocked_by: [\"2101\"]\n"),
            open("2103", "status: blocked\nblocked_by: []\n"),
            open(
                "2104",
                "title: \"Parked: later\"\nstatus: blocked\nblocked_by: []\n",
            ),
            open("2105", "status: in-progress\n"),
        ];
        let listing = ready(&tickets, "", false, || unreachable!("no game id named"));
        assert_eq!(ids(&listing.ready), ["2101"]);
        assert!(listing.unread.is_none());
        let waiting: Vec<(&str, Option<&str>)> = listing
            .waiting
            .iter()
            .map(|r| (r.id, r.why.as_deref()))
            .collect();
        assert_eq!(
            waiting,
            [
                ("2102", Some("after 2101")),
                ("2103", Some("status: blocked")),
                ("2104", Some("parked")),
                ("2105", Some("in progress")),
            ]
        );
    }

    #[test]
    fn rank_then_the_first_roadmap_row_then_id() {
        let tickets = [
            open("2100", ""),
            open("2101", ""),
            open("2102", ""),
            open("2103", "rank: 2\n"),
            open("2104", "rank: 1\n"),
            open("2105", ""),
        ];
        // Rank decides 2104 before 2103 and both before every row; the
        // roadmap decides 2102 (line 2) before 2105 (line 3) though 2102
        // has a row first at line 4 too; id decides 2100 before 2101.
        let roadmap = "# R\n| 2102 | x |\n| 2105 | y |\n| 2102 | again |\n";
        let listing = ready(&tickets, roadmap, false, || unreachable!());
        assert_eq!(
            ids(&listing.ready),
            ["2104", "2103", "2102", "2105", "2100", "2101"]
        );
    }

    #[test]
    fn a_ticket_waiting_on_an_unreadable_game_is_set_apart_with_why() {
        let tickets = [
            open("2100", "blocked_by: [\"game#1300\"]\n"),
            open("2101", ""),
            open("2102", "blocked_by: [\"2101\", \"game#1300\"]\n"),
        ];
        let listing = ready(&tickets, "", false, || game_unread("gh: not logged in"));
        assert_eq!(ids(&listing.ready), ["2101"]);
        let (why, rows) = listing.unread.as_ref().unwrap();
        assert_eq!(why, "gh: not logged in");
        assert_eq!(ids(rows), ["2100"]);
        assert_eq!(ids(&listing.waiting), ["2102"]);
        assert_eq!(render(&listing, false), "2101  MVP  Ticket 2101\n");
        let text = render_unread(&listing);
        assert!(
            text.contains("couldn't be read (gh: not logged in)"),
            "{text}"
        );
        assert!(
            text.contains("2100  MVP  Ticket 2100  (after game#1300)"),
            "{text}"
        );
    }

    #[test]
    fn a_done_game_ticket_frees_its_waiter_and_the_game_is_read_once_needed() {
        let tickets = [
            open("2100", "blocked_by: [\"game#1300\"]\n"),
            open("2101", "blocked_by: [\"game#1301\"]\n"),
        ];
        let calls = Cell::new(0);
        let listing = ready(&tickets, "", false, || {
            calls.set(calls.get() + 1);
            known(&["1300"])
        });
        assert_eq!(calls.get(), 1);
        assert_eq!(ids(&listing.ready), ["2100"]);
        assert_eq!(listing.waiting[0].why.as_deref(), Some("after game#1301"));
    }

    /// A `crew#` blocker done in Shuyi Crew frees its waiter; an open one
    /// keeps it waiting; a game ticket of the same number is another one
    /// (ticket 3771).
    #[test]
    fn a_crew_blocker_waits_until_shuyi_crew_has_done_it() {
        let tickets = [
            open("2100", "blocked_by: [\"crew#0002\"]\n"),
            open("2101", "blocked_by: [\"crew#0005\"]\n"),
            open("2102", "blocked_by: [\"game#0002\"]\n"),
        ];
        let listing = ready(&tickets, "", false, || SiblingTickets {
            crew: done_in(&["0002"]),
            ..SiblingTickets::none()
        });
        assert_eq!(ids(&listing.ready), ["2100"]);
        assert_eq!(listing.waiting[0].why.as_deref(), Some("after crew#0005"));
        assert_eq!(listing.waiting[1].why.as_deref(), Some("after game#0002"));
    }

    /// Offline, a ticket waiting only on Shuyi Crew is set apart with why,
    /// and one waiting on a game ticket the game has done, and on Shuyi
    /// Crew, is too; one waiting on an open game ticket is plainly waiting.
    #[test]
    fn a_ticket_waiting_on_an_unreadable_shuyi_crew_is_set_apart_with_why() {
        let tickets = [
            open("2100", "blocked_by: [\"crew#0002\"]\n"),
            open("2101", "blocked_by: [\"game#1300\", \"crew#0002\"]\n"),
            open("2102", "blocked_by: [\"game#1301\", \"crew#0002\"]\n"),
        ];
        let listing = ready(&tickets, "", false, || SiblingTickets {
            game: RepoTickets::Known {
                all: ["1300", "1301"].map(str::to_owned).into(),
                done: ["1300"].map(str::to_owned).into(),
            },
            crew: RepoTickets::Unavailable("gh: no network".to_owned()),
        });
        assert_eq!(ids(&listing.ready), Vec::<&str>::new());
        let (why, rows) = listing.unread.as_ref().unwrap();
        assert_eq!(why, "gh: no network");
        assert_eq!(ids(rows), ["2100", "2101"]);
        assert_eq!(ids(&listing.waiting), ["2102"]);
        assert_eq!(
            listing.waiting[0].why.as_deref(),
            Some("after game#1301, crew#0002")
        );
        // Stdout is the none line alone, which Shuyi Crew's `items` reads as
        // no item (ticket 3772); the unread tickets go to stderr.
        assert_eq!(render(&listing, false), "No ticket is ready.\n");
        let text = render_unread(&listing);
        assert!(
            text.contains("tickets of the game or Shuyi Crew, which couldn't be read"),
            "{text}"
        );
        assert!(
            text.contains("2101  MVP  Ticket 2101  (after crew#0002)"),
            "{text}"
        );
    }

    #[test]
    fn all_lists_the_waiting_tickets_with_after() {
        let tickets = [
            done("2099"),
            open("2100", ""),
            open("2101", "blocked_by: [\"2099\", \"2100\", \"game#1300\"]\n"),
        ];
        let listing = ready(&tickets, "", false, || unreachable!());
        let short = render(&listing, false);
        assert_eq!(short, "2100  MVP  Ticket 2100\n");
        let all = render(&listing, true);
        assert_eq!(
            all,
            "2100  MVP  Ticket 2100\n\nNot ready:\n\
             2101  MVP  Ticket 2101  (after 2100, game#1300)\n"
        );
    }

    #[test]
    fn a_blocker_in_neither_folder_is_never_done() {
        let tickets = [open("2100", "blocked_by: [\"2999\"]\n")];
        let listing = ready(&tickets, "", false, || unreachable!());
        assert_eq!(ids(&listing.ready), Vec::<&str>::new());
        assert_eq!(listing.waiting[0].why.as_deref(), Some("after 2999"));
    }

    #[test]
    fn all_reads_the_game_and_drops_its_done_tickets_from_the_waits() {
        let tickets = [
            open("2100", ""),
            open("2101", "blocked_by: [\"2100\", \"game#1300\"]\n"),
        ];
        let listing = ready(&tickets, "", true, || known(&["1300"]));
        assert_eq!(listing.waiting[0].why.as_deref(), Some("after 2100"));
        // Without --all, nothing needs the game, and it isn't read.
        let listing = ready(&tickets, "", false, || unreachable!());
        assert_eq!(ids(&listing.ready), ["2100"]);
    }

    #[test]
    fn a_ticket_the_lint_fails_is_never_ready() {
        let mut broken = open("2100", "");
        broken.fields.blocked_by = None;
        broken.errors.push("`blocked_by` must be a list".to_owned());
        let tickets = [broken];
        let listing = ready(&tickets, "", false, || unreachable!());
        assert_eq!(ids(&listing.ready), Vec::<&str>::new());
        assert!(
            listing.waiting[0]
                .why
                .as_deref()
                .is_some_and(|why| why.starts_with("fails the ticket lint")),
            "{listing:?}"
        );
    }

    #[test]
    fn a_shared_id_is_never_ready() {
        let tickets = [open("2100", ""), open("2100", ""), open("2101", "")];
        let listing = ready(&tickets, "", false, || unreachable!());
        assert_eq!(ids(&listing.ready), ["2101"]);
        assert_eq!(ids(&listing.waiting), ["2100"]);
    }

    #[test]
    fn nothing_ready_says_so() {
        let tickets = [open("2100", "status: in-progress\n")];
        let listing = ready(&tickets, "", false, || unreachable!());
        assert_eq!(render(&listing, false), "No ticket is ready.\n");
    }

    #[test]
    fn json_answers_the_listing_in_order_with_its_waits() {
        let tickets = [
            open("2100", "blocked_by: [\"game#1300\"]\n"),
            open("2101", ""),
            open("2102", "rank: 1\n"),
            open("2103", "blocked_by: [\"2101\", \"game#1300\"]\n"),
            open("2104", "status: in-progress\n"),
        ];
        let roadmap = "# R\n| 2101 | x |\n";
        let unread = || game_unread("gh: not logged in");
        let listing = ready(&tickets, roadmap, true, unread);
        let answer = report(&listing, true);
        let row = |id: &str, position, rank, roadmap_row| Ready {
            id: id.to_owned(),
            title: format!("Ticket {id}"),
            position,
            rank,
            roadmap_row,
        };
        assert_eq!(
            answer.ready,
            [row("2102", 1, Some(1), None), row("2101", 2, None, Some(2))]
        );
        let waiting = |id: &str, waits_for: &[&str], reason: &str| Waiting {
            id: id.to_owned(),
            title: format!("Ticket {id}"),
            waits_for: waits_for.iter().map(|&w| w.to_owned()).collect(),
            reason: reason.to_owned(),
        };
        assert_eq!(
            answer.unread,
            Some(Unread {
                why: "gh: not logged in".to_owned(),
                tickets: vec![waiting("2100", &["game#1300"], "after game#1300")],
            })
        );
        assert_eq!(
            answer.waiting,
            Some(vec![
                waiting("2103", &["2101", "game#1300"], "after 2101, game#1300"),
                waiting("2104", &[], "in progress"),
            ])
        );
        // Without --all, no `waiting` at all, and the text is as it was.
        let listing = ready(&tickets, roadmap, false, unread);
        let short = report(&listing, false);
        assert_eq!(short.waiting, None);
        let text = crate::ticket_commands::to_json(short).unwrap();
        assert!(
            text.starts_with("{\n  \"schema\": \"shuyi-tickets/ready/v1\",\n"),
            "{text}"
        );
        assert!(!text.contains("\"waiting\""), "{text}");
        assert!(render(&listing, false).starts_with("2102  MVP  Ticket 2102\n"));
    }

    #[test]
    fn rank_must_be_a_positive_integer() {
        for bad in ["0", "-1", "soon", "1.5", "", "null"] {
            let ticket = parse_ticket(
                "p".to_owned(),
                Folder::Open,
                "2100-x.md",
                &format!(
                    "---\nid: \"2100\"\ntitle: T\ntype: infra\nmilestone: MVP\n\
                     model: sonnet-5.5 / gpt-6.1-terra\neffort: medium\nstatus: todo\n\
                     blocked_by: []\nnick_input: none\nrank: {bad}\n---\n"
                ),
            );
            assert!(
                ticket.errors.iter().any(|e| e.contains("`rank: ")),
                "{bad}: {:?}",
                ticket.errors
            );
            assert_eq!(ticket.fields.rank, None);
        }
        assert_eq!(open("2100", "rank: 3\n").fields.rank, Some(3));
        assert_eq!(open("2100", "").fields.rank, None);
    }
}

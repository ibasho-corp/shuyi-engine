//! What the first release waits for (ticket 2099), read while its ticket is
//! in `tickets/open/`:
//!
//! - an open `MVP` ticket that the release's `blocked_by` doesn't name
//!   fails, and so does an open ticket the release waits for, directly or
//!   through a blocker's own `blocked_by`, whose milestone is neither `MVP`
//!   nor `"Engine: public"` (Nick's rule of 2026-11-05, `docs/decisions.md`);
//! - the list *Left before the release*, at the top of phase 2 in
//!   `docs/ROADMAP.md` between [`START`] and [`END`], is what [`left`]
//!   writes from `tickets/` alone: `cargo xtask roadmap` writes it.
//!
//! A sibling's id (`game#NNNN`, `crew#NNNN`) is named as it is and never
//! looked up or followed: a row waiting on one is never marked ready.
//!
//! `cargo xtask roadmap` writes the rows' `(done)` marks first (ticket 3514,
//! `marks`), and `tickets ready` reads the waits from [`waits_for`].
//!
//! Only the adr-index bot runs `roadmap`, on `main` after each merge (ticket
//! 3906, ADR-0182): two PRs merged one after the other, each from a base
//! without the other, made a list or a mark stale on `main` four times.
//! So [`check_errors`] holds what a PR's own diff breaks (the two errors, a
//! marker broken, a row naming no ticket), and [`check_fresh`] what only a
//! merge makes stale (the list, the marks): the ticket lint warns on it, and
//! `roadmap --check`, the bot's last step, fails on it. `roadmap_guard`
//! fails a PR that writes either.

use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use super::{Folder, Report, Ticket, is_sibling_id, marks, parse_ticket, read_ticket_files};
use crate::generated;

/// The first release's ticket.
pub const RELEASE: &str = "2005";
/// The milestones an open ticket the release waits for may have.
const RELEASE_MILESTONES: &[&str] = &["MVP", "Engine: public"];
/// The milestone of a ticket the release waits for, whether named or not.
const MVP: &str = "MVP";
/// The file the list is written in, from the repository's root.
pub const ROADMAP: &str = "docs/ROADMAP.md";
/// The heading the list goes under when the markers are missing.
const HEADING: &str = "## Phase 2: the MVP, parity with the game";
/// The marker before the list.
pub const START: &str = "<!-- Left before the release: written on main by the adr-index bot \
                         (cargo xtask roadmap) from tickets/; no PR edits it. -->";
/// The marker after the list.
pub const END: &str = "<!-- End of the list. -->";
/// The command that writes the list, named where only a person can fix it.
const COMMAND: &str = "cargo xtask roadmap";
/// Who writes the list and the marks, and when: named by each stale line.
pub(super) const BOT_WRITES: &str = "the adr-index bot writes it on `main` after the merge \
     (`cargo xtask roadmap`, .github/workflows/adr-index.yml, ticket 3906): a PR leaves it as \
     its base has it";

/// The open tickets, by id.
pub(super) fn open_by_id(tickets: &[Ticket]) -> HashMap<&str, &Ticket> {
    tickets
        .iter()
        .filter(|t| t.folder == Folder::Open)
        .filter_map(|t| Some((t.fields.id.as_deref()?, t)))
        .collect()
}

pub(super) fn blockers(ticket: &Ticket) -> &[String] {
    ticket.fields.blocked_by.as_deref().unwrap_or_default()
}

/// The two errors: an open `MVP` ticket outside the release's `blocked_by`,
/// and an open ticket the release waits for whose milestone comes after it.
/// Nothing while the release isn't open.
pub(super) fn check_blockers(tickets: &[Ticket]) -> Vec<String> {
    let open = open_by_id(tickets);
    let Some(release) = open.get(RELEASE) else {
        return Vec::new();
    };
    let named: HashSet<&str> = blockers(release).iter().map(String::as_str).collect();
    let mut errors = Vec::new();

    let mut ids: Vec<&&str> = open.keys().collect();
    ids.sort();
    for id in ids {
        let ticket = open[*id];
        if *id != RELEASE && ticket.fields.milestone.as_deref() == Some(MVP) && !named.contains(*id)
        {
            errors.push(format!(
                "{}: an open `MVP` ticket that {RELEASE}'s `blocked_by` doesn't name: \
                 add it to {RELEASE}'s `blocked_by`, or give it the milestone it really has",
                ticket.display_path
            ));
        }
    }

    // Breadth first from the release, so each ticket is reported with the
    // shortest chain that reaches it; `seen` keeps a cycle from looping.
    let mut seen: HashSet<&str> = HashSet::from([RELEASE]);
    let mut queue: VecDeque<(&Ticket, Vec<&str>)> = VecDeque::from([(*release, vec![RELEASE])]);
    while let Some((ticket, chain)) = queue.pop_front() {
        for dep in blockers(ticket) {
            if is_sibling_id(dep) || !seen.insert(dep) {
                continue;
            }
            let Some(blocker) = open.get(dep.as_str()) else {
                continue;
            };
            let mut chain = chain.clone();
            chain.push(dep);
            let milestone = blocker.fields.milestone.as_deref();
            if !milestone.is_some_and(|m| RELEASE_MILESTONES.contains(&m)) {
                errors.push(format!(
                    "{}: milestone `{}`, and {RELEASE} waits for it ({}): give it the \
                     milestone `MVP` (and add it to {RELEASE}'s `blocked_by`), or take it \
                     out of the `blocked_by` of {}",
                    blocker.display_path,
                    milestone.unwrap_or("none"),
                    chain.join(" → "),
                    chain[chain.len() - 2],
                ));
            }
            queue.push_back((blocker, chain));
        }
    }
    errors
}

/// What `ticket` waits for: the open engine tickets and every sibling's ticket
/// (`game#`, `crew#`) its `blocked_by` names, in its order. `tickets ready`
/// (3514) reads the siblings' ids from here and drops those they have done.
pub(super) fn waits_for<'a>(ticket: &'a Ticket, open: &HashMap<&str, &Ticket>) -> Vec<&'a str> {
    blockers(ticket)
        .iter()
        .map(String::as_str)
        .filter(|dep| is_sibling_id(dep) || open.contains_key(dep))
        .collect()
}

/// What one row of the list says a ticket is: ready, in progress, or after
/// the open engine tickets and the siblings' tickets it waits for.
fn readiness(ticket: &Ticket, open: &HashMap<&str, &Ticket>) -> Option<String> {
    if ticket.fields.status.as_deref() == Some("in-progress") {
        return Some("in progress".to_owned());
    }
    let waits = waits_for(ticket, open);
    (!waits.is_empty()).then(|| format!("after {}", waits.join(", ")))
}

/// The list between the markers, from its first line to its last, each
/// ended by a newline; `None` while the release isn't open.
pub(super) fn left(tickets: &[Ticket]) -> Option<String> {
    let open = open_by_id(tickets);
    let release = open.get(RELEASE)?;
    let mut rows: Vec<(bool, &str, String, String)> = Vec::new();
    let mut listed = HashSet::new();
    for dep in blockers(release) {
        let Some(ticket) = open.get(dep.as_str()) else {
            continue;
        };
        if !listed.insert(dep.as_str()) {
            continue;
        }
        let what = readiness(ticket, &open);
        let title = ticket.fields.title.as_deref().unwrap_or_default();
        rows.push((
            what.is_some(),
            dep.as_str(),
            title.replace('|', "\\|"),
            what.unwrap_or_else(|| "ready".to_owned()),
        ));
    }
    rows.sort_by(|a, b| (a.0, a.1).cmp(&(b.0, b.1)));

    let count = match rows.len() {
        1 => "1 ticket is".to_owned(),
        n => format!("{n} tickets are"),
    };
    let mut text = format!(
        "*{count} left before the first release ({RELEASE}).*\n\n\
         | Ticket | What | Ready |\n| --- | --- | --- |\n"
    );
    for (_, id, title, what) in rows {
        let _ = writeln!(text, "| {id} | {title} | {what} |");
    }
    Some(text)
}

/// The markers and the list between them, as the file holds them (LF).
fn block(list: &str) -> String {
    format!("{START}\n{list}{END}")
}

/// Where the block is in `text`: from its start marker to the end of its
/// end marker, or `None` when a marker is missing.
/// An error when a marker is missing, repeated or out of order: rewriting
/// then would leave a stale list beside the new one.
/// A marker counts only at the start of a line ([`generated::whole_span`]).
pub(super) fn block_span(text: &str) -> Result<Option<(usize, usize)>, String> {
    generated::whole_span(text, START, END).map_err(|()| {
        format!(
            "{ROADMAP}: the markers of the list *Left before the release* are incomplete, \
             repeated or out of order: keep one `{START}` and one `{END}` after it, then \
             run `{COMMAND}`"
        )
    })
}

/// An error when the roadmap's list isn't what [`left`] writes: the markers
/// missing, or the list between them stale. `roadmap` is the file's text,
/// CRLF read as LF.
pub(super) fn check_roadmap(roadmap: &str, tickets: &[Ticket]) -> Option<String> {
    let roadmap = roadmap.replace("\r\n", "\n");
    let Some(list) = left(tickets) else {
        // After the release, a list left in place is stale.
        let done = tickets
            .iter()
            .any(|t| t.folder == Folder::Done && t.fields.id.as_deref() == Some(RELEASE));
        if !done {
            return None;
        }
        return match block_span(&roadmap) {
            Err(e) => Some(e),
            Ok(None) => None,
            Ok(Some(_)) => Some(format!(
                "{ROADMAP}: {RELEASE} is done, and the list *Left before the release* is \
                 still there; {BOT_WRITES}"
            )),
        };
    };
    let span = match block_span(&roadmap) {
        Ok(span) => span,
        Err(e) => return Some(e),
    };
    let Some((start, end)) = span else {
        return Some(format!(
            "{ROADMAP}: the list *Left before the release* is missing (its markers \
             `{START}` and `{END}`); {BOT_WRITES}"
        ));
    };
    (roadmap[start..end] != block(&list)).then(|| {
        format!(
            "{ROADMAP}: the list *Left before the release* isn't what `tickets/` says \
             is left yet; {BOT_WRITES}"
        )
    })
}

/// `roadmap`'s new text: the block rewritten in place, or added under the
/// phase 2 heading when its markers are missing, or taken out once the
/// release isn't open. The file's line endings are kept.
pub(super) fn rewrite(roadmap: &str, tickets: &[Ticket]) -> Result<String, String> {
    // The list goes only when the release is done, never because its
    // ticket went missing.
    if !tickets
        .iter()
        .any(|t| t.fields.id.as_deref() == Some(RELEASE))
    {
        return Err(format!(
            "no ticket {RELEASE} in tickets/open or tickets/done, or none whose id \
             can be read: the list can't be written"
        ));
    }
    let crlf = roadmap.contains("\r\n");
    let text = roadmap.replace("\r\n", "\n");
    let new = match (left(tickets), block_span(&text)?) {
        (Some(list), Some((start, end))) => {
            format!("{}{}{}", &text[..start], block(&list), &text[end..])
        }
        (Some(list), None) => {
            let at = text
                .lines()
                .scan(0, |offset, line| {
                    let here = *offset;
                    *offset += line.len() + 1;
                    Some((here, line))
                })
                .find(|(_, line)| *line == HEADING)
                .map(|(here, _)| here + HEADING.len())
                .ok_or_else(|| {
                    format!("{ROADMAP}: no heading `{HEADING}` to put the list under")
                })?;
            // The heading may be the file's last line, with no newline.
            let (head, rest) = text.split_at(at);
            let rest = rest.strip_prefix('\n').unwrap_or(rest);
            format!("{head}\n\n{}\n{rest}", block(&list))
        }
        (None, Some((start, end))) => {
            // The block, and the blank line after it.
            let rest = text[end..].strip_prefix("\n\n").unwrap_or(&text[end..]);
            let rest = rest.strip_prefix('\n').unwrap_or(rest);
            format!("{}{rest}", &text[..start])
        }
        (None, None) => text,
    };
    // A title that holds a marker would leave a file the lint can't read:
    // refuse it before writing.
    block_span(&new)?;
    Ok(if crlf { new.replace('\n', "\r\n") } else { new })
}

fn read_roadmap(repo_root: &Path) -> String {
    fs::read_to_string(repo_root.join(ROADMAP)).unwrap_or_default()
}

/// What a PR's own diff breaks, an error everywhere: the two errors of
/// [`check_blockers`], the list's markers broken, and a row naming a
/// ticket in neither folder (ticket 3514).
///
/// Two PRs can still break [`check_blockers`] together: one adds ticket X
/// to the release's chain, the other moves X's milestone to `After MVP`.
/// No bot settles that, as only a person chooses between the milestone and
/// the blocker, so it stays an error and a red `main` reports it (3580).
pub(super) fn check_errors(repo_root: &Path, tickets: &[Ticket]) -> Vec<String> {
    let mut errors = check_blockers(tickets);
    let roadmap = read_roadmap(repo_root);
    if let Err(e) = block_span(&roadmap.replace("\r\n", "\n")) {
        errors.push(e);
    }
    let list = list_lines(&roadmap);
    errors.extend(marks::unknown_rows(&roadmap, tickets, list.as_ref()));
    errors
}

/// The lines of `roadmap`, counted from 1, from the list's start marker to
/// its end marker, or `None` without a whole list. Its rows are the bot's:
/// the lint leaves them to the list's own line.
fn list_lines(roadmap: &str) -> Option<std::ops::RangeInclusive<usize>> {
    let text = roadmap.replace("\r\n", "\n");
    let (start, end) = block_span(&text).ok().flatten()?;
    let line = |at: usize| text[..at].matches('\n').count() + 1;
    Some(line(start)..=line(end))
}

/// What only a merge makes stale, and the adr-index bot writes on `main`
/// (ticket 3906): the list against `tickets/`, and the rows' `(done)` marks,
/// which are checked after the release too. A warning in the ticket lint;
/// `roadmap --check` fails on it. A row of the list itself is left to the
/// list's own line: the bot drops a done ticket's row from it.
pub(super) fn check_fresh(repo_root: &Path, tickets: &[Ticket]) -> Vec<String> {
    let roadmap = read_roadmap(repo_root);
    let broken = block_span(&roadmap.replace("\r\n", "\n")).is_err();
    let mut stale: Vec<String> = check_roadmap(&roadmap, tickets)
        .filter(|_| !broken)
        .into_iter()
        .collect();
    let list = list_lines(&roadmap);
    stale.extend(marks::stale_marks(&roadmap, tickets, list.as_ref()));
    stale
}

/// The ticket lint's part: [`check_errors`] as errors, and [`check_fresh`]
/// as warnings, as the adr-index bot writes those on `main` after the merge
/// (ticket 3906).
pub(super) fn lint(repo_root: &Path, tickets: &[Ticket], report: &mut Report) {
    report.errors.extend(check_errors(repo_root, tickets));
    report.warnings.extend(check_fresh(repo_root, tickets));
}

/// `cargo xtask roadmap --check`: the lines of [`check_fresh`], read from
/// `repo_root`, and the list's markers broken, which [`check_fresh`] leaves
/// to [`check_errors`] and which would otherwise hide a stale list; the
/// bot's run's last step.
pub fn check(repo_root: &Path) -> Result<Vec<String>, String> {
    let tickets = read_tickets(repo_root)?;
    let mut errors: Vec<String> = block_span(&read_roadmap(repo_root).replace("\r\n", "\n"))
        .err()
        .into_iter()
        .collect();
    errors.extend(check_fresh(repo_root, &tickets));
    Ok(errors)
}

/// Every ticket of `tickets/open` and `tickets/done` under `repo_root`.
pub(super) fn read_tickets(repo_root: &Path) -> Result<Vec<Ticket>, String> {
    let mut tickets = Vec::new();
    for folder in [Folder::Open, Folder::Done] {
        let dir = repo_root.join("tickets").join(folder.dirname());
        let files = read_ticket_files(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
        for (filename, content) in files {
            let path = format!("tickets/{}/{filename}", folder.dirname());
            tickets.push(parse_ticket(path, folder, &filename, &content));
        }
    }
    Ok(tickets)
}

/// `cargo xtask roadmap`: writes the rows' `(done)` marks (ticket 3514),
/// then the list, in `docs/ROADMAP.md` from `tickets/`.
pub fn run(repo_root: &Path) -> Result<(), String> {
    let tickets = read_tickets(repo_root)?;
    let path = repo_root.join(ROADMAP);
    let roadmap = fs::read_to_string(&path).map_err(|e| format!("{ROADMAP}: {e}"))?;
    let new = rewrite(&marks::marked(&roadmap, &tickets), &tickets)?;
    if new != roadmap {
        fs::write(&path, new).map_err(|e| format!("{ROADMAP}: {e}"))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::super::tests::ticket;
    use super::*;

    fn open(id: &str, milestone: &str, blocked_by: &[&str]) -> Ticket {
        let mut t = ticket(id, Folder::Open, "todo", blocked_by);
        t.fields.milestone = Some(milestone.to_owned());
        t.fields.title = Some(format!("Ticket {id}"));
        t
    }

    fn done(id: &str, milestone: &str) -> Ticket {
        let mut t = ticket(id, Folder::Done, "done", &[]);
        t.fields.milestone = Some(milestone.to_owned());
        t
    }

    #[test]
    fn an_open_mvp_ticket_outside_the_release_fails() {
        let tickets = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &[]),
            open("2101", "MVP", &[]),
        ];
        let errors = check_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("tickets/open/2101-x.md"),
            "{errors:?}"
        );
        assert!(errors[0].contains("2005's `blocked_by`"), "{errors:?}");
    }

    #[test]
    fn the_release_waiting_for_an_after_mvp_ticket_fails() {
        let tickets = [
            open("2005", "MVP", &["2100"]),
            open("2100", "After MVP", &[]),
        ];
        let errors = check_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("2100-x.md: milestone `After MVP`"),
            "{errors:?}"
        );
    }

    #[test]
    fn a_blocker_waiting_for_an_after_mvp_ticket_fails_naming_both() {
        let tickets = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &["3100", "game#1200"]),
            open("3100", "After MVP", &[]),
        ];
        let errors = check_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("tickets/open/3100-x.md"),
            "{errors:?}"
        );
        assert!(errors[0].contains("2005 → 2100 → 3100"), "{errors:?}");
        assert!(errors[0].contains("`blocked_by` of 2100"), "{errors:?}");
    }

    #[test]
    fn done_tickets_and_unnamed_public_tickets_pass() {
        let tickets = [
            open("2005", "MVP", &["2100", "2101", "2102"]),
            done("2100", "After MVP"),
            done("2101", "Engine: networking"),
            open("2102", "Engine: public", &[]),
            open("2805", "Engine: public", &[]),
            open("3100", "After MVP", &[]),
        ];
        assert_eq!(check_blockers(&tickets), Vec::<String>::new());
    }

    #[test]
    fn a_done_release_reads_neither_error_nor_the_list() {
        let tickets = [
            done("2005", "MVP"),
            open("2100", "MVP", &[]),
            open("2101", "After MVP", &[]),
        ];
        assert_eq!(check_blockers(&tickets), Vec::<String>::new());
        assert_eq!(left(&tickets), None);
        assert_eq!(check_roadmap("# Roadmap\n", &tickets), None);
    }

    #[test]
    fn a_cycle_in_blocked_by_ends() {
        let tickets = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &["2101"]),
            open("2101", "MVP", &["2100", "2005"]),
        ];
        let errors = check_blockers(&tickets);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].contains("2101-x.md: an open `MVP` ticket"),
            "{errors:?}"
        );
    }

    #[test]
    fn the_list_puts_ready_rows_first_each_by_id() {
        let mut in_progress = open("2103", "MVP", &["2405"]);
        in_progress.fields.status = Some("in-progress".to_owned());
        let mut piped = open("2104", "MVP", &[]);
        piped.fields.title = Some("A | B".to_owned());
        let tickets = [
            open(
                "2005",
                "MVP",
                &["2405", "2102", "2101", "2103", "2104", "2100", "2106"],
            ),
            open("2405", "MVP", &["2100", "game#1300"]),
            open("2102", "MVP", &["2100", "2405"]),
            open("2101", "Engine: public", &["2106"]),
            in_progress,
            piped,
            open("2100", "MVP", &[]),
            done("2106", "MVP"),
        ];
        let expected = "\
*6 tickets are left before the first release (2005).*

| Ticket | What | Ready |
| --- | --- | --- |
| 2100 | Ticket 2100 | ready |
| 2101 | Ticket 2101 | ready |
| 2104 | A \\| B | ready |
| 2102 | Ticket 2102 | after 2100, 2405 |
| 2103 | Ticket 2103 | in progress |
| 2405 | Ticket 2405 | after 2100, game#1300 |
";
        assert_eq!(left(&tickets).as_deref(), Some(expected));
    }

    /// A `crew#` blocker is kept as a `game#` one is: named, never followed,
    /// and the row is never ready while it waits on it (ticket 3771).
    #[test]
    fn a_crew_blocker_is_named_and_never_followed() {
        let tickets = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &["crew#0002"]),
        ];
        let open_ids = open_by_id(&tickets);
        assert_eq!(waits_for(&tickets[1], &open_ids), ["crew#0002"]);
        assert_eq!(check_blockers(&tickets), Vec::<String>::new());
        let list = left(&tickets).unwrap();
        assert!(
            list.contains("| 2100 | Ticket 2100 | after crew#0002 |"),
            "{list}"
        );
    }

    #[test]
    fn a_row_is_ready_once_its_blocker_is_done() {
        let waiting = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &["2405"]),
            open("2405", "MVP", &[]),
        ];
        assert!(
            left(&waiting)
                .unwrap()
                .contains("| 2100 | Ticket 2100 | after 2405 |")
        );
        let met = [
            open("2005", "MVP", &["2100"]),
            open("2100", "MVP", &["2405"]),
            done("2405", "MVP"),
        ];
        let list = left(&met).unwrap();
        assert!(list.starts_with("*1 ticket is left"), "{list}");
        assert!(list.contains("| 2100 | Ticket 2100 | ready |"), "{list}");
    }

    const ROADMAP_TEXT: &str =
        "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n\nThe engine.\n\n## Phase 3\n";

    #[test]
    fn rewrite_adds_the_block_then_changes_nothing() {
        let tickets = [open("2005", "MVP", &["2100"]), open("2100", "MVP", &[])];
        assert!(
            check_roadmap(ROADMAP_TEXT, &tickets)
                .unwrap()
                .contains("missing")
        );
        let once = rewrite(ROADMAP_TEXT, &tickets).unwrap();
        assert_eq!(check_roadmap(&once, &tickets), None);
        assert_eq!(rewrite(&once, &tickets).unwrap(), once);
        let outside = |text: &str| {
            let (start, end) = block_span(text).unwrap().unwrap();
            format!("{}{}", &text[..start], &text[end..])
        };
        assert_eq!(
            outside(&once),
            "# Roadmap\n\n## Phase 2: the MVP, parity with the game\n\n\n\nThe engine.\n\n## Phase 3\n"
        );
        assert!(
            once.contains(&format!("game\n\n{START}\n*1 ticket")),
            "{once}"
        );
        assert!(once.contains(&format!("{END}\n\nThe engine.")), "{once}");
    }

    #[test]
    fn rewrite_keeps_crlf_and_the_check_reads_it_as_lf() {
        let tickets = [open("2005", "MVP", &["2100"]), open("2100", "MVP", &[])];
        let crlf = ROADMAP_TEXT.replace('\n', "\r\n");
        let once = rewrite(&crlf, &tickets).unwrap();
        assert!(!once.replace("\r\n", "").contains('\n'), "{once:?}");
        assert_eq!(check_roadmap(&once, &tickets), None);
        assert_eq!(rewrite(&once, &tickets).unwrap(), once);
    }

    #[test]
    fn a_list_one_ticket_behind_fails_with_the_command() {
        let before = [
            open("2005", "MVP", &["2100", "2101"]),
            open("2100", "MVP", &[]),
            open("2101", "MVP", &[]),
        ];
        let roadmap = rewrite(ROADMAP_TEXT, &before).unwrap();
        let after = [
            open("2005", "MVP", &["2100", "2101"]),
            open("2100", "MVP", &[]),
            done("2101", "MVP"),
        ];
        let error = check_roadmap(&roadmap, &after).unwrap();
        assert!(error.contains("the adr-index bot writes it"), "{error}");
    }

    #[test]
    fn rewrite_takes_the_block_out_after_the_release() {
        let tickets = [open("2005", "MVP", &["2100"]), open("2100", "MVP", &[])];
        let with = rewrite(ROADMAP_TEXT, &tickets).unwrap();
        let after = [done("2005", "MVP"), done("2100", "MVP")];
        let stale = check_roadmap(&with, &after).unwrap();
        assert!(stale.contains("2005 is done"), "{stale}");
        assert_eq!(rewrite(&with, &after).unwrap(), ROADMAP_TEXT);
        assert_eq!(check_roadmap(ROADMAP_TEXT, &after), None);
        for broken in [with.replace(END, ""), with.replace(START, "")] {
            let error = check_roadmap(&broken, &after).unwrap();
            assert!(error.contains("incomplete"), "{error}");
        }
    }

    #[test]
    fn rewrite_refuses_without_the_release_ticket() {
        let with = rewrite(ROADMAP_TEXT, &[open("2005", "MVP", &[])]).unwrap();
        let error = rewrite(&with, &[open("2100", "MVP", &[])]).unwrap_err();
        assert!(error.contains("no ticket 2005"), "{error}");
    }

    #[test]
    fn rewrite_needs_the_heading() {
        let tickets = [open("2005", "MVP", &[])];
        assert!(
            rewrite("# Roadmap\n", &tickets)
                .unwrap_err()
                .contains("no heading")
        );
    }

    #[test]
    fn a_title_that_holds_a_marker_is_no_marker() {
        // A marker counts only at the start of a line, and a row starts
        // with its id: the list is written, and read back as written.
        let mut marked = open("2100", "MVP", &[]);
        marked.fields.title = Some(format!("A title with {END} in it"));
        let tickets = [open("2005", "MVP", &["2100"]), marked];
        let written = rewrite(ROADMAP_TEXT, &tickets).unwrap();
        assert_eq!(check_roadmap(&written, &tickets), None);
        assert_eq!(rewrite(&written, &tickets).unwrap(), written);
    }

    #[test]
    fn rewrite_puts_the_list_under_a_heading_with_no_final_newline() {
        let tickets = [open("2005", "MVP", &[])];
        let text = "# Roadmap\n\n## Phase 2: the MVP, parity with the game";
        let once = rewrite(text, &tickets).unwrap();
        assert!(once.starts_with(&format!("{text}\n\n{START}\n")), "{once}");
        assert!(once.ends_with(&format!("{END}\n")), "{once}");
        assert_eq!(check_roadmap(&once, &tickets), None);
    }

    #[test]
    fn incomplete_or_repeated_markers_fail_and_are_never_rewritten() {
        let tickets = [open("2005", "MVP", &["2100"]), open("2100", "MVP", &[])];
        let whole = rewrite(ROADMAP_TEXT, &tickets).unwrap();
        let no_end = whole.replace(END, "");
        let no_start = whole.replace(START, "");
        let twice = format!("{whole}{}", block("stale\n"));
        let reversed = format!("{END}\n{}", whole.replace(END, ""));
        for broken in [no_end, no_start, twice, reversed] {
            let error = check_roadmap(&broken, &tickets).unwrap();
            assert!(
                error.contains("incomplete, repeated or out of order"),
                "{error}"
            );
            assert!(rewrite(&broken, &tickets).is_err(), "{broken}");
        }
    }
}

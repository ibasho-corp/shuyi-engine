//! The tickets that moved to a sibling repository (ticket 3756, ADR-0210):
//! the engine never waits on Shuyi Crew, and an open engine ticket writes a
//! moved id as the sibling's (`crew#3701`), never bare.
//!
//! - A `crew#NNNN` in an engine ticket's `blocked_by` fails: no engine ticket
//!   waits on Shuyi Crew.
//! - An id that [`MOVED`] lists, written bare in an open ticket's title, body
//!   or `blocked_by`, fails, naming the form to write. One right after a `#`
//!   (`crew#3701`, `game#3701`, a PR's `#3701`) is not bare. Done tickets
//!   are history, and are not read.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use super::{Folder, Ticket, named_ids};

/// Each moved ticket id and the sibling it went to: `{ "3701": "crew" }`, or
/// `"retired"` for one deleted as replaced, which went nowhere.
pub const MOVED: &str = "tools/moved-tickets.ron";

/// The prefix of a Shuyi Crew ticket.
pub const CREW_PREFIX: &str = "crew#";

/// The siblings a ticket may move to: the word of its prefix, and its name.
const SIBLINGS: &[(&str, &str)] = &[("crew", "Shuyi Crew")];

/// The value of an id deleted as replaced: it has no form to write.
const RETIRED: &str = "retired";

/// The moved ids, each with the word of its sibling's prefix.
pub type Moved = BTreeMap<String, String>;

/// Reads [`MOVED`] under `repo_root`; none is an empty list (a fixture's
/// tree). The repository's own is held to exist by a test.
pub fn read(repo_root: &Path) -> Result<Moved, String> {
    match std::fs::read_to_string(repo_root.join(MOVED)) {
        Ok(text) => parse(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Moved::new()),
        Err(e) => Err(format!("{MOVED}: {e}")),
    }
}

/// Parses the text of [`MOVED`]: each key four digits, each value a sibling.
pub fn parse(text: &str) -> Result<Moved, String> {
    let moved: Moved = ron::from_str(text).map_err(|e| format!("{MOVED}: {e}"))?;
    for (id, sibling) in &moved {
        if id.len() != 4 || !id.bytes().all(|b| b.is_ascii_digit()) {
            return Err(format!("{MOVED}: `{id}` is not a four-digit ticket id"));
        }
        if sibling != RETIRED && sibling_name(sibling).is_none() {
            let known: Vec<&str> = SIBLINGS.iter().map(|(word, _)| *word).collect();
            return Err(format!(
                "{MOVED}: `{id}` moved to `{sibling}`, which is none of {known:?}"
            ));
        }
    }
    Ok(moved)
}

fn sibling_name(word: &str) -> Option<&'static str> {
    SIBLINGS
        .iter()
        .find(|(w, _)| *w == word)
        .map(|(_, name)| *name)
}

/// The error for a `crew#` id in `blocked_by`.
pub fn crew_blocker(path: &str, dep: &str) -> String {
    format!(
        "{path}: `blocked_by` holds `{dep}`, but the engine never waits on Shuyi Crew: \
         drop the edge, or file what the engine needs as its own ticket here (ADR-0210)"
    )
}

/// The error for a moved id written bare, or `None` when `id` didn't move.
/// In `blocked_by` the fix is to drop the edge, since a `crew#` id can't be
/// a blocker either.
fn bare(moved: &Moved, at: &str, id: &str, blocker: bool) -> Option<String> {
    let word = moved.get(id)?;
    if word == RETIRED {
        return Some(format!(
            "{at}: {id} was retired, replaced by other tickets ({MOVED}): drop it, or name \
             what replaced it"
        ));
    }
    let name = sibling_name(word).unwrap_or(word);
    Some(if blocker {
        format!(
            "{at}: {id} moved to {name} ({MOVED}), and the engine never waits on it: drop \
             the edge (`{word}#{id}` can't be a blocker), or file what the engine needs here"
        )
    } else {
        format!("{at}: write `{word}#{id}`: {id} moved to {name} ({MOVED})")
    })
}

/// An error for each id in `moved` written bare in an open ticket's title,
/// body or `blocked_by`.
pub fn check_bare_ids(tickets: &[Ticket], moved: &Moved) -> Vec<String> {
    if moved.is_empty() {
        return Vec::new();
    }
    let mut errors = Vec::new();
    for ticket in tickets.iter().filter(|t| t.folder == Folder::Open) {
        let path = &ticket.display_path;
        for dep in ticket.fields.blocked_by.iter().flatten() {
            errors.extend(bare(moved, &format!("{path}: `blocked_by`"), dep, true));
        }
        if let Some(title) = &ticket.fields.title {
            for id in bare_ids(title) {
                errors.extend(bare(moved, &format!("{path}: title"), id, false));
            }
        }
        for (i, line) in ticket.fields.body.lines().enumerate() {
            for id in bare_ids(line) {
                let at = format!("{path}:{}", ticket.fields.body_line + i);
                errors.extend(bare(moved, &at, id, false));
            }
        }
    }
    errors
}

/// The bare ticket ids `text` names, sorted, once each: [`named_ids`]'s,
/// and the ends of a range after the first (the `3701` of `3700-3701`),
/// which it leaves out. An id after a `#` or a word (`crew#3701`,
/// `ADR-3701`) is not bare.
fn bare_ids(text: &str) -> BTreeSet<&str> {
    let mut ids: BTreeSet<&str> = BTreeSet::new();
    let named = named_ids(text);
    let word = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '#' | '-');
    for token in text.split(|c: char| !word(c)) {
        let parts: Vec<&str> = token.split('-').collect();
        for (i, part) in parts.iter().enumerate() {
            let four = |p: &str| p.len() == 4 && p.bytes().all(|b| b.is_ascii_digit());
            let first_named = i == 0 && named.contains(*part);
            if four(part) && (first_named || (i > 0 && four(parts[i - 1]))) {
                ids.insert(part);
            }
        }
    }
    ids
}

#[cfg(test)]
mod tests {
    use super::super::tests::ticket;
    use super::*;

    fn moved() -> Moved {
        parse(r#"{ "3701": "crew" }"#).unwrap()
    }

    fn with_body(folder: Folder, body: &str, blocked_by: &[&str]) -> Ticket {
        let mut t = ticket("2100", folder, "todo", blocked_by);
        t.fields.body = body.to_string();
        t.fields.body_line = 10;
        t
    }

    #[test]
    fn the_file_is_a_map_of_ids_to_siblings() {
        assert!(parse("{}").unwrap().is_empty());
        assert_eq!(moved()["3701"], "crew");
        assert!(
            parse(r#"{ "370": "crew" }"#)
                .unwrap_err()
                .contains("four-digit")
        );
        assert!(
            parse(r#"{ "3701": "game" }"#)
                .unwrap_err()
                .contains("none of")
        );
        assert!(parse("[").is_err());
    }

    #[test]
    fn the_moved_list_parses() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        assert!(root.join(MOVED).is_file());
        read(&root).unwrap();
    }

    #[test]
    fn a_bare_moved_id_in_an_open_tickets_text_fails() {
        let tickets = [with_body(Folder::Open, "x\nIt lands after 3701.\n", &[])];
        let errors = check_bare_ids(&tickets, &moved());
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert!(
            errors[0].starts_with("tickets/open/2100-x.md:11: "),
            "{errors:?}"
        );
        assert!(errors[0].contains("write `crew#3701`: 3701 moved to Shuyi Crew"));
    }

    #[test]
    fn a_bare_moved_id_in_blocked_by_or_the_title_fails() {
        let mut t = with_body(Folder::Open, "", &["3701"]);
        t.fields.title = Some("After 3701".into());
        let errors = check_bare_ids(&[t], &moved());
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(errors.iter().all(|e| e.contains("crew#3701")), "{errors:?}");
        assert!(errors[0].contains("drop the edge"), "{errors:?}");
    }

    #[test]
    fn a_prefixed_id_another_id_or_a_done_ticket_passes() {
        let tickets = [
            with_body(
                Folder::Open,
                "After crew#3701, game#3701, engine#3701 and #3701; 3702.",
                &[],
            ),
            with_body(Folder::Done, "It lands after 3701.", &["3701"]),
        ];
        assert_eq!(check_bare_ids(&tickets, &moved()), Vec::<String>::new());
    }

    /// Both ends of a range are read; an id after a word or a `#` is not.
    #[test]
    fn a_range_names_both_its_ends() {
        let tickets = [with_body(Folder::Open, "After 3700-3701.", &[])];
        assert_eq!(check_bare_ids(&tickets, &moved()).len(), 1);
        assert_eq!(
            bare_ids("ADR-3701, crew#3700-3701, v3701, 37011"),
            BTreeSet::new()
        );
        assert_eq!(
            bare_ids("3700-3701 and 2206"),
            ["2206", "3700", "3701"].into()
        );
    }

    /// A retired id names no sibling: the message says to drop it.
    #[test]
    fn a_retired_id_says_to_drop_it() {
        let moved = parse(r#"{ "3702": "retired" }"#).unwrap();
        let tickets = [with_body(Folder::Open, "After 3702.", &["3702"])];
        let errors = check_bare_ids(&tickets, &moved);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors.iter().all(|e| e.contains("3702 was retired")),
            "{errors:?}"
        );
        assert!(errors.iter().all(|e| !e.contains("crew#")), "{errors:?}");
    }

    #[test]
    fn an_empty_list_reads_nothing() {
        let tickets = [with_body(Folder::Open, "after 3701", &[])];
        assert_eq!(
            check_bare_ids(&tickets, &Moved::new()),
            Vec::<String>::new()
        );
    }
}

//! The `(done)` marks of `docs/ROADMAP.md` (ticket 3514), written from
//! `tickets/` and never by hand.
//!
//! A *ticket row* is a table line, one starting `|`, whose first cell,
//! trimmed, is four digits, optionally followed by ` (done)`. Its first cell
//! reads `NNNN (done)` when NNNN is in `tickets/done/`, and `NNNN` when it is
//! open. `cargo xtask roadmap` rewrites the marks ([`marked`]), and only the
//! adr-index bot runs it, on `main` after each merge (ticket 3906): the
//! ticket lint warns on a row whose mark differs ([`stale_marks`]), and
//! fails a row whose id is in neither folder ([`unknown_rows`]), which only
//! a PR's own edit makes. Nothing else in a row changes, and a line that
//! isn't a ticket row, or is inside a fenced block, is left as it is.

use std::collections::HashMap;

use super::release::{BOT_WRITES, ROADMAP};
use super::{Folder, Ticket};

/// The mark a done ticket's row carries.
const DONE: &str = " (done)";

/// A ticket row: the id its first cell names, whether it is marked, and the
/// byte range of the cell's text between its spaces, in the line.
struct Row<'a> {
    id: &'a str,
    marked: bool,
    cell: std::ops::Range<usize>,
}

/// `line` (no line ending) as a ticket row, if it is one.
fn row(line: &str) -> Option<Row<'_>> {
    let rest = line.strip_prefix('|')?;
    let end = rest.find('|')?;
    let raw = &rest[..end];
    let core = raw.trim();
    let (id, marked) = match core.strip_suffix(DONE) {
        Some(id) => (id, true),
        None => (core, false),
    };
    if id.len() != 4 || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let start = 1 + (raw.len() - raw.trim_start().len());
    Some(Row {
        id,
        marked,
        cell: start..start + core.len(),
    })
}

/// Each line of `text`, split on `\n` with its `\r` kept, and whether it is
/// outside fenced blocks. As in `CommonMark`, a fence opens with three or
/// more backticks or tildes, and closes on a line of at least as many of
/// the same character and nothing else; either is indented three spaces at
/// most, and a backtick fence's info string holds no backtick (that line
/// is inline code).
pub(crate) fn lines(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut fence: Option<(char, usize)> = None;
    text.split('\n').map(move |raw| {
        let full = raw.strip_suffix('\r').unwrap_or(raw);
        let line = full.trim_start_matches(' ');
        let marker = full.len() - line.len() <= 3;
        let run = |c: char| line.chars().take_while(|&x| x == c).count();
        match fence {
            Some((c, n)) => {
                if marker && run(c) >= n && line.trim_end().chars().all(|x| x == c) {
                    fence = None;
                }
                (raw, false)
            }
            None => match line.chars().next() {
                Some(c @ ('`' | '~'))
                    if marker && run(c) >= 3 && !(c == '`' && line[run(c)..].contains('`')) =>
                {
                    fence = Some((c, run(c)));
                    (raw, false)
                }
                _ => (raw, true),
            },
        }
    })
}

/// Each line of `text` outside fenced blocks, with its number counted from
/// 1, without its line ending.
fn table_lines(text: &str) -> impl Iterator<Item = (usize, &str)> {
    lines(text)
        .enumerate()
        .filter(|(_, (_, outside))| *outside)
        .map(|(i, (raw, _))| (i + 1, raw.strip_suffix('\r').unwrap_or(raw)))
}

/// The ids of `tickets`, each with whether it is done. An id in both
/// folders (a lint error of its own) reads as done.
fn states(tickets: &[Ticket]) -> HashMap<&str, bool> {
    let mut states = HashMap::new();
    for ticket in tickets {
        if let Some(id) = ticket.fields.id.as_deref() {
            *states.entry(id).or_insert(false) |= ticket.folder == Folder::Done;
        }
    }
    states
}

/// For each id a ticket row names, the first line that names it: where
/// `tickets ready` places a ticket the roadmap orders.
pub(super) fn first_rows(roadmap: &str) -> HashMap<&str, usize> {
    let mut first = HashMap::new();
    for (number, line) in table_lines(roadmap) {
        if let Some(row) = row(line) {
            first.entry(row.id).or_insert(number);
        }
    }
    first
}

/// `roadmap` with each ticket row's first cell rewritten from `tickets`:
/// `NNNN (done)` for a done ticket, `NNNN` otherwise. A row whose id is in
/// neither folder is left as it is, for the lint to name. Line endings and
/// the rest of each line are kept.
pub(super) fn marked(roadmap: &str, tickets: &[Ticket]) -> String {
    let states = states(tickets);
    let mut out = String::with_capacity(roadmap.len() + 1024);
    for (i, (line, outside)) in lines(roadmap).enumerate() {
        if i > 0 {
            out.push('\n');
        }
        let body = line.strip_suffix('\r').unwrap_or(line);
        let rewritten = outside.then(|| row(body)).flatten().and_then(|row| {
            let done = *states.get(row.id)?;
            (done != row.marked).then(|| {
                let cell = if done {
                    format!("{}{DONE}", row.id)
                } else {
                    row.id.to_owned()
                };
                format!("{}{cell}{}", &line[..row.cell.start], &line[row.cell.end..])
            })
        });
        out.push_str(rewritten.as_deref().unwrap_or(line));
    }
    out
}

/// One line for each ticket row whose mark isn't what [`marked`] writes,
/// naming its line: a warning in the lint, an error of `roadmap --check`.
/// The lines in `skip` (the list *Left before the release*, whose own
/// staleness is one line of its own) are left out.
pub(super) fn stale_marks(
    roadmap: &str,
    tickets: &[Ticket],
    skip: Option<&std::ops::RangeInclusive<usize>>,
) -> Vec<String> {
    let states = states(tickets);
    let mut stale = Vec::new();
    for (number, line) in table_lines(roadmap) {
        if skip.is_some_and(|lines| lines.contains(&number)) {
            continue;
        }
        let Some(row) = row(line) else { continue };
        let id = row.id;
        match states.get(id) {
            Some(true) if !row.marked => stale.push(format!(
                "{ROADMAP}:{number}: {id} is done and its row isn't marked `{id}{DONE}` yet; \
                 {BOT_WRITES}"
            )),
            Some(false) if row.marked => stale.push(format!(
                "{ROADMAP}:{number}: {id} is open and its row is marked `{id}{DONE}`; \
                 {BOT_WRITES}"
            )),
            _ => {}
        }
    }
    stale
}

/// One error for each ticket row whose id is in neither folder, naming its
/// line: a PR wrote it, and no bot can tell which ticket it meant.
/// The lines in `skip` (the list *Left before the release*, which the bot
/// writes: a PR that deletes a listed ticket can't take its row out) are
/// left out.
pub(super) fn unknown_rows(
    roadmap: &str,
    tickets: &[Ticket],
    skip: Option<&std::ops::RangeInclusive<usize>>,
) -> Vec<String> {
    let states = states(tickets);
    table_lines(roadmap)
        .filter(|(number, _)| !skip.is_some_and(|lines| lines.contains(number)))
        .filter_map(|(number, line)| {
            let row = row(line)?;
            (!states.contains_key(row.id)).then(|| {
                format!(
                    "{ROADMAP}:{number}: the row of {} names a ticket in neither tickets/open \
                     nor tickets/done: fix the id, or take the row out",
                    row.id
                )
            })
        })
        .collect()
}

/// A ticket row as `roadmap --untouched` compares it: its line number, its
/// id, whether it is marked, and its line with the mark taken out, which
/// matches a row across the base and the head whatever its mark.
pub(super) struct Mark<'a> {
    pub number: usize,
    pub id: &'a str,
    pub marked: bool,
    pub key: String,
}

/// Every ticket row of `roadmap` outside fenced blocks, in order.
pub(super) fn marks(roadmap: &str) -> Vec<Mark<'_>> {
    table_lines(roadmap)
        .filter_map(|(number, line)| {
            let row = row(line)?;
            let key = format!(
                "{}{}{}",
                &line[..row.cell.start],
                row.id,
                &line[row.cell.end..]
            );
            Some(Mark {
                number,
                id: row.id,
                marked: row.marked,
                key,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::tests::ticket;
    use super::*;

    fn tickets() -> Vec<Ticket> {
        vec![
            ticket("2100", Folder::Done, "done", &[]),
            ticket("2101", Folder::Open, "todo", &[]),
            ticket("2102", Folder::Done, "done", &[]),
        ]
    }

    const ROADMAP_TEXT: &str = "\
# Roadmap

| Ticket | What |
| ------ | ---- |
| 2100 | A done row |
| 2101 | An open row |
|  2102 (done)  | A marked done row |
| 2101 (done) | A marked open row, done 2026-11-14: kept |

| Engine | State |
| ------ | ----- |
| Bevy's homepage | 2100 is here |
| 2100–2105 | a range |
| 0 | a tier |

```text
| 2100 | in a fence |
```
";

    #[test]
    fn marked_rewrites_only_the_first_cell_of_ticket_rows() {
        let once = marked(ROADMAP_TEXT, &tickets());
        let expected = ROADMAP_TEXT
            .replace("| 2100 | A done row", "| 2100 (done) | A done row")
            .replace(
                "| 2101 (done) | A marked open row",
                "| 2101 | A marked open row",
            );
        assert_eq!(once, expected);
        assert_eq!(marked(&once, &tickets()), once);
        assert_eq!(stale_marks(&once, &tickets(), None), Vec::<String>::new());
    }

    #[test]
    fn stale_marks_names_each_line_and_the_bot() {
        let errors = stale_marks(ROADMAP_TEXT, &tickets(), None);
        assert_eq!(errors.len(), 2, "{errors:?}");
        assert!(
            errors[0].starts_with("docs/ROADMAP.md:5: 2100 is done"),
            "{errors:?}"
        );
        assert!(
            errors[1].starts_with("docs/ROADMAP.md:8: 2101 is open"),
            "{errors:?}"
        );
        assert!(
            errors
                .iter()
                .all(|e| e.contains("the adr-index bot writes it on `main`"))
        );
        assert_eq!(
            unknown_rows(ROADMAP_TEXT, &tickets(), None),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_row_in_neither_folder_fails_and_is_left_alone() {
        let text = "| 9999 | Gone |\n";
        let errors = unknown_rows(text, &tickets(), None);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(stale_marks(text, &tickets(), None), Vec::<String>::new());
        assert!(errors[0].contains(":1: the row of 9999"), "{errors:?}");
        assert_eq!(marked(text, &tickets()), text);
    }

    #[test]
    fn tilde_and_longer_fences_hide_their_rows() {
        let text = "~~~text\n| 9999 | x |\n~~~\n````md\n```\n| 2100 | x |\n````\n| 2100 | out |\n";
        assert_eq!(
            stale_marks(text, &tickets(), None),
            [format!(
                "docs/ROADMAP.md:8: 2100 is done and its row isn't marked `2100 (done)` yet; \
                 {BOT_WRITES}"
            )]
        );
        assert_eq!(unknown_rows(text, &tickets(), None), Vec::<String>::new());
        assert_eq!(
            marked(text, &tickets()),
            text.replace("| 2100 | out |", "| 2100 (done) | out |")
        );
    }

    #[test]
    fn crlf_lines_keep_their_endings() {
        let crlf = ROADMAP_TEXT.replace('\n', "\r\n");
        let once = marked(&crlf, &tickets());
        assert!(!once.replace("\r\n", "").contains('\n'), "{once:?}");
        assert!(
            once.contains("| 2100 (done) | A done row |\r\n"),
            "{once:?}"
        );
        assert_eq!(stale_marks(&once, &tickets(), None), Vec::<String>::new());
    }

    #[test]
    fn marks_key_a_row_by_its_line_without_the_mark() {
        let rows = marks(ROADMAP_TEXT);
        let keys: Vec<(usize, &str, bool, &str)> = rows
            .iter()
            .map(|m| (m.number, m.id, m.marked, m.key.as_str()))
            .collect();
        assert_eq!(
            keys,
            [
                (5, "2100", false, "| 2100 | A done row |"),
                (6, "2101", false, "| 2101 | An open row |"),
                (7, "2102", true, "|  2102  | A marked done row |"),
                (
                    8,
                    "2101",
                    true,
                    "| 2101 | A marked open row, done 2026-11-14: kept |"
                ),
            ]
        );
    }

    #[test]
    fn first_rows_gives_the_first_line_naming_each_id() {
        let first = first_rows(ROADMAP_TEXT);
        assert_eq!(first.get("2100"), Some(&5));
        assert_eq!(first.get("2101"), Some(&6));
        assert_eq!(first.get("2102"), Some(&7));
        assert_eq!(first.len(), 3);
    }
}

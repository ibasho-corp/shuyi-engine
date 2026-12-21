//! The ledger of the Shuyi Crew pin, `docs/crew-pins.md` (ticket 3772): one
//! section per pin move, newest last.
//!
//! A section's heading is `## YYYY-MM-DD: <from> → <to> (N Shuyi Crew PRs),
//! #<engine PR>`, or, for the first, `## YYYY-MM-DD: baseline → <to>`. A pin
//! is a release's version (`0.1.0`, ticket 3775), or, in the sections from
//! before Shuyi Crew shipped versions, a commit's first 8 hex digits. Its table has a row per Shuyi Crew PR the move passed (`|
//! Shuyi Crew PR | What | Decision |`), the decision its last cell:
//! `fixed: …`, `adopt → NNNN` or `nothing for the engine: …`. A `## ` heading
//! that doesn't start with a date is prose, not a section.

/// A section of the ledger.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Section {
    /// Its heading's line, from 1.
    pub line: usize,
    /// `None` for the baseline.
    pub from: Option<String>,
    pub to: String,
    /// The PRs the heading counts; 0 for the baseline.
    pub count: usize,
    pub rows: Vec<Row>,
    /// Its lines as written, its heading's to the last before the next
    /// `## `: what a later move keeps.
    pub text: String,
}

/// A row of a section's table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    /// Its line, from 1.
    pub line: usize,
    /// Its first cell: the Shuyi Crew PR.
    pub pr: String,
    /// Its last cell.
    pub decision: String,
}

/// The ways a decision opens.
const FIXED: &str = "fixed: ";
const NOTHING: &str = "nothing for the engine: ";
const ADOPT: &str = "adopt → ";

/// The sections of `text`, or the errors of headings that start like a
/// section's and aren't one.
pub fn parse(text: &str) -> (Vec<Section>, Vec<String>) {
    let mut sections: Vec<Section> = Vec::new();
    let mut errors = Vec::new();
    // Whether the lines read belong to a section, and whether its table's
    // header row was read.
    let mut in_section = false;
    let mut header_seen = false;
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        if !line.starts_with("## ")
            && let Some(section) = sections.last_mut().filter(|_| in_section)
        {
            section.text.push('\n');
            section.text.push_str(line);
        }
        if let Some(heading) = line.strip_prefix("## ") {
            in_section = false;
            header_seen = false;
            if !starts_with_date(heading) {
                continue;
            }
            match heading_of(heading) {
                Some((from, to, count)) => {
                    in_section = true;
                    sections.push(Section {
                        line: number,
                        from,
                        to,
                        count,
                        rows: Vec::new(),
                        text: line.to_owned(),
                    });
                }
                None => errors.push(format!(
                    "line {number}: `## {heading}` is not a section's heading: `## YYYY-MM-DD: \
                     <from version> → <to version> (N Shuyi Crew PRs), #<engine PR>`, or the \
                     baseline's `## YYYY-MM-DD: baseline → <to>`"
                )),
            }
            continue;
        }
        let Some(cells) = row_cells(line) else {
            header_seen = false;
            continue;
        };
        let Some(section) = sections.last_mut().filter(|_| in_section) else {
            continue;
        };
        if !header_seen {
            // The table's header row.
            header_seen = true;
            continue;
        }
        if cells
            .iter()
            .all(|cell| cell.chars().all(|c| c == '-' || c == ':'))
        {
            continue;
        }
        section.rows.push(Row {
            line: number,
            pr: cells.first().cloned().unwrap_or_default(),
            decision: cells.last().cloned().unwrap_or_default(),
        });
    }
    (sections, errors)
}

/// The cells of a table row, trimmed, or `None` for a line that isn't one.
fn row_cells(line: &str) -> Option<Vec<String>> {
    let inner = line.trim().strip_prefix('|')?;
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    Some(
        inner
            .split('|')
            .map(|cell| cell.trim().to_owned())
            .collect(),
    )
}

/// Whether `heading` starts `YYYY-MM-DD: `.
fn starts_with_date(heading: &str) -> bool {
    let bytes = heading.as_bytes();
    bytes.len() >= 12
        && bytes[..10].iter().enumerate().all(|(i, b)| match i {
            4 | 7 => *b == b'-',
            _ => b.is_ascii_digit(),
        })
        && &heading[10..12] == ": "
}

/// The `from`, `to` and count of a section's heading (after `## `).
fn heading_of(heading: &str) -> Option<(Option<String>, String, usize)> {
    let rest = &heading[12..];
    let (from, rest) = rest.split_once(" → ")?;
    if from == "baseline" {
        return is_pin(rest).then(|| (None, rest.to_owned(), 0));
    }
    if !is_pin(from) {
        return None;
    }
    let (to, rest) = rest.split_once(" (")?;
    let (count, rest) = rest.split_once(' ')?;
    let count: usize = count.parse().ok()?;
    let plural = if count == 1 { "PR" } else { "PRs" };
    let pr = rest.strip_prefix(&format!("Shuyi Crew {plural}), #"))?;
    let real_pr = !pr.is_empty() && pr.bytes().all(|b| b.is_ascii_digit());
    (is_pin(to) && real_pr).then(|| (Some(from.to_owned()), to.to_owned(), count))
}

/// Whether `text` is a commit's first 8 hex digits, lowercase: a pin from
/// before Shuyi Crew shipped versions.
fn is_short(text: &str) -> bool {
    text.len() == 8 && text.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Whether `text` is a pin a section may name: a release's version, or an
/// older section's commit.
fn is_pin(text: &str) -> bool {
    super::is_version(text) || is_short(text)
}

/// Whether `text` is a ticket's four digits.
fn is_id(text: &str) -> bool {
    text.len() == 4 && text.bytes().all(|b| b.is_ascii_digit())
}

/// The ids `decision` adopts, `adopt → NNNN`, each read whole: `adopt →
/// 37750` is `37750`, no ticket 3775. One that isn't four digits is kept,
/// for [`decision_problem`] to name.
fn adopted_ids(decision: &str) -> Vec<&str> {
    decision
        .match_indices(ADOPT)
        .map(|(at, _)| {
            let rest = &decision[at + ADOPT.len()..];
            &rest[..rest
                .find(|c: char| !c.is_ascii_digit())
                .unwrap_or(rest.len())]
        })
        .collect()
}

/// What's wrong with `decision`'s form, if anything. Whether the tickets it
/// adopts are open is asked of the section a PR adds alone
/// ([`check_kept`]): a ticket adopted then may be done, moved or retired
/// since.
fn decision_problem(decision: &str) -> Option<String> {
    let opened = [FIXED, NOTHING].iter().any(|opening| {
        decision
            .strip_prefix(opening)
            .is_some_and(|rest| !rest.trim().is_empty())
    }) || decision.starts_with(ADOPT);
    if !opened {
        return Some(format!(
            "`{decision}` is no decision: write `fixed: <what the engine changed>`, \
             `adopt → NNNN` or `nothing for the engine: <why>`"
        ));
    }
    adopted_ids(decision)
        .iter()
        .find(|id| !is_id(id))
        .map(|_| format!("`{decision}`: `adopt →` names no ticket NNNN"))
}

/// The errors of the ledger `text` against the pinned version `pin`.
pub fn check(text: &str, pin: &str) -> Vec<String> {
    let (sections, mut errors) = parse(text);
    let Some(last) = sections.last() else {
        errors.push(
            "no section: the first is the baseline, `## YYYY-MM-DD: baseline → <to>`".to_owned(),
        );
        return errors;
    };
    let mut before: Option<&Section> = None;
    for section in &sections {
        let at = section.line;
        match (&section.from, before) {
            (None, Some(_)) => {
                errors.push(format!("line {at}: only the first section is the baseline"));
            }
            (Some(_), None) => errors.push(format!(
                "line {at}: the first section must be the baseline, `## YYYY-MM-DD: baseline → \
                 <to>`"
            )),
            (Some(from), Some(before)) if *from != before.to => errors.push(format!(
                "line {at}: the move is from {from}, but the section before moved to {}",
                before.to
            )),
            _ => {}
        }
        if section.rows.len() != section.count {
            errors.push(format!(
                "line {at}: the heading counts {} Shuyi Crew PRs and the table has {} rows: one \
                 row, and one decision, per PR",
                section.count,
                section.rows.len()
            ));
        }
        for (i, row) in section.rows.iter().enumerate() {
            if section.rows[..i].iter().any(|before| before.pr == row.pr) {
                errors.push(format!(
                    "line {}: {} has a row already: one row per Shuyi Crew PR",
                    row.line, row.pr
                ));
            }
            if let Some(problem) = decision_problem(&row.decision) {
                errors.push(format!(
                    "line {}: {} has no decision: {problem}",
                    row.line, row.pr
                ));
            }
        }
        before = Some(section);
    }
    if last.to != pin {
        errors.push(format!(
            "line {}: the last section moves the pin to {}, but {} pins Shuyi Crew {pin}: the \
             last section is the pin's move",
            last.line,
            last.to,
            super::MANIFEST
        ));
    }
    errors
}

/// The paths in backticks of the last section's `fixed: …` decisions (one
/// that opens so): the files a pin PR changes beside the pin.
pub fn fixed_paths(text: &str) -> Vec<String> {
    let (sections, _) = parse(text);
    sections.last().map_or_default(|last| {
        last.rows
            .iter()
            .filter(|row| row.decision.starts_with(FIXED))
            .flat_map(|row| {
                row.decision
                    .split('`')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_owned)
                    .collect::<Vec<_>>()
            })
            .collect()
    })
}

/// The tickets the last section's decisions adopt, `adopt → NNNN`: a pin PR
/// may write them.
pub fn adopted(text: &str) -> Vec<String> {
    let (sections, _) = parse(text);
    sections.last().map_or_default(|last| {
        last.rows
            .iter()
            .flat_map(|row| adopted_ids(&row.decision))
            .filter(|id| is_id(id))
            .map(str::to_owned)
            .collect()
    })
}

/// The errors of a pin PR's ledger `head` against the ledger at its base,
/// `base`: every section of the base is kept as it was, and one is added,
/// moving the pin from where the base's last section left it, each ticket
/// it adopts an `open` one: the work it defers has an owner. A base with no
/// section asks nothing, and neither does a `head` that keeps every section
/// and adds none: it changed only the words above them (what the pin is,
/// how it moves), and moves no pin. A pin moved with no section still fails
/// [`check`], which holds the last section to the pin.
pub fn check_kept(base: &str, head: &str, open: &dyn Fn(&str) -> bool) -> Vec<String> {
    let (before, _) = parse(base);
    let (after, _) = parse(head);
    let Some(last) = before.last() else {
        return Vec::new();
    };
    // A section is kept as it was written, its date, engine PR, rows and
    // words, not only what the check reads.
    let same = |a: &Section, b: &Section| a.text.trim_end() == b.text.trim_end();
    if after.len() == before.len() && before.iter().zip(&after).all(|(a, b)| same(a, b)) {
        return Vec::new();
    }
    let mut errors = Vec::new();
    if after.len() != before.len() + 1 {
        errors.push(format!(
            "the base has {} sections and this has {}: a pin PR adds one",
            before.len(),
            after.len()
        ));
    }
    for (old, new) in before.iter().zip(&after) {
        if !same(old, new) {
            errors.push(format!(
                "line {}: the section of the move to {} is not as the base has it: a pin PR \
                 keeps the sections before it",
                new.line, old.to
            ));
        }
    }
    for row in after
        .iter()
        .skip(before.len())
        .flat_map(|added| &added.rows)
    {
        for id in adopted_ids(&row.decision) {
            if is_id(id) && !open(id) {
                errors.push(format!(
                    "line {}: {} adopts {id}, which is no ticket of tickets/open: the work it \
                     defers needs an open ticket (write it in this PR)",
                    row.line, row.pr
                ));
            }
        }
    }
    if let Some(added) = after.get(before.len())
        && added.from.as_deref() != Some(last.to.as_str())
    {
        errors.push(format!(
            "line {}: the move starts from {}, but the base's pin is {}: merge main, and move \
             from there",
            added.line,
            added.from.as_deref().unwrap_or("baseline"),
            last.to
        ));
    }
    errors
}

/// The errors of a PR titled `Crew pin: <from> → <to>` against the ledger
/// `text`: its last section must be that move.
pub fn check_title(text: &str, from: &str, to: &str) -> Vec<String> {
    let (sections, _) = parse(text);
    match sections.last() {
        Some(last) if last.from.as_deref() == Some(from) && last.to == to => Vec::new(),
        Some(last) => vec![format!(
            "the PR's title moves the pin {from} → {to}, but the last section (line {}) is {} → \
             {}: a Crew pin PR adds its move's section",
            last.line,
            last.from.as_deref().unwrap_or("baseline"),
            last.to
        )],
        None => vec!["no section: a Crew pin PR adds its move's section".to_owned()],
    }
}

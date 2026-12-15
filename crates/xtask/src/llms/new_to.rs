//! The rows of a table with a `New to` column that `llms-full.txt` leaves
//! out (ticket 2886): the glossary's way of saying which newcomer needs a
//! word, where a row can't carry a `newcomer` mark (ADR-0090 §5).

/// The words a `New to` cell uses, and the audience each names
/// (`book::AUDIENCES`' ids).
const WORDS: [(&str, &str); 4] = [
    ("Programming", "programming"),
    ("Making games", "games"),
    ("Rust", "rust"),
    ("Shuyi", "shuyi"),
];

/// The header cell of the column that says who a row is for.
const COLUMN: &str = "New to";

/// A heading's section of a page: its heading's line (none before the
/// first heading), its other lines, and whether a table of it lost every
/// row.
#[derive(Default)]
struct Section<'a> {
    heading: Option<&'a str>,
    body: Vec<&'a str>,
    emptied: bool,
}

/// `text` without the rows of its `New to` tables whose cell names only
/// audiences in `leave_out`; a table left with no row goes, and so does
/// the heading whose section held nothing else. A cell naming a word that
/// isn't one of [`WORDS`] is an error, about the page `shown`.
pub(super) fn without_rows_for(
    shown: &str,
    text: &str,
    leave_out: &[&str],
) -> (String, Vec<String>) {
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let mut errors = Vec::new();
    let mut done: Vec<Section> = Vec::new();
    let mut section = Section::default();
    let mut fence: Option<(char, usize)> = None;
    let mut at = 0;
    while at < lines.len() {
        let line = lines[at];
        let trimmed = line.trim_start();
        if let Some(open) = fence {
            if closes(line, open) {
                fence = None;
            }
        } else if let Some(open) = opens(line) {
            fence = Some(open);
        } else if indent(line) < 4 && trimmed.starts_with('#') {
            done.push(std::mem::replace(
                &mut section,
                Section {
                    heading: Some(line),
                    ..Section::default()
                },
            ));
            at += 1;
            continue;
        } else if let Some(column) = new_to_column(line, lines.get(at + 1).copied()) {
            let mut end = at + 2;
            while end < lines.len() && in_table(lines[end]) {
                end += 1;
            }
            let rows = &lines[at + 2..end];
            let kept: Vec<&str> = rows
                .iter()
                .copied()
                .filter(|row| keeps(shown, row, column, leave_out, &mut errors))
                .collect();
            // A table that had rows and lost them all goes; one written
            // with none stays as it is.
            if kept.is_empty() && !rows.is_empty() {
                section.emptied = true;
            } else {
                section.body.extend(&lines[at..at + 2]);
                section.body.extend(kept);
            }
            at = end;
            continue;
        }
        section.body.push(line);
        at += 1;
    }
    done.push(section);
    let mut out = String::with_capacity(text.len());
    for Section {
        heading,
        body,
        emptied,
    } in done
    {
        if emptied && body.iter().all(|line| line.trim().is_empty()) {
            continue;
        }
        out.extend(heading);
        out.extend(body);
    }
    (out, errors)
}

/// How many columns `line` is indented by, a tab counting four: four or
/// more make it indented code, never a table or a heading (`CommonMark`).
fn indent(line: &str) -> usize {
    let mut width = 0;
    for c in line.chars() {
        match c {
            ' ' => width += 1,
            '\t' => width += 4 - width % 4,
            _ => break,
        }
    }
    width
}

/// The fence `line` opens, its character and its length, when it is a
/// code fence: three or more backticks or tildes, indented less than four.
fn opens(line: &str) -> Option<(char, usize)> {
    if indent(line) >= 4 {
        return None;
    }
    let trimmed = line.trim_start();
    let c = trimmed.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let length = trimmed.chars().take_while(|&d| d == c).count();
    (length >= 3).then_some((c, length))
}

/// Whether `line` closes the fence `open`: its character only, at least as
/// many, indented less than four.
fn closes(line: &str, (c, length): (char, usize)) -> bool {
    let trimmed = line.trim();
    indent(line) < 4 && trimmed.chars().count() >= length && trimmed.chars().all(|d| d == c)
}

/// Whether `line` goes on a table begun above it: the table ends at a
/// blank line or at the start of another block (GFM, *Tables*).
fn in_table(line: &str) -> bool {
    let trimmed = line.trim_start();
    !trimmed.is_empty()
        && !(indent(line) < 4
            && (trimmed.starts_with('#') || trimmed.starts_with('>') || opens(line).is_some()))
}

/// The index of the `New to` column when `line` is a table's header row
/// and `next` its delimiter row, with or without pipes at the edges.
fn new_to_column(line: &str, next: Option<&str>) -> Option<usize> {
    let next = next?;
    if indent(line) >= 4 || indent(next) >= 4 || !line.contains('|') {
        return None;
    }
    let header = cells(line);
    let delimiter = cells(next);
    let is_delimiter = delimiter.len() == header.len()
        && delimiter.iter().all(|cell| {
            let dashes = cell.strip_prefix(':').unwrap_or(cell);
            let dashes = dashes.strip_suffix(':').unwrap_or(dashes);
            !dashes.is_empty() && dashes.chars().all(|c| c == '-')
        });
    if !is_delimiter {
        return None;
    }
    header.iter().position(|cell| *cell == COLUMN)
}

/// Whether `row` stays: its `column` cell names an audience not in
/// `leave_out`. An unknown word keeps it, with an error.
fn keeps(
    shown: &str,
    row: &str,
    column: usize,
    leave_out: &[&str],
    errors: &mut Vec<String>,
) -> bool {
    let row_cells = cells(row);
    let Some(cell) = row_cells.get(column) else {
        return true;
    };
    let mut audiences = Vec::new();
    for word in cell.split(',').map(str::trim) {
        let Some((_, audience)) = WORDS.iter().find(|(name, _)| *name == word) else {
            let names: Vec<&str> = WORDS.iter().map(|(name, _)| *name).collect();
            errors.push(format!(
                "{shown}: a `{COLUMN}` cell says \"{word}\", which is none of {}",
                names.join(", ")
            ));
            return true;
        };
        audiences.push(*audience);
    }
    !audiences
        .iter()
        .all(|audience| leave_out.contains(audience))
}

/// A table row's cells, trimmed, split on each `|` that no `\` escapes.
fn cells(row: &str) -> Vec<&str> {
    let row = row.trim();
    let inner = row.strip_prefix('|').unwrap_or(row);
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut out = Vec::new();
    let mut start = 0;
    let mut escaped = false;
    for (index, c) in inner.char_indices() {
        match c {
            '\\' => {
                escaped = !escaped;
                continue;
            }
            '|' if !escaped => {
                out.push(inner[start..index].trim());
                start = index + 1;
            }
            _ => {}
        }
        escaped = false;
    }
    out.push(inner[start..].trim());
    out
}

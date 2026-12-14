//! `cargo xtask pr-body`: a PR's body checked against its diff (ticket
//! 3948). The body is the squash message the game's watcher reads (ticket
//! 2052), so a wrong number or claim in it lands on `main`.
//!
//! [`check`] fails, naming the line, when the body:
//!
//! - names a contract or pack version other than the head's `VERSION`, or
//!   the contract's while the head breaks it by more than `main`'s plus one
//!   (ADR-0150);
//! - names an ADR or a ticket as this PR's own (see [`own_numbers`]) that
//!   the diff doesn't add or change;
//! - says "all gates", but in the ticket template's criterion over a
//!   complete, clean block (see [`gate_problems`]); or its gates block
//!   leaves out a gate the command runs; or another line calls a gate the
//!   block shows failed "passed";
//! - says there is no break while a ticket the diff completes has a
//!   `Breaking:` line, or carries a `Breaking:` line those notes don't;
//! - holds a bare `@word` outside backticks and code blocks (`AGENTS.md`
//!   rule 11), with no exception.
//!
//! CI's `tickets` job and `pr-body.yml` (on an edit of the body) run it, and
//! `pr-title --hook` runs it on `gh pr create` and `gh pr edit` with a
//! `--body` or `--body-file` it can read.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

use crate::gates::{Fast, GATES};

/// What the body is checked against: the diff's facts.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Facts {
    /// The paths the diff adds or changes.
    pub changed: Vec<String>,
    /// `contract::VERSION` at the head, and at the base (`main`).
    pub contract: Option<u32>,
    pub base_contract: Option<u32>,
    /// `pack::VERSION` at the head.
    pub pack: Option<u32>,
    /// The ids of the tickets the diff adds to `tickets/done/`, and their
    /// notes' `Breaking:` lines.
    pub completes: Vec<String>,
    pub breaking: Vec<String>,
    /// The gates `cargo xtask gates --fast` lists, and the full run's.
    pub fast_gates: Vec<String>,
    pub all_gates: Vec<String>,
}

impl Facts {
    /// The gates of `gates.rs`, the rest empty.
    pub fn with_gates() -> Self {
        Facts {
            fast_gates: GATES
                .iter()
                .filter(|gate| !matches!(gate.fast, Fast::No))
                .map(|gate| gate.name.to_owned())
                .collect(),
            all_gates: GATES.iter().map(|gate| gate.name.to_owned()).collect(),
            ..Facts::default()
        }
    }
}

/// One line of the body, as the checks read it.
struct Line<'a> {
    /// Its number, from 1.
    number: usize,
    raw: &'a str,
    /// Inside a fenced code block (its fences included).
    code: bool,
    /// Without its code spans: what GitHub may turn into a mention.
    outside_code: String,
    /// Without backticks, asterisks and links' targets: the prose.
    plain: String,
}

impl Line<'_> {
    /// `line N (`…`)`, the start of each problem.
    fn at(&self) -> String {
        let text = self.raw.trim();
        let short: String = text.chars().take(70).collect();
        let more = if short.len() < text.len() { "…" } else { "" };
        format!("line {} (`{short}{more}`)", self.number)
    }
}

/// The body's lines.
fn lines(body: &str) -> Vec<Line<'_>> {
    let raws: Vec<&str> = body.lines().collect();
    let code = fenced(&raws);
    // A code span may cross a line break inside its paragraph.
    let mut outside: Vec<String> = Vec::with_capacity(raws.len());
    // Inside a table (a header row, then a delimiter row), up to its end.
    let mut in_table = false;
    let mut i = 0;
    while i < raws.len() {
        if code[i] || raws[i].trim().is_empty() {
            outside.push(raws[i].to_owned());
            in_table = false;
            i += 1;
            continue;
        }
        // A list item, heading, quote or table row starts a block of its
        // own: a span never joins across it. A table's rows are each one.
        in_table = is_row(raws[i])
            && (in_table || raws.get(i + 1).is_some_and(|next| is_delimiter_row(next)));
        let end = if in_table {
            i + 1
        } else {
            (i + 1..raws.len())
                .find(|&j| {
                    code[j] || raws[j].trim().is_empty() || starts_a_block(raws[j], raws[j - 1])
                })
                .unwrap_or(raws.len())
        };
        let paragraph = without_code_spans(&raws[i..end].join("\n"));
        outside.extend(paragraph.split('\n').map(str::to_owned));
        i = end;
    }
    raws.iter()
        .zip(code)
        .zip(outside)
        .enumerate()
        .map(|(index, ((raw, code), outside_code))| Line {
            number: index + 1,
            raw,
            code,
            plain: plain(raw),
            outside_code,
        })
        .collect()
}

/// Whether `raw`, after the line `prev` of a paragraph, starts a Markdown
/// block of its own: a quote after a line outside it, or, inside the quote
/// they share, a list item (`- `, `* `, `+ `, `1. `, `1) `) or a heading.
/// A quote's next `>` line, and a `|` line in prose, go on its paragraph.
fn starts_a_block(raw: &str, prev: &str) -> bool {
    let (depth, text) = unquoted(raw);
    let (prev_depth, _) = unquoted(prev);
    let digits = text.chars().take_while(char::is_ascii_digit).count();
    depth > prev_depth
        || text.starts_with('#')
        || ["- ", "* ", "+ "]
            .iter()
            .any(|marker| text.starts_with(marker))
        || (digits > 0 && (text[digits..].starts_with(". ") || text[digits..].starts_with(") ")))
}

/// How many `>` quote `raw`, and its text inside them.
fn unquoted(raw: &str) -> (usize, &str) {
    let mut text = raw.trim_start();
    let mut depth = 0;
    while let Some(rest) = text.strip_prefix('>') {
        depth += 1;
        text = rest.trim_start();
    }
    (depth, text)
}

/// Whether `raw` is a table row: it starts with `|`.
fn is_row(raw: &str) -> bool {
    raw.trim_start().starts_with('|')
}

/// Whether `raw` is a table's delimiter row (`| --- | :-: |`).
fn is_delimiter_row(raw: &str) -> bool {
    let text = raw.trim();
    is_row(raw) && text.contains('-') && text.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Which lines are in a fenced code block, its fences included. A fence
/// closes on a run of the opener's character at least as long, with
/// nothing after it but spaces and tabs.
fn fenced(raws: &[&str]) -> Vec<bool> {
    let mut fence: Option<(char, usize)> = None;
    raws.iter()
        .map(|raw| {
            let trimmed = raw.trim_start();
            let marker = ['`', '~'].into_iter().find_map(|c| {
                let run = trimmed.chars().take_while(|&x| x == c).count();
                (run >= 3).then_some((c, run))
            });
            match (fence, marker) {
                (Some((c, run)), Some((d, n)))
                    if c == d && n >= run && trimmed[n..].trim_matches([' ', '\t']).is_empty() =>
                {
                    fence = None;
                    true
                }
                (Some(_), _) => true,
                (None, Some(open)) => {
                    fence = Some(open);
                    true
                }
                (None, None) => false,
            }
        })
        .collect()
}

/// `text` with each code span (a run of backticks to the next run of the
/// same length) made one space, and the line breaks inside it kept. An
/// unclosed run stays as it is.
fn without_code_spans(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '`' {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        let run = chars[i..].iter().take_while(|&&c| c == '`').count();
        let close = (i + run..chars.len()).find(|&j| {
            chars[j] == '`'
                && chars[j..].iter().take_while(|&&c| c == '`').count() == run
                && (j == 0 || chars[j - 1] != '`')
        });
        if let Some(j) = close {
            out.push(' ');
            out.extend(chars[i..j].iter().filter(|&&c| c == '\n'));
            i = j + run;
        } else {
            out.extend(&chars[i..i + run]);
            i += run;
        }
    }
    out
}

/// `text` without backticks and asterisks, and each link `[x](target)` as
/// `x`: a code span's words still count (a number in backticks is named).
fn plain(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("](") {
        out.push_str(&rest[..=at]);
        let after = &rest[at + 2..];
        rest = after.find(')').map_or(after, |end| &after[end + 1..]);
    }
    out.push_str(rest);
    out.chars()
        .filter(|c| !matches!(c, '`' | '*' | '[' | ']'))
        .collect()
}

/// One word of a line: its text without the punctuation around it, and
/// whether punctuation ended it (a word after it is then not adjacent):
/// `,` for a list's comma.
struct Word<'a> {
    text: &'a str,
    stops: bool,
    comma: bool,
    /// It opens a parenthesis: `(3459:` is an aside, not the verb's object.
    aside: bool,
}

/// The words of `text`.
fn words(text: &str) -> Vec<Word<'_>> {
    const AROUND: &[char] = &[
        ',', '.', ';', ':', '(', ')', '!', '?', '"', '\'', '[', ']', '{', '}',
    ];
    text.split_whitespace()
        .filter_map(|raw| {
            let text = raw.trim_matches(AROUND);
            let end = raw.trim_end_matches([')', ']', '"', '\'']);
            let stops = end.ends_with([',', '.', ';', ':']);
            let comma = end.ends_with(',');
            let aside = raw.starts_with('(');
            (!text.is_empty()).then_some(Word {
                text,
                stops,
                comma,
                aside,
            })
        })
        .collect()
}

/// Whether `word` is all ASCII digits.
fn is_number(word: &str) -> bool {
    !word.is_empty() && word.bytes().all(|b| b.is_ascii_digit())
}

/// The four digits of a ticket number, `None` for any other word.
fn ticket_number(word: &str) -> Option<&str> {
    (word.len() == 4 && is_number(word)).then_some(word)
}

/// A range's first part (`3744` of `3744–3750`), or the word.
fn lead_of(word: &str) -> &str {
    word.split(['–', '-']).next().unwrap_or(word)
}

/// The number of `ADR-NNNN` (with anything after the digits, as `§2`).
fn adr_number(word: &str) -> Option<&str> {
    let digits = word.strip_prefix("ADR-")?.get(..4)?;
    is_number(digits).then_some(digits)
}

/// Every problem of `body` against `facts`, each naming its line.
pub fn check(body: &str, facts: &Facts) -> Vec<String> {
    let lines = lines(body);
    let mut problems = Vec::new();
    problems.extend(mentions(&lines));
    problems.extend(versions(&lines, facts));
    problems.extend(own_numbers(&lines, facts));
    problems.extend(gate_problems(&lines, facts));
    problems.extend(break_claims(&lines, facts));
    problems
}

/// A bare `@word` outside code (`AGENTS.md` rule 11): an `@` after no
/// letter, digit or `_`, before a letter or digit. GitHub mentions it.
fn mentions(lines: &[Line]) -> Vec<String> {
    let mut problems = Vec::new();
    for line in lines.iter().filter(|line| !line.code) {
        let chars: Vec<char> = line.outside_code.chars().collect();
        for (i, &c) in chars.iter().enumerate() {
            let before = i.checked_sub(1).map(|j| chars[j]);
            let after = chars.get(i + 1);
            if c == '@'
                && !before.is_some_and(|b| b.is_alphanumeric() || b == '_')
                && after.is_some_and(char::is_ascii_alphanumeric)
            {
                let name: String = chars[i + 1..]
                    .iter()
                    .take_while(|c| c.is_ascii_alphanumeric() || **c == '-')
                    .collect();
                problems.push(format!(
                    "{}: `@{name}` mentions a GitHub user (AGENTS.md rule 11): put it in \
                     backticks, or drop the `@`",
                    line.at()
                ));
            }
        }
    }
    problems
}

/// Words that may stand between a version's name and its number.
const FILLER: &[&str] = &[
    "is", "at", "to", "now", "stays", "stay", "moves", "moved", "raised", "becomes", "goes",
    "went", "from", "version", "=", "the", "of", "kept", "keeps", "remains", "bumped", "was",
    "still",
];

/// The versions a body may name: each one's name in prose, and the file
/// whose `pub const VERSION: u32` it is.
const CONTRACT: (&str, &str) = ("contract", "crates/cli/src/contract.rs");
const PACK: (&str, &str) = ("pack", "crates/assets/src/pack.rs");

/// The versions of `name` (`contract` or `pack`) a line names: the number
/// after `<name> version`, `<name>'s version`, `<name> stays`,
/// `<name>::VERSION`, or a bare `VERSION` on a line naming it and not the
/// other; of `38 → 39` or `from 38 to 39`, the last.
fn versions_named(plain: &str, name: &str) -> Vec<u32> {
    let words = words(plain);
    let lower_line = plain.to_ascii_lowercase();
    let other = if name == CONTRACT.0 {
        PACK.0
    } else {
        CONTRACT.0
    };
    let bare_is_ours = lower_line.contains(name) && !lower_line.contains(other);
    let possessive = format!("{name}'s");
    let path = format!("{name}::version");
    let mut found = Vec::new();
    for (i, word) in words.iter().enumerate() {
        let lower = word.text.to_ascii_lowercase();
        let next = words.get(i + 1).map(|w| w.text.to_ascii_lowercase());
        let named = (lower == name || lower == possessive)
            && !word.stops
            && matches!(next.as_deref(), Some("version" | "stays" | "is" | "at"));
        if !(named || lower == path || (word.text == "VERSION" && bare_is_ours)) {
            continue;
        }
        let start = i + 1;
        let mut j = start;
        while j < words.len()
            && j < start + 4
            && FILLER.contains(&words[j].text.to_ascii_lowercase().as_str())
        {
            j += 1;
        }
        let Some(mut claim) = words.get(j).and_then(|w| w.text.parse::<u32>().ok()) else {
            continue;
        };
        // `38 → 39`, `38 -> 39`, `38 to 39`: the last is the claim.
        while !words[j].stops && matches!(words.get(j + 1).map(|w| w.text), Some("→" | "->" | "to"))
        {
            let Some(next) = words.get(j + 2).and_then(|w| w.text.parse::<u32>().ok()) else {
                break;
            };
            claim = next;
            j += 2;
        }
        found.push(claim);
    }
    found
}

/// A contract or pack version named that isn't the head's, or the
/// contract's when it is more than `main`'s plus one.
fn versions(lines: &[Line], facts: &Facts) -> Vec<String> {
    let mut problems = Vec::new();
    let pairs = [
        (CONTRACT.0, facts.contract, facts.base_contract),
        (PACK.0, facts.pack, None),
    ];
    for (name, head, base) in pairs {
        let Some(head) = head else {
            continue;
        };
        for line in lines.iter().filter(|line| !line.code) {
            for named in versions_named(&line.plain, name) {
                if named != head {
                    problems.push(format!(
                        "{}: names {name} version {named}, but the head's `{name}::VERSION` \
                         is {head}",
                        line.at()
                    ));
                } else if let Some(base) = base
                    && head != base
                    && Some(head) != base.checked_add(1)
                {
                    problems.push(format!(
                        "{}: names {name} version {head}, but `main`'s is {base}: a break \
                         takes {} (ADR-0150)",
                        line.at(),
                        base + 1
                    ));
                }
            }
        }
    }
    problems
}

/// Words before an `ADR-NNNN` that make it this PR's own.
const ADR_BEFORE: &[&str] = &["add", "adds", "added", "new", "writes", "wrote"];
/// Words after an `ADR-NNNN` that make it this PR's own.
const ADR_AFTER: &[&str] = &[
    "new",
    "amends",
    "records",
    "extends",
    "supersedes",
    "replaces",
];
/// Words before which an `ADR-NNNN … records` is background (`as ADR-0038
/// records`).
const ADR_BACKGROUND: &[&str] = &["as", "what", "which", "where", "that", "per"];
/// Words before a ticket number that make it this PR's own.
const TICKET_BEFORE: &[&str] = &["wrote", "writes", "files", "filed", "completes", "closes"];
/// Words before `new ticket` that make it another's (`its new ticket`).
const SOMEONE_ELSES: &[&str] = &["its", "their", "whose", "his", "her"];
/// Words before `ticket(s)` and a number that make it this PR's own.
const TICKET_WORD_BEFORE: &[&str] = &[
    "new",
    "wrote",
    "writes",
    "adds",
    "added",
    "files",
    "filed",
    "closes",
    "completes",
];

/// The ADR and ticket numbers a line names as this PR's own; `first` says
/// it is the body's first line, where `Ticket NNNN` names the ticket the
/// PR completes.
fn own_in_line(plain: &str, first: bool) -> (Vec<String>, Vec<String>) {
    let words = words(plain);
    let lower: Vec<String> = words.iter().map(|w| w.text.to_ascii_lowercase()).collect();
    let mut adrs = Vec::new();
    let mut tickets = Vec::new();
    let adjacent = |i: usize| i > 0 && !words[i - 1].stops && !words[i].aside;
    for (i, word) in words.iter().enumerate() {
        if let Some(adr) = adr_number(word.text) {
            let before = adjacent(i) && ADR_BEFORE.contains(&lower[i - 1].as_str());
            let after = !word.stops
                && lower
                    .get(i + 1)
                    .is_some_and(|w| ADR_AFTER.contains(&w.as_str()))
                && !(i > 0 && ADR_BACKGROUND.contains(&lower[i - 1].as_str()));
            if before || after {
                adrs.push(adr.to_owned());
            }
            continue;
        }
        // A range's first number (`3744–3750`) opens it too.
        if ticket_number(lead_of(word.text)).is_none() {
            continue;
        }
        let opens = (first && i == 1 && matches!(words[0].text, "Ticket" | "Tickets"))
            || (adjacent(i) && TICKET_BEFORE.contains(&lower[i - 1].as_str()))
            || (adjacent(i)
                && matches!(lower[i - 1].as_str(), "ticket" | "tickets")
                && i >= 2
                && !words[i - 2].stops
                && TICKET_WORD_BEFORE.contains(&lower[i - 2].as_str())
                && !(i >= 3
                    && (SOMEONE_ELSES.contains(&lower[i - 3].as_str())
                        || lower[i - 3].ends_with("'s"))));
        if !opens {
            continue;
        }
        // A list of them: `3775, 3776 and 3777`, `3744–3750`.
        let mut j = i;
        loop {
            for part in words[j].text.split(['–', '-']) {
                if let Some(id) = ticket_number(part) {
                    tickets.push(id.to_owned());
                }
            }
            let next = match words.get(j + 1).map(|w| w.text) {
                Some("and") => j + 2,
                Some(_) if words[j].comma => j + 1,
                _ => break,
            };
            if words
                .get(next)
                .is_some_and(|w| ticket_number(lead_of(w.text)).is_some())
            {
                j = next;
            } else {
                break;
            }
        }
    }
    (adrs, tickets)
}

/// An ADR or ticket named as this PR's own that the diff doesn't add or
/// change.
fn own_numbers(lines: &[Line], facts: &Facts) -> Vec<String> {
    let mut problems = Vec::new();
    let first = lines
        .iter()
        .find(|line| !line.code && !line.raw.trim().is_empty())
        .map(|line| line.number);
    let changes = |folder: &str, id: &str| {
        facts.changed.iter().any(|path| {
            path.strip_prefix(folder).is_some_and(|rest| {
                let name = rest.rsplit('/').next().unwrap_or(rest);
                name.starts_with(&format!("{id}-"))
            })
        })
    };
    for line in lines.iter().filter(|line| !line.code) {
        let (adrs, tickets) = own_in_line(&line.plain, Some(line.number) == first);
        for adr in adrs.iter().collect::<BTreeSet<_>>() {
            if !changes("docs/adr/", adr) {
                problems.push(format!(
                    "{}: names ADR-{adr} as this PR's, but the diff adds or changes no \
                     `docs/adr/{adr}-…`",
                    line.at()
                ));
            }
        }
        for id in tickets.iter().collect::<BTreeSet<_>>() {
            if !changes("tickets/", id) {
                problems.push(format!(
                    "{}: names ticket {id} as this PR's, but the diff adds or changes no \
                     `tickets/…/{id}-…`",
                    line.at()
                ));
            }
        }
    }
    problems
}

/// A gates block: the paragraph that starts `**Local gates**`, its table
/// and the lines after it up to the next other paragraph.
struct Block {
    /// The index of its first line.
    start: usize,
    fast: bool,
    /// `--list`: what would run, not what ran.
    list: bool,
    /// Its lines' indices.
    lines: Vec<usize>,
}

/// The gates blocks of `lines`.
fn blocks(lines: &[Line]) -> Vec<Block> {
    let mut found = Vec::new();
    for (start, line) in lines.iter().enumerate() {
        if line.code || !line.plain.contains("Local gates") || !line.plain.contains("xtask gates") {
            continue;
        }
        let mut indices = vec![start];
        let mut in_paragraph = true;
        for (j, next) in lines.iter().enumerate().skip(start + 1) {
            let text = next.raw.trim();
            if next.code {
                break;
            }
            if text.is_empty() {
                in_paragraph = false;
            } else if !(in_paragraph
                || text.starts_with('|')
                || text.starts_with("CI only")
                || text.starts_with("The working tree differed"))
            {
                break;
            }
            indices.push(j);
        }
        found.push(Block {
            start,
            fast: line.plain.contains("gates --fast"),
            list: line.plain.contains("--list"),
            lines: indices,
        });
    }
    found
}

/// Whether `text` holds `name` as words of its own (case aside).
fn names(text: &str, name: &str) -> bool {
    let text = text.to_ascii_lowercase();
    let name = name.to_ascii_lowercase();
    text.match_indices(&name).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let after = text[at + name.len()..].chars().next();
        let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '_');
        !word(before) && !word(after)
    })
}

/// A table row's cells.
fn cells(row: &str) -> Vec<&str> {
    row.trim()
        .trim_matches('|')
        .split('|')
        .map(str::trim)
        .collect()
}

/// The gates' claims: "all gates", a block that leaves a gate out, and a
/// gate called passed that the block shows failed.
fn gate_problems(lines: &[Line], facts: &Facts) -> Vec<String> {
    let mut problems = Vec::new();
    let mut failed: BTreeSet<String> = BTreeSet::new();
    let mut in_block: BTreeSet<usize> = BTreeSet::new();
    let mut clean_block = false;
    for block in blocks(lines) {
        in_block.extend(&block.lines);
        let expected = if block.fast {
            &facts.fast_gates
        } else {
            &facts.all_gates
        };
        let mut rows = Vec::new();
        let mut prose = String::new();
        for &i in &block.lines {
            let text = lines[i].raw.trim();
            if text.starts_with('|') {
                rows.push(cells(text));
            } else {
                prose.push_str(&lines[i].plain);
                prose.push('\n');
            }
        }
        let mut block_failed = false;
        for row in &rows {
            let (Some(name), Some(result)) = (row.first(), row.get(2)) else {
                continue;
            };
            if result.contains("**failed**")
                || result.starts_with("failed")
                || result.starts_with("not run")
            {
                failed.insert(name.to_ascii_lowercase());
                block_failed = true;
            }
        }
        let missing: Vec<&str> = expected
            .iter()
            .filter(|gate| {
                !rows
                    .iter()
                    .any(|row| row.first().is_some_and(|cell| names(cell, gate)))
                    && !names(&prose, gate)
            })
            .map(String::as_str)
            .collect();
        let command = if block.fast {
            "cargo xtask gates --fast"
        } else {
            "cargo xtask gates"
        };
        if !missing.is_empty() {
            problems.push(format!(
                "{}: the `{command}` block leaves out {}: paste the block the command \
                 printed, with every gate's row",
                lines[block.start].at(),
                missing.join(", ")
            ));
        }
        clean_block |= missing.is_empty() && !block_failed && !block.list;
    }
    for (i, line) in lines.iter().enumerate() {
        if line.code {
            continue;
        }
        let lower = line.plain.to_ascii_lowercase();
        // In a code span it is a quoted term, not a claim.
        if !in_block.contains(&i) && line.outside_code.to_ascii_lowercase().contains("all gates") {
            let template = is_checklist(line.raw)
                && lower.contains("all gates in the run-gates skill pass")
                && clean_block;
            if !template {
                problems.push(format!(
                    "{}: says \"all gates\": name the gates that ran instead (paste \
                     `cargo xtask gates --fast`'s block; the ticket's criterion \"All \
                     gates in the `run-gates` skill pass\" may be ticked over a complete \
                     block with no failed row)",
                    line.at()
                ));
            }
        }
        // A row says its own result; the block's prose is a claim.
        let row = in_block.contains(&i) && line.raw.trim_start().starts_with('|');
        if !row && lower.contains("pass") {
            for gate in failed.iter().filter(|gate| names(&lower, gate)) {
                problems.push(format!(
                    "{}: calls `{gate}` passed, but the gates block shows it failed or \
                     not run",
                    line.at()
                ));
            }
        }
    }
    problems
}

/// Whether `raw` is a checklist item (`- [x] …`, `* [ ] …`).
fn is_checklist(raw: &str) -> bool {
    let text = raw.trim_start();
    let text = text
        .strip_prefix("- ")
        .or_else(|| text.strip_prefix("* "))
        .unwrap_or("");
    // The box, read by its characters: `[`, a mark or a space, `]`.
    let mut chars = text.chars();
    chars.next() == Some('[')
        && matches!(chars.next(), Some('x' | 'X' | ' '))
        && chars.next() == Some(']')
}

/// Whether a `Breaking:` line says there is none (`Breaking: none, …`).
fn says_none(line: &str) -> bool {
    let rest = line.strip_prefix("Breaking:").unwrap_or(line).trim_start();
    rest.split(|c: char| !c.is_alphanumeric())
        .next()
        .is_some_and(|word| word.eq_ignore_ascii_case("none"))
}

/// What a `Breaking:` line breaks, for comparing a body's line with the
/// notes': its crates and the first five words after them. A body may
/// shorten the line's end; a wrong crate or item still differs.
fn breaking_key(line: &str) -> String {
    let rest = line.strip_prefix("Breaking:").unwrap_or(line);
    let (crates, what) = rest.split_once(": ").unwrap_or((rest, ""));
    let words: Vec<&str> = what
        .split_whitespace()
        .take(5)
        .map(|word| word.trim_end_matches([',', '.', ';', ':']))
        .collect();
    format!("{}: {}", crates.trim(), words.join(" "))
}

/// "No break" over a ticket with a `Breaking:` line, and a `Breaking:`
/// line the notes don't hold.
fn break_claims(lines: &[Line], facts: &Facts) -> Vec<String> {
    let mut problems = Vec::new();
    let notes: BTreeSet<String> = facts.breaking.iter().map(|l| breaking_key(l)).collect();
    let tickets = facts.completes.join(", ");
    for line in lines.iter().filter(|line| !line.code) {
        let lower = line.raw.to_ascii_lowercase();
        let claims_none = lower.match_indices("no break").any(|(at, _)| {
            let rest = &lower[at + "no break".len()..];
            let before = lower[..at].chars().next_back();
            let word_ends = |rest: &str| !rest.starts_with(|c: char| c.is_alphanumeric());
            !before.is_some_and(char::is_alphanumeric)
                && (word_ends(rest) || rest.strip_prefix("ing").is_some_and(word_ends))
        });
        let text = line.raw.trim_start();
        let text = text.strip_prefix("- ").unwrap_or(text);
        let none_line = text.starts_with("Breaking:") && says_none(text);
        if (claims_none || none_line) && !facts.breaking.is_empty() {
            problems.push(format!(
                "{}: says there is no break, but ticket {tickets}'s notes have {} \
                 `Breaking:` line(s)",
                line.at(),
                facts.breaking.len()
            ));
        }
        if let Some(rest) = text.strip_prefix("Breaking:")
            && !rest.trim().is_empty()
            && !says_none(text)
            && !facts.completes.is_empty()
            && !notes.contains(&breaking_key(text))
        {
            problems.push(format!(
                "{}: this `Breaking:` line isn't in ticket {tickets}'s completion notes: \
                 copy it from there",
                line.at()
            ));
        }
    }
    problems
}

/// `git` in `repo`, its stdout.
fn git(repo: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(repo)
        .output()
        .map_err(|e| format!("git did not run ({e})"))?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(format!(
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

/// The base a run reads against: `base`, else `origin/main`, else `main`.
pub fn base_of(repo: &Path, base: Option<&str>) -> String {
    base.map_or_else(
        || {
            if git(repo, &["rev-parse", "--verify", "-q", "origin/main"]).is_ok() {
                "origin/main".to_owned()
            } else {
                "main".to_owned()
            }
        },
        str::to_owned,
    )
}

/// The facts of `head` against `base`, read with git in `repo`.
pub fn facts(repo: &Path, base: &str, head: &str) -> Result<Facts, String> {
    let range = format!("{base}...{head}");
    let status = git(
        repo,
        &["diff", "--name-status", "--no-renames", "-z", &range],
    )?;
    let mut facts = Facts::with_gates();
    let mut parts = status.split('\0').filter(|part| !part.is_empty());
    while let (Some(kind), Some(path)) = (parts.next(), parts.next()) {
        if kind.starts_with('D') {
            continue;
        }
        if kind.starts_with('A')
            && let Some(name) = path.strip_prefix("tickets/done/")
            && let Some((id, _)) = name.split_once('-')
        {
            let text = git(repo, &["show", &format!("{head}:{path}")])?;
            facts.completes.push(id.to_owned());
            facts.breaking.extend(
                crate::tickets::breaking_lines(&text)
                    .into_iter()
                    .filter(|line| !says_none(line))
                    .map(str::to_owned),
            );
        }
        facts.changed.push(path.to_owned());
    }
    let version = |rev: &str, file: &str| {
        git(repo, &["show", &format!("{rev}:{file}")])
            .ok()
            .and_then(|text| crate::contract::version_in(&text))
    };
    facts.contract = version(head, CONTRACT.1);
    facts.base_contract = version(base, CONTRACT.1);
    facts.pack = version(head, PACK.1);
    Ok(facts)
}

/// What the command was asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Options {
    /// The body's file, `-` for stdin.
    pub file: String,
    pub base: Option<String>,
    pub head: Option<String>,
}

impl Options {
    /// The options of `pr-body (<file> | -) [--base <rev>] [--head <rev>]`,
    /// or `None` when they don't fit.
    pub fn parse(args: &[String]) -> Option<Self> {
        let mut options = Options::default();
        let mut file = None;
        let mut rest = args.iter();
        while let Some(arg) = rest.next() {
            match arg.as_str() {
                "--base" => options.base = Some(rest.next()?.clone()),
                "--head" => options.head = Some(rest.next()?.clone()),
                flag if flag.starts_with("--") => return None,
                _ if file.is_some() => return None,
                path => file = Some(path.to_owned()),
            }
        }
        options.file = file?;
        Some(options)
    }
}

/// The problems of `body` on `head` against `base` in `repo`.
pub fn run(repo: &Path, body: &str, base: Option<&str>, head: Option<&str>) -> Vec<String> {
    let base = base_of(repo, base);
    match facts(repo, &base, head.unwrap_or("HEAD")) {
        Ok(facts) => check(body, &facts),
        Err(e) => vec![e],
    }
}

#[cfg(test)]
mod tests;

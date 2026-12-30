---
id: "3859"
title: "A CSV table loads in one pass over its text, and reads as a spreadsheet saves it: TRUE and FALSE, and rows left empty"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3859 — A CSV table loads in one pass, and reads as a spreadsheet saves it

## Context

Found by the audit of 2026-12-22, by reading `crates/assets/src/csv.rs`
(`Csv<T, R>`, 3805,
[ADR-0180](../../docs/adr/0180-a-games-own-tables-in-json-and-csv.md)).
Nothing was timed.

**The load is quadratic on a file of bad rows.** A good file's lines are
counted once since 3848. For each row of a wrong length, `csv_error` calls
`line`, which counts the `\n` bytes from the file's first byte. A table of R
such rows and S bytes scans about R × S / 2 bytes:

| Bad rows of 40 bytes | File | Bytes scanned today | After |
| ---------------- | ---- | ------------------- | ----- |
| 1,000 | 40 KB | 20 MB | 40 KB |
| 10,000 | 400 KB | 2 GB | 400 KB |
| 100,000 | 4 MB (the limit, `TEXT_MAX_BYTES`) | 200 GB | 4 MB |

At an assumed 1 GB/s that is 20 ms, 2 s and minutes. No table in this
repository is big enough to feel it: `Formats::standard()` doesn't
register `Csv`, and only its tests and the fuzz registry use it. It is
for games with big tables (3848 has a bench of 10,000 rows) and for a file a
player hands in. 3805 counts bytes on purpose, as the `csv` crate's
`Position::line` is one short after CRLF: keep that.

**Two things a spreadsheet saves are refused.** The module's first line
and ADR-0180 §4 say what a spreadsheet saves reads. The only test of it
(`csv/tests.rs:141`) adds a byte order mark and CRLF to lowercase text.

- `deserialize_bool` is `str::parse::<bool>` (`csv.rs:379`), so only
  `true` and `false` read. Excel, Google Sheets and LibreOffice save a
  true-or-false cell as `TRUE` or `FALSE` (general knowledge of the
  programs: step 1 checks it). Every row of such a table fails.
- A row whose cells were cleared can be saved as `,,,,`. It has the
  header's number of cells, so it reaches `R::deserialize` and fails on
  its first number.

**One wrong header gives an error per row.** When the header has a column
too few or too many, every row is "the row has 6 cells, the header 5".

`grep -rln csv tickets/done` finds no earlier fix of any of these.

Amended 2026-12-22 (audit): the guard covers every text loader with rows
or entries, not CSV alone, as the quadratic load is one of a class.

## Nick input

None.

## Scope

**In:**
- **The cursor for lines, for the errors too.** **From 3848 (done):** the
  cursor is `LineCounter` (`crates/assets/src/lines.rs`), and `read_rows`
  counts a good file's lines with it once. `csv_error` still calls `line`,
  which counts from the file's first byte, for each row of a wrong length:
  give it `read_rows`' counter. `repeated` calls `line` too, once, for a
  header that names a column twice, and an error of the header itself is
  before the first row: both take the same counter, and `line` goes. The rule of `start` (line
  ends and blank lines at the byte are skipped) stays, so every error
  keeps its line, and so does every row's line, which a `Table` keeps.
- **`TRUE` and `FALSE`**: a bool cell reads in any ASCII case. Anything
  else (`yes`, `1`) keeps today's message.
- **Empty rows**: a record whose every cell is empty after trimming is
  skipped, as the reader already skips a blank line.
- **One error for a wrong header**: when the file has two rows or more,
  no row has the header's number of cells and all have the same number,
  one error at the header's line replaces the row errors: `the header
  names 5 columns, and each of the 211 rows has 6 cells`. A file with
  any row that fits keeps an error per bad row.
- ADR-0180 §4 is amended, with the module docs and the CSV rules of
  `docs/formats.md`.
- A `Behaviour:` line in the completion notes for each: `TRUE` reads; a
  row type of only `Option` or `String` fields loses a row of empty cells
  it reads today, and so does a one-column table with a quoted empty
  cell; the header's error.

**Out (do not do):**
- Keeping each row's file and line in the asset (3848 did it).
- A sheet of a workbook (3852 reads it through this code).
- The repeated ids of `crates/assets/src/names.rs`: 3857 (done) took their
  scan of the source out.
- `yes`/`no`, dates, thousands separators or decimal commas.
- Reusing one record between rows, or a row that borrows its cells: a
  small constant, not worth the change.

## Implementation steps

1. Save the `Enemies` table of `csv/tests.rs`, with a true-or-false
   column and two rows cleared at its end, from whichever of the three
   programs is at hand. Keep the bytes as fixtures. When a program isn't
   at hand, write its fixture by hand and say so in a comment.
2. Give `csv_error` and `repeated` the `LineCounter` of `read_rows`, made
   before the header is read, and remove `line`.
3. Read a bool in any case, and skip the empty rows.
4. Collect the row-length errors, and replace them by the header's when
   the rule above holds.
5. Amend ADR-0180 §4, the module docs and `docs/formats.md`.

## Acceptance criteria

- [ ] A property over generated text (CRLF and LF, blank lines, quoted
      cells holding line ends, a byte order mark) gives, for every
      record, the line the old `line` function gives. The old function
      stays in the test module as the oracle.
- [ ] **Guard:** a test decodes a good table of 100,000 rows near the
      4 MiB limit, and one of the same size whose every row is bad. On
      today's code the bad one scans about 200 GB, as the good one did before 3848,
      so a return of the rescan can't finish the test; no clock is read.
- [ ] **Guard, the class:** one table test in `crates/assets/tests` loads a
      generated good file near `TEXT_MAX_BYTES` for each text kind that
      has rows or entries (CSV, names, language pack, dialogue, audio
      manifest), with no clock read: a loader that scans its text again
      for each entry can't finish it. No Callgrind step.
- [ ] Each fixture of step 1 reads equal to `table()`.
- [ ] `yes` in a bool column is still today's error, at its line.
- [ ] A header with a column missing over 3 rows gives one error, at the
      header's line; one good row among them gives an error per bad row.
- [ ] The completion notes have the `Behaviour:` lines and a `Guard:`
      line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-assets`' clippy and tests pass locally.

## Tests required

- Unit: `Lines` forward, asked twice for one place, and asked to go
  back; bools; empty rows in the middle and at the end; the header rule.
- Property: the lines against the old function.
- Integration: the spreadsheet fixtures; the two big tables; the table
  test over the text kinds.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*

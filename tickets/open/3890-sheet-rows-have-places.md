---
id: "3890"
title: "A table read from a workbook's sheet names the sheet and the row of a wrong reference"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: ["3852"]
nick_input: none
completed:
---

# 3890 — A table read from a workbook's sheet names the sheet and the row of a wrong reference

## Context

Left by 3848 ([ADR-0270](../../docs/adr/0270-tables-of-rows-keyed-by-id.md))
and 3852 (`sheet::Workbook<T, R>`), written side by side. A `Table<T>` read
by `Workbook` loads in a `TableSet`, but the format notes no places for its
rows (`DecodeCx::note_rows`, `crates/assets/src/format.rs`). So a wrong
reference in a sheet of 2,000 rows names the file alone, while the same
table saved as CSV names the line and the column. `Workbook`'s own errors
name the sheet, the row and the column already.

## Nick input

None.

## Scope

**In:**
- `Workbook` notes each row's number, as the spreadsheet counts it, and
  the sheet's name. `Rows` (`crates/assets/src/lines.rs`) and `Written`
  (`crates/assets/src/table.rs`) hold them.
- A wrong reference, an empty id and an id written twice name the sheet,
  the row and, for a reference, the column, in the words `Workbook`'s
  errors use.
- `Table::place` gives them: `Place` is `#[non_exhaustive]`, and gains the
  sheet's name. A row of a sheet is not a line, so `line` stays `None`.

**Out (do not do):**
- A cell's letter (`C14`): the column's header names it.

## Implementation steps

1. Read `crates/assets/src/sheet.rs`, `table/set.rs` (`unanswered`) and
   the ADR that 3852 adds for the workbook, which extends ADR-0180.
2. Note the rows, and show their places.

## Acceptance criteria

- [ ] A wrong reference in an XLSX and in an ODS sheet names the sheet,
      the row and the column.
- [ ] An id in both a sheet and a CSV file names both places.
- [ ] `table.place(id)` of a sheet's row gives the sheet and the row.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit and golden: each acceptance line above that names an error's text.
- Integration: a case beside `crates/assets/tests/it/rows.rs`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

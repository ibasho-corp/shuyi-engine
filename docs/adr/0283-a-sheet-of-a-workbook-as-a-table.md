# ADR-0283: A sheet of an XLSX or ODS workbook as a game's table: `sheet::Workbook<T, R>` over calamine, behind `workbook`, its unpacked size bounded before it is read

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3852
- **Extends:** ADR-0180 (a third table format beside JSON and CSV, which
  its alternatives left to a follow-up once a game asked)
- **Governs:** `crates/assets/src/sheet.rs`, `crates/assets/src/sheet/`

## Context

ADR-0180 gave a game's tables JSON and CSV and rejected XLSX and ODS
only because no game had asked. Wurmvor Idle asked (ticket 3852): its
designers keep data in workbooks, and ADR-0007 §3 says a game never
converts a common file before using it.

`calamine` 0.41 (MIT, pure Rust, `default = []`) reads both formats. It
was made to read a user's own documents, not untrusted bytes: it writes
out every repeated row and column of an ODS file as it opens it, up to a
dense range of 100 million cells, and a zip says nothing reliable about
what it unpacks to. ADR-0007 §5 asks every decoder for size limits.

## Decision

1. **`sheet::Workbook<T, R>`**, a `Format` (not a `TextFormat`), with
   `T: AssetKind + From<Vec<R>>` as `Csv` has, for a game's kinds only.
   `new()` is `xlsx`, `ods()` is `ods`, `named` a game's own. The file's
   content, not the id, says which it is.
2. **The feature `workbook`**, off by default, needs `csv`: a row is read
   by `csv.rs`'s own deserializer, so a cell means what it means there.
3. **The sheet** is chosen in the import settings (ADR-0057), section
   `table`: `sheet` (the first when empty) and `header_row` (from 0).
   `Formats::standard()` registers the section, never the format.
4. **Cells:** text is trimmed; a number is the shortest text that reads
   back to the same `f64`; a bool `true` or `false`; a formula its cached
   value; a date, time or error cell is refused. A column with an empty
   header, and a row with no value in the others, are not in the table.
5. **Limits, checked before calamine reads:** every file of the zip is
   unpacked and counted, 64 MiB in all; an ODS file's `content.xml` is
   walked first, and its repeats may make at most 1,048,576 cells and
   64 MiB of them. An XLSX sheet is read cell by cell, never as a dense
   range, with the same two limits on what is kept. The file itself is at
   most `DEFAULT_MAX_BYTES`.
6. Errors name the sheet, the row as the spreadsheet numbers it, and the
   column by its header. They carry no line: a workbook has none.

## Consequences

- A designer saves the workbook and the game reads it; a game that
  doesn't turn the feature on builds no `calamine`.
- A game that does is bigger (the ticket's notes give the bytes).
- A workbook is unpacked twice, and an ODS file's XML walked twice: the
  price of the limits.
- `zip` and `quick-xml` are named dependencies of `shuyi-assets` at
  calamine's versions; a calamine update moves all three.

## Alternatives considered

- **`worksheet_range` alone, trusting calamine's own cap.** 100 million
  cells is gigabytes, asked for by a few kilobytes.
- **A reader of our own.** The two formats' cell types, shared strings
  and styles are calamine's work, well used.
- **The sheet written out as CSV text and read by `Csv`.** Errors would
  name the CSV's lines, not the sheet's rows.
- **Feature-free support in `csv`.** Every game with a CSV table would
  carry a zip and an XML reader.

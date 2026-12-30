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

`calamine` (MIT, pure Rust, `default = []`) reads both formats. It was
made to read a user's own documents, not untrusted bytes: it writes out
every repeated row and column of an ODS file as it opens it, up to a
dense range of 100 million cells, and a zip says nothing reliable about
what it unpacks to. ADR-0007 §5 asks every decoder for size limits.

Its newer releases don't build for the web here. 0.39 and up add `cfb`
(so `web-time`), and `zip` 9.1 and up depends on `getrandom` with
`wasm_js`: either puts `wasm-bindgen` imports in the build, which the
macroquad loader can't supply. 0.36 (`zip` 8.6) reads ODS XML with an
element left open for ever. 0.38.0 is what is left: `calamine` `~0.38`,
`zip` `~9.0`.

0.38.0 has an advisory, RUSTSEC-2026-0628: crafted `.xls`, `.xlsb` and
`.ods` files make its readers panic or allocate without bound, fixed in
0.39. It is ignored in `deny.toml` because nothing it names is reachable
through this format: the two binary readers are never called (a file
that is not a zip is refused first), and of the `.ods` reader it names
the repeat and space counts, which decision 5 bounds. A game that turns
the feature on and runs its own `cargo deny` sees the advisory and needs
the same ignore.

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
   back to the same `f64`; a bool `true` or `false`; a formula its
   cached value; a date, time or error cell is refused (`calamine` reads
   an ODS error cell as the text it shows, so the XML walk says where
   they are). A column with an empty header, and a row with no value in
   the others, are not in the table.
5. **Limits, checked before calamine reads:** every XML file of the zip
   is whole and its cell references are within the grid (0.38 overflows
   past it); every file of the zip is unpacked and counted, 64 MiB in
   all; an ODS file's `content.xml` is walked first, and its repeats may
   make at most 1,048,576 cells and 64 MiB of them, every space a `text:s`
   asks for counted. An XLSX sheet is
   read cell by cell, never as a dense range, with the same two limits
   on what is kept. The file itself is at most `DEFAULT_MAX_BYTES`.
6. Errors name the sheet, the row as the spreadsheet numbers it, and the
   column by its header. They carry no line: a workbook has none.

## Consequences

- A designer saves the workbook and the game reads it; a game that
  doesn't turn the feature on builds no `calamine`.
- A game that does is bigger (the ticket's notes give the bytes).
- A workbook is unpacked twice, and an ODS file's XML walked twice: the
  price of the limits.
- `zip` and `quick-xml` are named dependencies of `shuyi-assets` at
  calamine's versions; a calamine update moves all three. A CI step fails
  if the feature brings `wasm-bindgen` into a web build, so an update that
  would is seen.

## Alternatives considered

- **`worksheet_range` alone, trusting calamine's own cap.** 100 million
  cells is gigabytes, asked for by a few kilobytes.
- **A reader of our own.** The two formats' cell types, shared strings
  and styles are calamine's work, well used.
- **The sheet written out as CSV text and read by `Csv`.** Errors would
  name the CSV's lines, not the sheet's rows.
- **Feature-free support in `csv`.** Every game with a CSV table would
  carry a zip and an XML reader.

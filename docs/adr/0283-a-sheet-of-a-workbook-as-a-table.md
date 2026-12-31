# ADR-0283: A sheet of an XLSX or ODS workbook as a game's table: `sheet::Workbook<T, R>`, a reader of our own over zip and quick-xml, behind `workbook`, and `flate2` kept to one backend

- **Status:** Accepted
- **Date:** 2026-12-30
- **Related tickets:** 3852
- **Extends:** ADR-0180 (a third table format beside JSON and CSV, which
  its alternatives left to a follow-up once a game asked)
- **Governs:** `crates/assets/src/sheet.rs`, `crates/assets/src/sheet/`, `deny.toml`

## Context

ADR-0180 gave a game's tables JSON and CSV and rejected XLSX and ODS
only because no game had asked. Wurmvor Idle asked (ticket 3852): its
designers keep data in workbooks, and ADR-0007 §3 says a game never
converts a common file before using it.

The ticket named `calamine`, the usual crate for it. It was built, and
can't land:

- Every version turns on `zip`'s `deflate`, and with it `flate2`'s
  `zlib-rs` backend. Cargo unites features over a build, so every PNG of
  the workspace is then written by another compressor: 19 tests of
  snapshots and fixtures failed, and only in a build of the whole
  workspace, so no blessed picture could satisfy both. A game that turned
  the feature on would write other bytes than one that didn't.
- 0.39 and up put `wasm-bindgen` imports in a web build, which the
  macroquad loader can't supply; 0.38 has RUSTSEC-2026-0628 (crafted
  files panic or exhaust memory).
- It was made for a user's own documents, not untrusted bytes: a second
  walk of the XML had to bound its repeats, references and nesting before
  it read (ADR-0007 §5).

A table needs little of either format: one sheet, its values, no styles
but whether a number is shown as a date.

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
   cached value; a date, time or error cell is refused, as is one that
   doesn't hold what its type says. A column with an empty header, and a
   row with no value in the others, are not in the table.
5. **The reader is ours**, written from ECMA-376 and OpenDocument 1.3,
   over `zip` (the archive), `flate2` on `miniz_oxide` (its backend) and
   `quick-xml` (the XML's tokens). It reads only the files the sheet
   needs: for XLSX the package's relationships, the workbook, the shared
   strings, the styles and the sheet; for ODS `content.xml`.
6. **Limits, held as it reads:** those files unpack to at most 64 MiB
   together, whatever the zip says of their size; at most 1,048,576 cells
   with a value and 64 MiB of their text are kept, each repeat of a row
   or cell and each space an ODS `text:s` asks for counted; a cell with a
   value is within the grid (1,048,576 rows, 16,384 columns); XML nests
   256 deep at most, has no document type, and no entity but XML's own
   five and character references. The file itself is at most
   `DEFAULT_MAX_BYTES`.
7. Errors name the sheet, the row as the spreadsheet numbers it, and the
   column by its header. They carry no line: a workbook has none.
8. **`flate2` has one backend, `miniz_oxide`, in every build:**
   `deny.toml` bans the features that turn on another, and CI checks it
   with every feature of the workspace on. A dependency that needs one is
   not taken, or is given the feature set that doesn't.

## Consequences

- A designer saves the workbook and the game reads it; a game that
  doesn't turn the feature on builds none of the reader.
- A game that does is bigger (the ticket's notes give the bytes).
- We keep a reader: about 800 lines with their comments. What it doesn't read it refuses,
  but for one thing: an escape `_xHHHH_` in an XLSX string, which Excel
  writes for a control character, stays as it is written.
- `zip` stays at `~9.0`: from 9.1 it puts `wasm-bindgen` in a web build.
  A CI step fails if the feature brings it, so an update that would is
  seen.

## Alternatives considered

- **`calamine`, and the engine's PNG files written by `fdeflate`.** Every
  picture blessed once, to keep a dependency with an advisory that can't
  be updated for the web.
- **`zlib-rs` on in every build that writes a PNG.** Games that read no
  workbook would grow for it (`AGENTS.md` rule 13).
- **The zip's directory read by us too, over `miniz_oxide`.** Not needed:
  `zip` without its `deflate` feature leaves `flate2` alone.
- **The sheet written out as CSV text and read by `Csv`.** Errors would
  name the CSV's lines, not the sheet's rows.
- **Feature-free support in `csv`.** Every game with a CSV table would
  carry a zip and an XML reader.

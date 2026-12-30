---
id: "3852"
title: "A game reads one sheet of a spreadsheet workbook (XLSX or ODS) as its table, behind a feature"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3852 — A game reads one sheet of a spreadsheet workbook as its table

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose
   design data starts in spreadsheets, many of them workbooks players
   and designers already keep. Its use today is an import made before
   the game runs: someone exports each player sheet to CSV by hand, for an
   import tool it plans (`examples/import.rs`, its
   `docs/architecture.md`, §15).
   The game loads no workbook as it runs. The request is this engine
   ticket.
2. **The job:** a designer edits a sheet of a workbook and saves it; the
   game reads that sheet's rows as it reads a CSV's, with errors naming
   the sheet, row and column.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** ADR-0180 lets a game keep its own tables in
   JSON and CSV, and rejected XLSX and ODS only because "No game asked;
   a follow-up can add one the same way" (its *Consequences*, line 169).
   A game asks now. ADR-0007 §3 says standard files always load and a
   game never converts a common file before using it: exporting to CSV
   by hand each time is the conversion it rules out.
5. **An example from another genre:** a tycoon game's economy tuned in a
   workbook; a card game's card list kept by a designer in a
   spreadsheet.

## Nick input

None.

## Open questions

- Q1 [fact] Which `calamine` builds with defaults off and on wasm32? | default: checked and recorded by the worker | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] What are the `.meta` fields? | default: `sheet`, `header_row` | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q2) How does a float cell become text? | default: the shortest round-trip text | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] (needs Q2) Bool, empty, date and error cells? | default: text, empty, refused, refused | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] How does a game turn it on? | default: the feature, and registering it as `Csv` | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `shuyi_assets::sheet::Workbook<T, R>`, behind a `workbook` cargo
  feature of `shuyi-assets`, **off by default** (`AGENTS.md` rule 13:
  it makes a game bigger; the completion notes give the size a game
  grows by with it on, measured with `cargo xtask` size tooling or a
  release export's bytes).
- It uses `calamine` with its default features off. Its license (MIT)
  and its dependencies' are checked by `cargo deny check licenses` and
  the dependency budget, and the check is written in the completion
  notes.
- One sheet, chosen in the file's `.meta` (the sheet's name and the
  header row), is read as `Csv`-style rows of flat cells (ADR-0180's
  cell rules). Errors name the sheet, the row and the column.
- A formula cell is read as its cached value; formulas are never
  evaluated.
- It follows ADR-0007: a `Format`, its fuzz-style test, a determinism
  fixture as a row in `shuyi_assets::golden` (`<kind>: xlsx` and
  `<kind>: ods`), and its fuzz registry entry (ADR-0172).
- It is never registered for the engine's own kinds (ADR-0180 §1).
- An ADR line extending ADR-0180 (a new section, or an amendment note
  at its top).

- **Settled by the cold read:**
  - The worker picks the `calamine` version whose xlsx and ods readers build with default features off and on wasm32, and records the version, its license check and the size in the notes.
  - The `.meta` holds `sheet` (the first sheet if absent) and `header_row` (0 if absent).
  - A number cell becomes the shortest text that reads back to the same `f64`, then goes through the cell rules, so 3847's `Dec` reads it exactly as written.
  - A bool cell is `true` or `false`, an empty cell is empty text, and a date or error cell is refused with its sheet, row and column.
  - A game turns the feature on in its `Cargo.toml` and registers the format as it does `Csv`.

**Out (do not do):**
- Writing workbooks.
- Evaluating formulas.
- Reading several sheets into one kind.

**Estimated size:** about 900 lines (code 350, tests 350, docs 200).

## Implementation steps

1. Read ADR-0180, `crates/assets/src/csv.rs` and ADR-0007.
2. Add `calamine` behind the feature; run `cargo deny check` and the
   dependency budget.
3. Write `Workbook<T, R>` over `Csv`'s row reading.
4. Add the `.meta` settings, the golden rows and the fuzz entry.
5. Amend ADR-0180, and add a section to the book's data chapter.

## Acceptance criteria

- [x] A fixture `.xlsx` and a fixture `.ods` of the same rows read to the same values as the fixture's CSV.
- [x] A cell of the wrong type is an error naming the sheet, the row and the column.
- [x] A formula cell reads its cached value.
- [x] A build without the `workbook` feature has no `calamine` in its tree (`cargo tree`).
- [x] The completion notes give the license check and the size a game grows by with the feature on.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the sheet choice, the header row, an empty sheet, a missing
  sheet.
- Fuzz-style: decode of arbitrary bytes (ADR-0007).
- Golden: both fixtures' hashes, on wasm32 too.

## Completion notes

`shuyi_assets::sheet::Workbook<T, R>` behind the `workbook` feature, off
by default (ADR-0283), with `SheetSettings` (`sheet`, `header_row`), two
golden rows, fuzz entries, fixtures and a CI step that fails if the
feature brings `wasm-bindgen` into a web build.

- **`calamine` 0.38.0**, default features off, with `zip` 9.0.5 and
  `quick-xml` 0.42.0. Not newer: 0.39 and up add `cfb` (so `web-time`)
  and `zip` 9.1 and up `getrandom` with `wasm_js`, and either puts
  `wasm-bindgen` imports in a web build.
- **Advisory, Nick should know:** 0.38.0 has RUSTSEC-2026-0628
  (crafted `.xls`, `.xlsb` and `.ods` files panic or exhaust memory),
  fixed in 0.39. `deny.toml` now ignores it: the two binary readers are
  never called, and the `.ods` counts it names are bounded before
  `calamine` reads. A game that turns the feature on sees it in its own
  `cargo deny`.
- **License check:** `cargo deny check` passes. `calamine`, `zip` and
  `quick-xml` are MIT; the other new crates (`atoi_simd`, `codepage`,
  `debug_unsafe`, `fast-float2`, `typed-path`) MIT or Apache-2.0, and
  `zopfli` Apache-2.0. `tools/layers.ron` allows the three named ones.
- **Size:** a game grows by 707,281 bytes with both formats registered:
  a stripped release `wasm32-unknown-unknown` program that loads a CSV
  table, built without and with them, uncompressed.
- Without the feature `cargo tree -p shuyi-assets` has no `calamine`.
- The fixtures are written by `make.py`; no spreadsheet program saved
  them.
- **Deviation:** the XML walk does more than count. It refuses what
  `calamine` 0.38 can't read safely (a reference past the grid, an
  element left open, a cell within a cell) and says where the ODS error
  cells are, which `calamine` reads as their text.

Size: 2,050 counted lines, over 1,500: the code (about 880) needs its tests, which are half, and neither format is of use without the other.

Behaviour: none. A new format behind a new feature.
Skills: none, no skill lists the formats a game's table may be in but the
private files' leak check, which reads text files only.
Guides: none, no direction, module or move.

Follow-ups: none

---
id: "3852"
title: "A game reads one sheet of a spreadsheet workbook (XLSX or ODS) as its table, behind a feature"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] A fixture `.xlsx` and a fixture `.ods` of the same rows read to the same values as the fixture's CSV.
- [ ] A cell of the wrong type is an error naming the sheet, the row and the column.
- [ ] A formula cell reads its cached value.
- [ ] A build without the `workbook` feature has no `calamine` in its tree (`cargo tree`).
- [ ] The completion notes give the license check and the size a game grows by with the feature on.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the sheet choice, the header row, an empty sheet, a missing
  sheet.
- Fuzz-style: decode of arbitrary bytes (ADR-0007).
- Golden: both fixtures' hashes, on wasm32 too.

## Progress

**Done (committed as work in progress):** `sheet::Workbook` and
`SheetSettings` behind `workbook`, its tests, fixtures (`make.py`; no real
spreadsheet program saved them), golden rows, fuzz entries, docs, the book
paragraph, ADR-0283, a CI step in `ci.yml`'s `wasm` job (no `wasm-bindgen`
in a web build), and the move to `calamine` 0.38.0, `zip` 9.0.5,
`quick-xml` 0.42 with new XML checks (`part` in `sheet/book.rs`).

**State:** clippy of `shuyi-assets` (all features) is clean; its lib tests
give 1441 passed, **1 failed**:
`an_ods_cell_reads_and_refuses_as_an_xlsx_cell_does`. `calamine` 0.38
reads an ODS error cell as the text `#N/A` (`ods.rs`, about line 732), so
it isn't refused. The `it` and doc tests weren't reached.

**Next:**
1. Refuse ODS error cells: in `walk`, note the (row, column) of each cell
   whose `calcext:value-type` or `office:value-type` is `error`, per table
   that has a `table:name` (of two of one name, `calamine` keeps the
   last), and in `ods()` `keep` each as `DataRef::Error` after the values.
   Test it with repeated rows and columns.
2. Rerun the broken-XML proptest with about 100,000 cases under a
   `timeout`, for hangs and panics (only 0.41 was stressed cleanly).
3. Measure the size again (on 0.36 it was +535,781 bytes of wasm), then
   `cargo deny check`, and `cargo tree` without the feature.
4. ADR-0283 and the comment in `crates/assets/Cargo.toml` still say
   0.41 or nothing: say why 0.38 (below), and check ADR-0283's claims
   about `calamine`'s limits against 0.38.
5. Then the `work-ticket` steps: completion notes, `gates --fast`, the
   `check-*` commands, `api`, `api-text --check`, `docs-rules`, rustdoc,
   the pull request.

**Versions, which the branch doesn't show:**
- 0.39 and up add `cfb` (so `web-time`), and `zip` 9.1 and up makes
  `getrandom` (`wasm_js`) a hard dependency: either puts `wasm-bindgen`
  imports in the web build, which the macroquad loader can't supply.
- 0.36.1 (`zip` 8.6) looped for ever on ODS XML with an element left
  open, and panicked on overflow in a cell reference (`xlsx/mod.rs`,
  `get_row_and_optional_column`; 0.38 has the same code, which `in_grid`
  guards). The `proptest-regressions` file is that case.

**Other runs:**
- Lands after 2247 (`csv.rs`, the book page, which is near its size cap).
- 3784 (PR 1208) has `ci.yml`'s templates job; this adds a `wasm` step.
  3613 (PR 1209) has `tests/it/main.rs`; this edits `tables.rs` only.
  Both were told. 4628 was told this edits `assets-and-formats.md`.
- 3848, 4174 (the book page) and 2437, 3393 (`Cargo.lock`) also touch
  shared files and weren't told (finished or no live worker).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

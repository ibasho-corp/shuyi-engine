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

**Built, but not landable as this ticket is written.** PR 1216 (draft,
red) holds the work at 508e805; 5f8ea35 (not pushed) fixes the two
mutants CI missed in `in_grid`.

**Blocker:** every `calamine` enables `zip`'s `deflate`, so `flate2`'s
`zlib-rs` backend. In a workspace build that changes the bytes of every
PNG the engine writes: 19 tests fail (18 `*.snap.png` and the PNG
fixtures of `shuyi-cli`, `shuyi-ui` and the examples), in CI's `test`,
`determinism` and `mutants` jobs. A test of one crate still passes, so
blessing the snapshots can't work. A game with the feature on gets the
new bytes too. With it, 0.39 and up don't run on the web, and 0.38 has
RUSTSEC-2026-0628 (ignored in `deny.toml` on this branch).

**Ways on, one to choose:**
1. A reader of our own over `zip` (feature `deflate-flate2` only) and
   `quick-xml`, in place of `calamine` (recommended: no backend switch,
   no advisory, no web problem; the public API, tests, fixtures and docs
   stay). It changes this ticket's Scope and ADR-0283.
2. The engine's PNG encoders stop using `flate2` (`fdeflate`), and every
   picture is blessed once. Keeps `calamine` and the advisory.
3. `flate2`'s `zlib-rs` on for every build with PNGs: adds size to games
   that don't turn the feature on (`AGENTS.md` rule 13).

**After that:** `cargo nextest run --workspace` and `-p xtask` (the
`run-gates` list missed both failures), then the completion notes (draft
in 508e805's copy of this ticket under `tickets/done/`), the PR body,
and `@coderabbitai review` once (ADR-0233).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

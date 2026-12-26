---
id: "3805"
title: "CSV tables: Csv<T, R> as a format of a game's own data kinds, beside Ron<T> and Json<T>, behind a feature"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["2230"]
nick_input: none
completed: 2026-11-30
---

# 3805 — CSV tables for a game's own kinds

## Context

Split from 2230 for its size: 2230's own **Size** line said `Csv<T, R>`
goes to a follow-up past about 600 lines, and the two together were
1,903 counted lines. 2230 shipped `json::Json<T>` and
[ADR-0180](../../docs/adr/0180-a-games-own-tables-in-json-and-csv.md),
whose §4 decides this format. Designers balance numbers in a spreadsheet,
which saves CSV; Unreal imports Data Tables from CSV, and Bevy's
`bevy_common_assets` reads CSV too (2230's Context).

**The code is written**, and its PR is stacked on 2230's: branch
`t3805-csv-tables`, on `t2230-json-csv-tables`. Branch
`t3803-csv-tables` (commit `4fffd497`, on `be801065`) holds 2230's whole
work before the split, CSV included, every test passing then: `crates/assets/src/csv.rs`, its tests in
`crates/assets/src/csv/tests.rs`, and the CSV parts of `tests/it/tables.rs`,
`fuzz.rs`, `format/builtin_tests.rs`, `format/golden_tests.rs`,
`tests/golden/formats.ron`, `Cargo.toml`, `tools/layers.ron`,
`tools/exhaustive.ron`, `crates/xtask/src/api.rs` and its tests, and the
docs. Take the CSV parts from it onto `main`; the JSON parts are on
`main` already.

Two facts found while writing it (ADR-0180's Context):

- the `csv` crate's deserializer reads a nested struct or list field as
  *the rest of the row* (`deserialize_struct` and `deserialize_seq` visit
  the record's remaining cells), so there is no error kind to map for
  one. `csv.rs` reads records with the crate and deserializes each row
  through a row and cell deserializer of its own, which refuses nesting
  with `csv::NESTED` and knows each column's header;
- `csv`'s `Position::line` is one short for every record after a CRLF
  line end. `csv.rs` counts lines from the record's byte offset instead.

## Nick input

None.

## Scope

**In:**
- **`shuyi_assets::csv::Csv<T, R>`** (`crates/assets/src/csv.rs`;
  `#[cfg(feature = "csv")] pub mod csv;` in `lib.rs`), behind a feature
  `csv = ["std", "dep:csv"]`, off by default, as ADR-0180 §4 says:
  - the `csv` crate 1.x, `optional = true`: Unlicense OR MIT, and
    `csv-core` the same; checked with `cargo deny check` and `cargo deny
    --all-features check licenses` on the branch. A game that turns it on
    builds those two crates; `memchr`, `itoa`, `ryu` and `serde` are in
    the lock already;
  - `Csv::new()` (`csv`), `Csv::tsv()` (`tsv`, tab-separated) and
    `Csv::named(id, extensions, delimiter)`; a private
    `PhantomData<fn() -> (T, R)>` field, `Default`, `Debug` by hand;
    listed `private` in `tools/exhaustive.ron`;
  - `T: AssetKind + From<Vec<R>>`, `R: DeserializeOwned + 'static`; a
    header row then one row per record, read by the header's names; flat
    cells only, trimmed (`Trim::All`); every bad row an error at its line
    naming the column's header; a short or long row and a repeated
    header each an error at their line; a byte-order mark and CRLF read;
    `max_bytes` is `TEXT_MAX_BYTES`; no `Encode`.
- `csv` in the docs.rs list of `crates/assets/Cargo.toml`, the `fuzz`
  feature's list, the self dev-dependency's features, `API_CRATES`
  (`crates/xtask/src/api.rs`) and `CONFIGURATIONS` in its tests, and
  `tools/layers.ron`'s `shuyi-assets` list.
- **Tests:** `csv/tests.rs` as on the branch; in `tests/it/tables.rs`, a
  `From<Vec<Item>>` for `Items`, an `items.csv` fixture (a byte-order
  mark and CRLF, as a spreadsheet saves it) read to the same value as the
  RON and JSON ones, and the bake test over it too.
- **Fuzz and golden:** `Csv<Table, TableRow>` in `fuzz::registry()` and
  its row in `GAMES`; a `table: csv` row in
  `crates/assets/tests/golden/formats.ron` (it equals `table: ron`'s) from
  `format/golden_tests.rs`, with `TableRow` in `builtin_tests.rs`.
- **Docs:** `docs/formats.md`'s row for `csv::Csv<T, R>` in the table of
  formats a game registers; its section *Tables in JSON* becomes *Tables
  in JSON and CSV*, with the table written three ways and the CSV rules
  (as on the branch); the book's paragraph in
  `site/content/learn/book/assets-and-formats.md` names CSV too.
- **Either order with 2515:** if 2515 is done, `Csv<T, R>` implements
  `TextSchema` for `R: JsonSchema` (the schema of one row; its
  description says the file is a header row then one row per line), when
  both the `schema` and `csv` features are on. If not, 2515 does it.

**Out (do not do):**
- a CSV writer (no `Encode`);
- CSV for the engine's own kinds;
- a language pack in CSV (2227, parked);
- the `no_std` build: `csv` needs `std`.

**Estimated size:** about 1,150 lines (code 540, tests 500, docs 110),
counted from the branch.

**Split:** past 1,300 lines, split off `Csv::tsv` and `Csv::named`'s
delimiter (a comma only here), with their tests, into a new ticket.

## Implementation steps

1. Read ADR-0180, `crates/assets/src/json.rs` and `tests/it/tables.rs` on
   `main`, then `git diff be801065 t3803-csv-tables` for the CSV parts.
2. Bring them over (`git checkout t3803-csv-tables --
   crates/assets/src/csv.rs crates/assets/src/csv/tests.rs`, and the
   other files' CSV hunks by hand).
3. Run `cargo deny check` and `cargo deny --all-features check licenses`,
   update `fuzz/Cargo.lock` (`cargo metadata` in `fuzz/`).
4. Do the either-order clause if 2515 is done.
5. Write the docs; run the gates.

## Acceptance criteria

- [x] One table kind reads the same value, written out in the test, from
      fixtures in RON, JSON and CSV.
- [x] A CSV file with two bad rows gives two errors, each with its line
      and the column's header.
- [x] A short row, a repeated header and a nested field each give their
      own error with a line.
- [x] A CSV file saved by a spreadsheet (a byte-order mark, CRLF line
      ends) reads, and its errors' lines are right after CRLF.
- [x] Random bytes, and text shaped like a CSV file, never panic the
      format (property test).
- [x] A table baked from CSV equals its source: `Bake::check` returns no
      error.
- [x] `Formats::standard()` registers no `csv` or `tsv` format (the test
      in `json.rs` already checks the ids).
- [x] `docs/formats.md` has the row and the section "Tables in JSON and
      CSV".
- [x] `cargo deny check` and `cargo deny --all-features check licenses`
      pass.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`csv/tests.rs`): each feature on a small fixture; a bad cell, a
  short row, a long row, a repeated header, a nested field (a struct, a
  list, a variant with data), two bad rows; a byte-order mark and CRLF
  line ends; `Csv::tsv` and a delimiter of its own; every flat cell type.
- Property: random bytes and CSV-shaped text never panic.
- Integration (`tests/it/tables.rs`): the one table in three formats;
  the bake test from CSV.

## Completion notes

`csv::Csv<T, R>` ships, behind the `csv` feature (off by default, needs
`std`), as ADR-0180 §4 says. It is a stacked PR on 2230's (#733): the
code was written and tested with 2230, and moved here unchanged when
2230 split for size (the `work-ticket` skill: a split keeps finished
work).

- `crates/assets/src/csv.rs` and its tests (`csv/tests.rs`): records read
  with the `csv` crate, each row through a row and cell deserializer of
  the module's own, which names each error's column by its header and
  refuses a nested field with `csv::NESTED`. Lines are counted from each
  record's byte offset, since the crate's `Position::line` is one short
  after CRLF (worked around here, no upstream report, `AGENTS.md` rule
  12).
- `tests/it/tables.rs` reads one kind from RON, JSON and CSV (the CSV
  fixture has a byte-order mark and CRLF), and bakes it from JSON and CSV.
- `Csv<Table, TableRow>` is in the fuzz registry, and the golden row
  `table: csv` equals `table: ron`'s.
- The `csv` feature is in docs.rs' list, the `fuzz` feature's list, the
  self dev-dependency, `API_CRATES` and the API test's `CONFIGURATIONS`;
  `tools/layers.ron` lists `csv` for `shuyi-assets`, and
  `tools/exhaustive.ron` lists `csv::Csv` as `private`. `Cargo.lock` and
  `fuzz/Cargo.lock` gain `csv` and `csv-core` (and `ryu` in the fuzz
  crate's).
- Docs: `docs/formats.md`'s row and the section *Tables in JSON and CSV*,
  and the book's paragraph names CSV.

**Deviations:**

- 2515 is not done, so the schema clause stays 2515's: its clause now
  says `Csv<T, R>` is there.
- `Csv::tsv` and the delimiter of `Csv::named` stay: the PR is well
  under the split point.

Follow-ups: none

Game: nothing to adopt, the feature is off by default and the game keeps
its RON tables.

No break: new items behind a new feature, off by default.

Book: the assets chapter's paragraph names CSV.

Skills: none, no skill of the pack registers a game's table format.

Formats: `docs/formats.md`, its row and *Tables in JSON and CSV*.

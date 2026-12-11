# ADR-0180: A game's own tables in JSON and CSV: `Json<T>` and `Csv<T, R>` beside `Ron<T>`, behind features, never for the engine's kinds

- **Status:** Accepted
- **Date:** 2026-11-29
- **Related tickets:** 2230 (this, and `Json<T>`); 3805 (`Csv<T, R>`,
  split from 2230 for size); 2515 (each kind's schema, which gives these
  two theirs); 2227 (a language pack in CSV, parked, not this)
- **Extends:** ADR-0019 §7 (what is standard: a game's own data table)
- **Governs:** `crates/assets/src/json.rs`, `crates/assets/src/csv.rs`,
  `crates/assets/src/ron.rs`, `crates/assets/Cargo.toml`

## Context

ADR-0019 §7 made `ron::Ron<T>` the format of a game's own data table, and
the only one. ADR-0007 §3 says a game never converts a common file before
using it, and for a game's data that held only for RON.

The comparison with other engines (`docs/decisions.md`, 2026-10-20)
found the gap. Unreal imports Data Tables from CSV and JSON, and Bevy's
`bevy_common_assets` reads a game's types from JSON, CSV and more.
Designers balance numbers in a spreadsheet, which saves CSV, and web tools
and agents write JSON well. The end goal of 2026-10-19 is an agent that
writes a game's data in the format it knows best.

What was there to build on:

- `serde_json` 1.0.154 was in `Cargo.lock` already, for `shuyi-cli`, with
  all of its dependencies. It builds with `alloc` alone.
- The `csv` crate (1.4, Unlicense OR MIT) reads through `std::io`. Its
  deserializer reads a nested struct or list field as *the rest of the
  row*: its `deserialize_struct` and `deserialize_seq` visit the record's
  remaining cells. So it gives no single error kind for a nested field.
- `csv`'s `Position::line` is one short for every record after a CRLF
  line end: it ends a record at the `\r` and counts the `\n` into the
  next. Its byte offsets are right.

## Decision

### 1. Two formats of a game's own kinds, never of the engine's

A game's own table may be `ron::Ron<T>`, `json::Json<T>` or
`csv::Csv<T, R>`. The engine's kinds (palette, keymap, font atlas,
credits and the rest) keep RON as their text (ADR-0007 §4, `AGENTS.md`
rule 10): no engine kind gets a JSON or CSV format, and
`Formats::standard()` registers neither. A unit test in `json.rs` checks
that no standard format has the id `json`, `csv` or `tsv`.

Each format claims its own extension, so all three register for one kind
without a clash (ADR-0019 §2). An id that two of them could read
(`items` beside `items.ron` and `items.json`) is refused by
`Formats::find`, naming both files.

### 2. Behind features, off by default

- `json = ["dep:serde_json"]`, with `serde_json`'s `alloc` feature
  alone: no `std`, so it builds for the Playdate's target. CI's `no-std`
  job builds `shuyi-assets` with `--features json`.
  `unbounded_depth` stays off: nesting deeper than 128 is an error, not a
  stack overflow (ADR-0007 §5).
- `csv = ["std", "dep:csv"]`, since the crate reads through `std::io`.

A game that uses neither pays nothing (the decision of 2026-11-24). The
crate's tests, its fuzz feature and docs.rs turn both on.

### 3. `Json<T>`

`Json<T>` is built as `Ron<T>` is: a private `PhantomData<fn() -> T>`,
`const fn` `new()` (id and extension `json`) and `named(id,
extensions)`, `Default`, and `Debug` by hand. It reads any `T:
AssetKind + DeserializeOwned`, up to `TEXT_MAX_BYTES`.

An error is at serde_json's line and column, with serde_json's message
less the " at line N column M" its `Display` adds: `ContentError` shows
the place. A column of 0 is none, and a line of 0 is no place.

It implements `Encode` for `T: Serialize`: `to_vec_pretty` (two spaces)
and a newline at the end, decoded back to the asset. serde_json fails
only on a map key it can't write as a string, or a `Serialize` that
errors. `Encode::encode` has no error, so it then gives no bytes, which
no JSON format decodes, and its doc says so.

### 4. `Csv<T, R>`

`Csv<T, R>` lands with ticket 3805, split from 2230 for its size; it was
written and tested with this decision, and 3805 ships it as this section
says.

- **The file:** a header row, then one row per record. Each row reads
  into `R: DeserializeOwned` by the header's names (serde's field names),
  and the rows become the kind: `T: AssetKind + From<Vec<R>>`. So a game
  keeps one kind, `struct Enemies(Vec<Enemy>)`, and reads it from RON,
  JSON or CSV. Columns may come in any order; a column `R` doesn't name is
  ignored, unless `R` denies unknown fields.
- **Constructors:** `Csv::new()` (id and extension `csv`), `Csv::tsv()`
  (id and extension `tsv`, tab-separated) and `Csv::named(id, extensions,
  delimiter)`. The field is `PhantomData<fn() -> (T, R)>`, private, so
  the format is `Send` and `Sync` and may grow (ADR-0039 kind 8).
- **A cell is flat:** an integer, a float, a string, a `bool` (`true` or
  `false`), a `char`, a unit (an empty cell), a newtype of one of these, an
  enum variant with no data (its name), or an `Option` (an empty cell is
  `None`). Cells and headers are trimmed of spaces (`Trim::All`).
- **The crate reads the records; a deserializer of ours reads each row.**
  Since `csv`'s own deserializer reads a nested field as the rest of the
  row, `csv.rs` has its own: a row is a map from the header's names to its
  cells, and a cell refuses a struct, a list, a tuple, a map and an enum
  variant with data, with `csv::NESTED` ("… write nested data in RON or
  JSON"). It knows which column it reads, so an error names it by its
  header ("column `hp`: invalid digit found in string: `five`").
- **Every bad row** is an error, not only the first, each a
  `ContentError` at the row's line with no column. A row with too many
  or too few cells is an error at its line. A header that names a column
  twice is an error at the header's line, checked before the rows, since
  the crate accepts a repeated name.
- **Lines** are counted from each record's byte offset, never from
  `csv`'s `Position::line` (above): line ends and blank lines at the
  offset are skipped, as the reader skips them.
- **What a spreadsheet saves** reads: the crate strips a UTF-8
  byte-order mark at the start, and CRLF line ends read. Both are tested.
- No `Encode`: a CSV writer is not this decision.

### 5. Determinism

Decoding is integers and strings unless `T` holds floats: the format
reads what `T` says. A game's rules use integers (ADR-0002 §2), so its
tables do too. The golden table of formats (ticket 2116) has a row for
each, `table: json` and `table: csv`, and each equals `table: ron`'s, as
the three read one value.

### 6. Fuzzed and baked like any format

Each joins the fuzz registry (`fuzz::registry()`, ADR-0172) through a
small kind of its own, with a row in the golden table, and a table read
from either bakes into the pack like any kind (ADR-0023), proven equal to
its source by `Bake::check`.

### 7. Schemas

A kind's schema (2515, `shuyi kinds`) gives these formats theirs: `Json<T>`
the schema of `T`, exact for a JSON file, and `Csv<T, R>` that of `R`,
one row. 2515 does it, as it lands after this.

## Consequences

- A game's designers may keep a table in a spreadsheet and an agent may
  write one in JSON, and `shuyi import`, the pack and the fuzzing read
  them with no change of their own once the game registers the format.
- One more crate (`csv` and `csv-core`) in the lock file, for games that
  turn `csv` on.
- Rows of CSV are flat by design; nested data stays in RON or JSON, and
  the error says so.
- `csv.rs` keeps a small serde deserializer of its own (a row and a
  cell). It is the price of naming every error's column and of refusing
  nested fields outright.
- The engine's text stays one format, RON: its writers, its comment-
  keeping edits (`ron_text`) and its docs don't double.

## Alternatives considered

- **JSON and CSV formats for the engine's kinds too.** Two texts of the
  same palette would split the docs, the writers and the edits that keep
  comments, for a gain only a game's own tables need (ADR-0007 §4).
- **`csv`'s own deserializer, mapping its error kind for a nested
  field.** There is no such kind: it reads the field from the cells after
  it, and fails, or not, on what they hold.
- **`csv`'s `Position::line`.** Wrong after CRLF, the line end
  spreadsheets on Windows write.
- **Turning the features on by default.** A game that reads only RON
  would build two crates it never uses (decision of 2026-11-24).
- **TOML, YAML, XLSX or ODS.** No game asked; a follow-up can add one the
  same way.

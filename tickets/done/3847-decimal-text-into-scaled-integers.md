---
id: "3847"
title: "Decimal text in a game's data reads exactly into a scaled integer, Dec or the game's own unit type, with no float on the way"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3847 — Decimal text in a game's data reads exactly into a scaled integer

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose
   designers keep thousands of rows of decimals (rates, chances,
   weights) in spreadsheets and data files. The request is this engine
   ticket.
2. **The job:** a designer writes `23.45` in a data file or a CSV cell,
   and the rules get exactly 2345 hundredths, or an error naming the
   line.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the rules crate bans floats (ADR-0002,
   ADR-0032's float ban). `Fixed<F>` (`crates/core/src/fx.rs`) is binary
   and `#[serde(transparent)]`, so it reads and writes its raw `i32`:
   `0.45` has no exact value in it, and a designer can't write a
   decimal at all. ADR-0180's CSV cells (`Csv<T, R>`,
   `crates/assets/src/csv.rs:63`) are flat values. So Wurmvor Idle wrote
   its own reader: `crates/rules/src/units/dec.rs`, 687 lines. Its
   `Scaled` trait (`DIGITS`, `MAX_RAW`, `from_raw`, `raw`, `parse_text`)
   lets a percent (`"62%"`), a duration (`"6s"`) or a weight read its own
   text through one path. A `Dec` with digits alone couldn't replace it.
5. **An example from another genre:** a tycoon game's prices in cents;
   an RPG's drop rates in tenths of a percent.

Amended 2026-12-22 (audit): how RON and JSON really hand over a number is written down, a bare decimal in JSON is refused, and packs and state hashes carry the raw integer.

## Nick input

None.

## Open questions

- Q1 [fact] Does a number reach a visitor without `f64`? | default: RON's only through its raw-value token; JSON's only when quoted or whole | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] (needs Q1) Shortest text, or the input's form? | default: shortest; goldens use it | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] Which forms are accepted? | default: `.5`, `5.`, `+1`, `-0` | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] Where do file and line come from? | default: `decode_with` and the CSV cell | settled by doc: `crates/assets/src/format.rs:475`

## Scope

**In:**
- `shuyi_core::Dec<const DIGITS: u32>(i64)`, a scaled decimal: `DIGITS`
  places after the point. Add, subtract, compare and scale by an
  integer; `raw()` and `from_raw()`. A `const` assertion bounds
  `DIGITS` (at most 18). It follows ADR-0039 (`Dec` is a closed
  newtype: listed in `tools/exhaustive.ron` as `closed`, with why).
- **A trait for a scaled unit** (`shuyi_core::Scaled`; name to taste):
  how many digits, the largest raw value, `from_raw`, `raw`, and
  `parse_text`, whose default reads a plain decimal. A game implements
  it for its own percent, duration or weight and gets `Dec`'s reading,
  writing and errors with file and line. `Dec` is its first
  implementor. The units themselves are the game's: the engine ships no
  percent or duration type here.
- Serde, in a text format (`is_human_readable()`): it reads `"23.45"` in
  RON, JSON and CSV cells, and a bare `23.45` in RON and CSV cells,
  without passing through `f64`. It refuses more digits than `DIGITS` and
  values out of range with the file and line, and writes the shortest
  exact text back.
- Serde, in a binary format: the raw `i64`. A pack's postcard isn't
  self-describing, so no visitor can choose between a string and a number
  there, and `state_hash` and lockstep's messages say they aren't
  human-readable too (`crates/core/src/hash.rs:319`), so a hashed `Dec`
  builds no text. `Scaled` gives a game's own unit both halves.
- `Fixed<F>` gains an opt-in `#[serde(with = "shuyi_core::fx::decimal")]`
  module that reads decimal text and refuses a value it can't hold
  exactly (`0.5` into `Fixed<8>` is exact; `0.45` is refused).
- An ADR on reading decimals without floats.

- **Settled by the cold read:**
  - No `arbitrary_precision`: it unifies across the workspace. A JSON file writes `"23.45"`, or a whole number bare. A bare `23.45` there is an error that says to quote it: serde_json hands it to `visit_f64`, which refuses it without reading its value.
  - RON (0.12.3, read in its source) gives a normal visitor a bare `23.45` as an `f32` or `f64`, and `deserialize_str` refuses it. Its raw text comes only through `deserialize_newtype_struct` with ron's private name `$ron::private::RawValue`, and the serializer writes bare text under the same name. `shuyi-core` may not depend on ron (`tools/layers.ron`), so it spells that name once, and a test in `shuyi-assets` fails when a ron update changes it. Any other format takes the name as an ordinary newtype's.
  - Two traps of that route. ron drops the message of an error made inside that visitor (`ExpectedRawValue`): take the text out, then parse it and make the error after. The raw text of a quoted value keeps its quotes.
  - Inside `#[serde(flatten)]` or an untagged enum serde has already read the number as a float, so a bare decimal there is refused with the same "quote it" error. The docs say so.
  - If the ADR finds the private name too fragile, the fallback is quotes in RON too; the first criterion then changes with it.
  - The writer writes the shortest exact text (`5.00` in `Dec<2>` writes `5`); the golden files are written in that form, so their round trip is byte-equal.
  - Accepted: `.5`, `5.`, `+1` and `-0` (read as 0).
  - The file and line come from `format::decode_with` and a CSV cell's position, as for every other decode error.

**Out (do not do):**
- `Dec` multiplication or division by another `Dec`, rounding modes.
- Changing `Fixed`'s default serialization (a break).
- Formatting `Dec` for players (the text layer's: 4129).

**Estimated size:** about 1,000 lines (code 390, tests 450, docs 160).

**Split:** past 1,000 lines, split off the `fx::decimal` module into a
new ticket.

## Implementation steps

1. Prove the RON route above with a throwaway test: a bare and a quoted
   decimal, in a struct field, in a list and after `Some(`, read and
   written back. Record it, and the choice, in the ADR.
2. Read Wurmvor Idle's `units/dec.rs`, then write the trait, and `Dec`
   and its arithmetic.
3. Write its serde and the `fx::decimal` module.
4. Add golden round trips in the three formats, and a row in
   `shuyi_assets::golden` if a format's decode changes.
5. Add a section to the book's data chapter.

## Acceptance criteria

- [x] `"23.45"` and `23.45` in RON and in a CSV cell, and `"23.45"` in JSON, read to `Dec::<2>::from_raw(2345)`. A bare `23.45` in JSON is an error that says to quote it, and a bare `23` reads to 2300 hundredths.
- [x] A kind with `Dec` fields bakes and passes `Bake::check`, and the `state_hash` of a `Dec` equals that of its raw `i64`.
- [x] `23.456` into `Dec<2>` is an error naming the file and line.
- [x] A test's own unit type that reads `"62%"` through the trait works in RON and a CSV cell, and `"62"` or `"620%"` into it is an error naming the file and line.
- [x] The completion notes say which lines of Wurmvor Idle's `units/dec.rs` this lets it delete, and which it can't.
- [x] A value read and written back is byte-equal to its input for every golden case.
- [x] `0.45` into `Fixed<8>` through `fx::decimal` is an error; `0.5` reads to 128.
- [x] No float's value is used or converted on the way (`visit_f32` and `visit_f64` only refuse), and `cargo xtask check-layers`' float ban passes on `shuyi-core`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: parsing edges (`-0.01`, `0`, `.5`, `5.`, too many digits, out
  of range).
- Property: a round trip of any in-range raw value through text.
- Property: a round trip of any raw value through postcard.
- Golden: files in RON, JSON and CSV.
- Unit, in `shuyi-assets`: ron still knows the raw-value name.

## Completion notes

`shuyi_core` has `Dec<DIGITS>`, the `Scaled` trait, `DecError`, the
`dec::serialize`, `dec::deserialize`, `dec::read` and `dec::write`
functions, and the `fx::decimal` serde module (ADR-0300). The RON route
was proven by the crate's own tests (bare, quoted, in a list, after
`Some(`, in a variant, with comments, written back), so RON reads a bare
decimal and the fallback wasn't needed.

Deviations:

- `Scaled` also has `MIN_RAW` (default `-MAX_RAW`; 0 for a unit that is
  never negative) and `to_text`, so a unit writes back its own form. A
  whole number goes through `parse_text` as its digits, so there is no
  second entry for it.
- `Dec` is listed in `tools/exhaustive.ron` as `private`, not `closed`: its
  field is private, which is what that kind says.
- `ron` moves past the value before the error is made, so
  `crates/assets/src/ron.rs` goes back over spaces and comments to place a
  `DecError` at the end of the value (ADR-0300 §3).
- A zero after the last place a type holds is refused too (`1.500` into
  `Dec<2>`): too many places, never cut.
- CSV has no writer in the engine, so its golden round trip writes with
  the `csv` crate, as a game's tool would.

The requesting game's `crates/rules/src/units/dec.rs` (729 lines):

- It can delete the `Scaled` trait (22-47), most of `DecError` and its
  `Display` (145-185), the decimal reading (189-286: `split_decimal`,
  `exact`, `parse_scaled`, `format_scaled`), the `Dec` and `SDec` wrappers
  with their visitors (374-482), and their tests. A percent of a unit at
  `DIGITS` places is `dec::read(number, DIGITS - 2, range)`.
- It can't delete the units' own forms (75-141 and 291-372: duration,
  chance, money, weight), which become `parse_text` and `to_text`; the
  money's "no hundredths" message becomes `DecError::Expected`.
- The engine's raw value is an `i64`, so a unit whose raw value reaches
  `u64::MAX` (its money) stops at `i64::MAX`.

Book: the data chapter has a *Decimal numbers* section.
Skills: none, no schema, template, format or problem code changed: decimals are a type a game writes in Rust
Behaviour: shuyi-assets: a RON error whose message starts `decimal: ` is placed at the value, not at the next token
No break. The public API only gains items; data that read before reads the same.

Size: 1,770 counted lines, the `fx::decimal` module (the split point) was already finished and tested

Follow-ups: none

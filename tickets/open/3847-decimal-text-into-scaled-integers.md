---
id: "3847"
title: "Decimal text in a game's data reads exactly into a scaled integer, Dec or the game's own unit type, with no float on the way"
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

## Nick input

None.

## Open questions

- Q1 [fact] Does a number reach a visitor without `f64`? | default: RON's text yes; JSON through a string | settled by agent: Scope, *Settled by the cold read*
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
- Serde: it reads the string `"23.45"` or the number token `23.45` in
  RON, JSON and CSV cells without passing through `f64`. Step 1 decides
  how (a visitor that takes the raw token where the format gives one,
  such as serde_json's `arbitrary_precision` or RON's number text, and a
  string fallback), and records it in the ADR. It refuses more digits
  than `DIGITS` and values out of range with the file and line, and
  writes the shortest exact text back.
- `Fixed<F>` gains an opt-in `#[serde(with = "shuyi_core::fx::decimal")]`
  module that reads decimal text and refuses a value it can't hold
  exactly (`0.5` into `Fixed<8>` is exact; `0.45` is refused).
- An ADR on reading decimals without floats.

- **Settled by the cold read:**
  - No `arbitrary_precision`: it unifies across the workspace. `Dec` reads RON's number text and JSON through a string fallback (a JSON file writes `"23.45"` for an exact value; a bare JSON number is read only when serde_json hands an integer).
  - The writer writes the shortest exact text (`5.00` in `Dec<2>` writes `5`); the golden files are written in that form, so their round trip is byte-equal.
  - Accepted: `.5`, `5.`, `+1` and `-0` (read as 0).
  - The file and line come from `format::decode_with` and a CSV cell's position, as for every other decode error.

**Out (do not do):**
- `Dec` multiplication or division by another `Dec`, rounding modes.
- Changing `Fixed`'s default serialization (a break).
- Formatting `Dec` for players (the text layer's: 4129).

**Estimated size:** about 950 lines (code 370, tests 420, docs 160).

## Implementation steps

1. Check how RON and serde_json hand a number token to a visitor
   without a float, and whether a feature such as `arbitrary_precision`
   changes other crates' behaviour in the workspace (`cargo tree -e
   features`). Record the finding in the ADR.
2. Read Wurmvor Idle's `units/dec.rs`, then write the trait, and `Dec`
   and its arithmetic.
3. Write its serde and the `fx::decimal` module.
4. Add golden round trips in the three formats, and a row in
   `shuyi_assets::golden` if a format's decode changes.
5. Add a section to the book's data chapter.

## Acceptance criteria

- [ ] `"23.45"` and `23.45` read to `Dec::<2>::from_raw(2345)` in RON, JSON and a CSV cell.
- [ ] `23.456` into `Dec<2>` is an error naming the file and line.
- [ ] A test's own unit type that reads `"62%"` through the trait works in RON and a CSV cell, and `"62"` or `"620%"` into it is an error naming the file and line.
- [ ] The completion notes say which lines of Wurmvor Idle's `units/dec.rs` this lets it delete, and which it can't.
- [ ] A value read and written back is byte-equal to its input for every golden case.
- [ ] `0.45` into `Fixed<8>` through `fx::decimal` is an error; `0.5` reads to 128.
- [ ] No `f32` or `f64` appears in the path (`cargo xtask check-layers`' float ban passes on `shuyi-core`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: parsing edges (`-0.01`, `0`, `.5`, `5.`, too many digits, out
  of range).
- Property: a round trip of any in-range raw value through text.
- Golden: files in RON, JSON and CSV.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

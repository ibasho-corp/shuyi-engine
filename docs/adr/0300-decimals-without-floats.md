# ADR-0300: Decimal text is read into a scaled integer, never through a float

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 3847 (this)
- **Extends:** ADR-0002 (no float in a simulation, in its data too)
- **Governs:** `crates/core/src/dec.rs`, `crates/core/src/fx/decimal.rs`, `crates/assets/src/ron.rs`

## Context

A designer writes `23.45` in a data file or a CSV cell, and the rules,
which hold no floats, need exactly 2345 hundredths. Formats hand a number
over differently:

- RON 0.12 gives an ordinary visitor a bare `23.45` as a float, and
  refuses it from `deserialize_str`. Its own text comes only through
  `deserialize_newtype_struct` under ron's private name
  `$ron::private::RawValue`, and its serializer writes a string bare under
  the same name. The text keeps its quotes and comments, and ron drops the
  message of an error made inside that visitor.
- serde_json gives a bare `23.45` as a float unless the
  `arbitrary_precision` feature is on, which cargo unifies across a whole
  workspace.
- A CSV cell (ADR-0180) is its own text.
- A pack's postcard and the state hash aren't self-describing and say they
  aren't human-readable.
- serde reads a value inside `#[serde(flatten)]` or an untagged enum ahead
  of its type, so a bare decimal is a float before any reader sees it.

## Decision

1. `shuyi-core` has `Dec<DIGITS>` (an `i64`, at most 18 places), the
   `Scaled` trait a game's own units implement, and
   `fx::decimal` for a `Fixed` field. In a human-readable format they read
   text; otherwise the raw integer. No float's value is read: the float
   visitors only refuse.
2. The reader asks for a newtype under ron's raw-value name. RON answers
   with the value's text; every other format treats the name as an
   ordinary newtype's, and the value is then read by `deserialize_any`
   (a string, or a whole number). `shuyi-core` may not depend on ron
   (`tools/layers.ron`), so it spells the name once, and a test in
   `shuyi-assets` fails when an update of ron changes it. The writer writes
   the shortest exact text under the same name, bare in RON where the text
   is a number, and a string elsewhere.
3. The text is taken out of the visitor first and checked after, so that
   the error keeps its message. ron has by then skipped to the next token,
   maybe on a later line, so for an error whose message starts as a
   `DecError`'s, `shuyi-assets` goes back over spaces and comments to the
   end of the value.
4. JSON takes `"23.45"` or a whole number; a bare decimal is refused with
   an error that says to quote it, as is one in a flattened or untagged
   value in RON.
5. A value with more places than the type holds, or out of range, or for a
   `Fixed` not exact in its fraction bits, is an error. Nothing is rounded
   or cut.

## Consequences

- Designers write decimals in RON and CSV as they would anywhere.
- The reader depends on a name ron calls private. The test makes a change
  loud; the fallback is quoting in RON too.
- A JSON file quotes its decimals.
- A JSON schema of a `Fixed` field read through `fx::decimal` still says
  the raw integer unless the field names another.

## Alternatives considered

- **`arbitrary_precision` in serde_json:** changes how every crate of a
  game's workspace reads numbers.
- **Quotes in RON and JSON only:** simpler, but a designer's table of
  rates would be quoted throughout, and a bare `23.45` is what RON writes.
- **Reading the float and rounding to the places:** loses digits past 15
  or so, and rounds in silence.
- **A dependency on ron in `shuyi-core`:** the layers forbid it, and it
  would tie the core's types to one format.

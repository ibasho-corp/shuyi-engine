# ADR-0302: A language's numbers come from its `numbers.ron`, written by one integer formatter that cuts

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 4129; 2798 (a large-number type)
- **Amends:** ADR-0127 §1 (a number takes a style, and `duration` is a type), §3 (`Arg::Scaled`), §4 (`Piece::Styled`)
- **Governs:** `crates/assets/src/message/numbers.rs`,
  `crates/assets/src/message/numbers/`, `crates/assets/src/lang/numbers.rs`,
  `crates/assets/src/lang/numbers/`

## Context

ADR-0127 reserved `{n, number}` as plain digits until a game asked for
numbers by language. An idle game asks: counts, rates and timers on every
screen, in text that must stay translatable, and as many of them with no
message around them (a table's cell, a stack's count). Its own formatter
cuts and never rounds, so the player never reads more than they have.

A number's form is data of the language: its separators, the powers of ten
its short suffixes stand for (a thousand in English, ten thousand in
Japanese), its units of time.

## Decision

1. **ICU MessageFormat's syntax, a subset again:** `{n, number, integer}`,
   `{n, number, ::compact-short}`, `::.00` (1 to 18 zeros),
   `::sign-always`, `::percent`, and `{t, duration}`. One style each:
   skeletons don't combine. `{n}`, `{n, number}` and `#` stay plain digits.
2. **One formatter**, `Numbers::write(value, style)` in
   `shuyi_assets::message::numbers`. The parser makes the same `Style` a
   screen passes to `Ctx::number` and `Ctx::duration`.
3. **Integers only.** A value with decimals is `Arg::Scaled { raw,
   digits }`, `raw` / 10^`digits`. The formatter works on decimal digits,
   so an integer past `i64`, which comes as text (ADR-0127 §3), is
   formatted too, and a large-number type needs only its digits and power.
4. **Everything is cut toward zero.** 1,999 is `1.9K`; a number cut to 0
   loses its minus sign. A compact number has one decimal under 100 of its
   suffix, left out when 0, and none from there. A thousand of the last
   suffix, or its distance from the one before if that is more, is
   scientific, with up to two decimals (`1.23e45`).
5. **A duration** is its largest unit and the next, of two digits
   (`1h 05m`, `1h 00m`), and under a minute its seconds, with a tenth if
   the value has decimals.
6. **`<tag>/numbers.ron`** (`Numbers`) is a file of a language's folder,
   the source's too, beside `lang.ron` and not in it: the source has no
   `lang.ron`. It is part of the language pack's kind, baked with it. A
   text's numbers are those of the language the text is in, as its plurals
   are: the first file along its shorter tags, else the engine's `ENGLISH`
   for an English one. What has no message uses the language shown.
7. **The load fails** a text whose language can't write its style: no
   `numbers.ron`, or no `suffixes` or `duration` in it. No other language's
   file stands in: `1,234` in English is `1.234` in German, and means
   another number. Its glyphs join `Lang::texts`, so `check` fails on one
   the font lacks.

## Consequences

- A translator writes the number's place and form in the text; a game drops
  its own formatter.
- A game with packs adds a `numbers.ron` to a language only once its texts
  use a style.
- Another language's data is written by hand, by whoever writes the pack:
  the engine ships English's alone.
- `text::fill` and `Message::format`, which know a language only by its
  tag, write a style as English does; `Ctx` and `Message::format_by` write
  it as the language does.
- The pack format's version goes up, to 35. There is no 34: it is the byte
  of `"`, and an export's search for packs (ADR-0070) read a program's text
  `"SHUYIPAK"` as one of that version.

## Alternatives considered

- **CLDR's tables in the engine:** every game would carry some hundred
  languages' data for the few it has.
- **Fields of `lang.ron`:** the source language has none.
- **Text keys for each suffix**, as the asking game did: no check that a
  language has what its texts use, and one formatter a game.
- **Rounding half up, as ICU does by default:** shows a price as reached
  before it is.
- **Falling back to the source's separators:** silently wrong numbers.

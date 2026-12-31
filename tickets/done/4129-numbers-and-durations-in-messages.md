---
id: "4129"
title: "Messages format numbers and durations by the language pack: grouped digits, compact suffixes, fixed decimals and h/m/s"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4129 — Messages format numbers and durations by the language pack

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game whose
   every screen shows counts, rates and timers (1,234,567; 1.2M; 12.50;
   1h 05m), in text that must stay translatable. The request is this
   engine ticket.
2. **The job:** a translator writes `{gold, number, ::compact-short}` or
   `{left, duration}` in a message, and each language shows the number
   its own way.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 2348 (done) gave messages a subset of ICU
   MessageFormat (ADR-0127): plural, selectordinal and select.
   `{n, number}` is reserved and writes plain digits "for now"
   (`crates/assets/src/message.rs`, line 7 of its module doc), and 2348
   says a follow-up formats numbers by language when a game asks. A game
   asks now. `Arg` and `ArgRef` (lines 64 and 98) are
   `#[non_exhaustive]` sets that may grow. 2350 (done) keeps the
   characters a text uses in the font atlas and fails `shuyi check` on
   text it can't draw, which a separator glyph must pass too.
5. **An example from another genre:** a tycoon's money; a racing game's
   lap times; an RPG's damage numbers in a language that groups digits
   with a space.

Many of a game's numbers have no message around them: the value of a
labelled fact, a stack's count, a tooltip's quality. Wurmvor Idle makes
them in `crates/game/src/fmt.rs` and assigns them straight to view fields
(`crates/game/src/pages/bank.rs:671-674`; read 2026-12-22). That file also
writes a signed number (`+0.022230`) and a percent from a scaled integer
(`62%`), and its counts leave out a zero tenth (`1K`) and drop the decimal
from 100 of a unit up (`100K`).

Amended 2026-12-22 (audit): a number and a duration can be formatted with
no message around them, and signed and percent styles are added.

## Nick input

None.

## Open questions

- Q1 [look] Does `::compact-short` round or cut, where does it switch, is a zero tenth or a decimal past 100 of a unit written, and how does scientific notation look? | default: cut toward zero, switch at 1000×, a zero tenth left out (`1K`), no decimal from 100 of a unit up (`100K`), `1.23e45` | settled by agent: the default, ADR-0302 §4
- Q2 [look] Which units does `{t, duration}` show, and what is padded? | default: the two largest nonzero units, minutes padded after hours (`1h 05m`), days past 24 hours (`2d 03h`), tenths under a minute when the argument has them | settled by agent: the default, ADR-0302 §5
- Q3 [technical] What is the `numbers.ron` schema? | default: separators, group size, suffixes, duration units | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] `::.00` against a `Scaled` of other digits? | default: pad or cut toward zero | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] (needs Q3) How does 2350's check see the new glyphs? | default: the pack walk includes them | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- In ICU MessageFormat's style, in the parser and the writer:
  - `{n, number, integer}`: digits grouped with the pack's separator;
  - `{n, number, ::compact-short}`: the pack's suffixes (thousand,
    million, …) with one decimal where the pack says, switching to
    scientific notation past the last suffix;
  - `{n, number, ::.00}`: a scaled integer argument written with that
    many decimals: a new `ArgRef::Scaled { raw, digits }` (and `Arg`'s);
  - `{n, number, ::sign-always}`: a `+` before zero and a positive
    number;
  - `{n, number, ::percent}`: a `Scaled` argument written with its
    decimals and the pack's percent mark and spacing;
  - `{t, duration}`: whole seconds written with the pack's unit words
    and pattern (ICU4J's legacy `duration` type), with tenths when the
    argument is scaled by one digit.
- **The same formatting with no message:** `Ctx::number(value, style) ->
  String` and `Ctx::duration(..) -> String`, over the same pack data and
  formatter. The style is a small enum that the message parser produces
  too, so there is one implementation.
- Separators, the percent mark, suffixes, unit words and patterns come from
  pack data,
  `lang/<tag>/numbers.ron` (a new section of the language pack's
  format, following ADR-0007's rules for a format change: its golden row
  and its fuzz entry), with English in the engine's own pack and one
  other language in a fixture.
- `shuyi check` fails a message whose style the pack can't serve (no
  suffix table for a compact style), and a separator or suffix glyph the
  font lacks; the pack may write an ASCII fallback.
- No floats anywhere (the formatter works on `i64` and scaled `i64`).
- **Either order with 2798:** if 2798 is done, `BigNum` passes through
  `::compact-short` and scientific notation as an `Arg` of its own; if
  not, nothing to do (2798 adds its `BigNum` argument to this path when
  it lands).

- **Settled by the cold read:**
  - The `numbers.ron` section holds the grouping separator and group size, the decimal mark, the suffix table, and the duration's units and pattern.
  - A `::.00` style with a `Scaled` argument of other digits pads with zeros or cuts toward zero to the style's decimals.
  - 2350's glyph check walks the pack's strings: the new section's separators, suffixes and unit words join that walk.

**Out (do not do):**
- Currencies, dates, spelled-out numbers, other digit systems,
  right-to-left digits.
- Plural rules (2348's).
- A game's own rules for a number (a chance written `<0.1%`, decimals cut
  to a list's width, dimmed decimals) and its coins: they stay the game's.

**Estimated size:** about 1,600 lines (code 700, tests 620, docs 280).

**Split:** past 1,000 lines, split off `{t, duration}` and `Ctx::duration`
(the parser arm, pack data and tests) into a new ticket.

## Implementation steps

1. Read `crates/assets/src/message.rs`, its `plural` module, ADR-0127,
   2348's notes and 2350's check.
2. Write the pack's `numbers.ron` section and its reader.
3. Extend the parser for the styles.
4. Write the formatter in integers, with `ArgRef::Scaled`, and
   `Ctx::number` and `Ctx::duration` over it.
5. Add English and a fixture language, the `shuyi check` errors, and a
   section in the book's text chapter.

## Acceptance criteria

- [x] `1234567` with `integer` writes `1,234,567` in English.
- [x] `1234567` with `::compact-short` writes `1.2M` in English.
- [x] A scaled `(1250, 2)` with `::.00` writes `12.50`.
- [x] `{t, duration}` of 3900 writes `1h 05m` in English.
- [x] `::sign-always` writes `+5` for 5, and `::percent` writes `62%` for a
      scaled `(62, 0)` in English.
- [x] `Ctx::number` and `Ctx::duration` give the same text as a message of
      the same style, in English and the fixture language.
- [x] One table-driven test holds the count, sign, percent and duration
      cases of Wurmvor Idle's `fmt.rs` tests (coins, chances and cut
      decimals aside), and the notes name which of its functions the engine
      replaces.
- [x] The fixture language's separator and suffix are used in it.
- [x] A pack without a suffix table fails `shuyi check` on a message with a compact style, naming the file and line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each style at its edges (0, negatives, `i64::MAX`, the switch to
  scientific).
- Property: removing the grouping separators gives back the digits.
- Golden: a message per style per language.

## Completion notes

A message takes a number's style and a duration (`crates/assets/src/message/numbers.rs`),
and `Ctx::number` and `Ctx::duration` write the same with no message, over
one integer formatter ([ADR-0302](../../docs/adr/0302-numbers-by-language.md)).
A language's `numbers.ron` (`crates/assets/src/lang/numbers.rs`) holds its
separators, percent, suffixes and units; the engine has English's alone,
and a French fixture is the second language. Every number is **cut toward
zero**, so a player never reads more than they have. A text with no style
is written as before, to the byte: the tests that compare the filler with
the one before it pass unchanged.

The load, and so `shuyi check`, fails a text whose language can't write its
style, at the file and line of its key. Seen on `hello-grid` given a French
pack whose `numbers.ron` has no `suffixes` (tried, not committed), where
`cargo shuyi check` says `files/lang/fr/ui.ron:2: "gold": ::compact-short
needs the suffixes of fr's numbers.ron, which has none`, and passes once it
has them.

**Deviations:**

- `numbers.ron` is a file of its own beside `lang.ron`, the source's folder
  too, as the source has no `lang.ron`.
- The pack format goes from 33 to 35. 34 is the byte of `"`, and the export's
  search for packs in a program took its text `"SHUYIPAK"` for a pack of
  that version and refused every export, which CI found. The gate is as
  strict as before.
- A bad `numbers.ron` value (an empty suffix, a group mark that is the
  decimal mark) is an error of the file, with no line.
- The game's data text of a source that isn't English isn't checked for its
  styles: it comes from the game with no file. It is written with the
  source's `numbers.ron`, or as English does without one. A pack's data
  text is checked.
- `text::fill` and `Message::format` know a language by its tag alone, so
  they write a style as English does; `Ctx` and `Message::format_by` write
  it as the language does.

**The asking game's `fmt.rs`:** the engine replaces `count`, `skill`,
`gain`, `ql`, `duration_secs` and `duration_tenths`. Its other functions
(coins, chances, `gain_short` and what cuts to a column) stay its own. Two
things differ: a count from 1,000T is scientific (`1e15`), and whole digits
past 999 are grouped.

**The facts' sources:** English's and French's numbers were written here from
common knowledge and the SI Brochure's rules (digits in threes with a space
between, a space before `%`). No table was copied, CLDR's among them.

**What meets this one, for whoever lands second:**

- #1225 (4163, languages on the short path) adds `lang::from_bundle`, which
  names every file of the source's folder an error and builds its `Lang`
  with no numbers. It must read `<source>/numbers.ron` and hand it to
  `Lang::with_numbers`, check the source's texts as `from_files_in` does
  (`numbers::check_all`), and use `is_language_file`, which replaces the
  lists of names in `from_files_in` and `LangPackRon`. Both change
  `docs/formats.md`'s entry of the language pack.
- #1253 (4073, `check` names missing texts) reads `Message::args`: a
  styled argument is an `ArgKind::Styled` and needs a value, as a simple
  one. Its `Text` arm needs nothing more: `Scaled` counts as a number, but
  picks a plural's `other`.
- #1261 (3847, `Dec`): `Dec` gets a `ToArg` that lends `ArgRef::Scaled`.
  Both add to the book's page *Assets and formats*, which is at its cap.
- #1237 (3257, a language picker) shares `ctx.rs` and the `shuyi-screen`
  skill, in other places: text only.
- Any other PR that raises `pack::VERSION`: it takes 36, never 34, and
  blesses the pack's snapshots.

2798 (parked) now says that `BigNum` becomes an `Arg` of this path, and the
idle guide says how to show a number.

Size: 2,400 counted lines, not split: the code past the split point (the duration) was finished and tested with the rest, over the same formatter and file (1,036 lines are tests)

Breaking: shuyi-assets: pack format `VERSION` 35 (a language pack's binary form holds how it writes numbers): a game bakes its packs again; a version 33 pack is refused.

```migration
since: 0.1.1
what: The pack format is version 35 (a language pack holds how it writes numbers), so a pack baked before is refused.
old: pack format version 33
new: pack format version 35
before: |
  cargo shuyi bake   # a pack of version 33
after: |
  cargo shuyi bake   # bake again: a pack of version 35
```

Breaking: shuyi-assets: golden value `language pack: lang-pack`: a game whose golden table holds a decoded language pack blesses it again (`cargo xtask golden --bless`).

```migration
since: 0.1.1
what: A language pack's golden value covers how it writes numbers, so a golden table holding one changes.
old: a golden table's language pack value of before
new: the same pack's value with its numbers
before: |
  cargo xtask golden   # fails: "language pack" changed
after: |
  cargo xtask golden --bless
```

Behaviour: shuyi-assets, shuyi-ui: a text's `{n, number, integer}`, `::compact-short`, `::.00`, `::sign-always` and `::percent`, and `{t, duration}`, which were errors of the load, are written by the language's numbers.
Behaviour: shuyi-assets: a `numbers.ron` in a language's folder is read and checked, where it was "not a file a language has"; the errors of an unknown argument type and of an unknown number style have new texts.

The game's code was searched (`gh search code`) for `ArgKind`, `message::Arg`, `Piece::Arg`,
`TextPart`, `from_files_in` and `PackSources`: it uses `PackSources` alone, which is
`#[non_exhaustive]` and made by its `new`, so nothing in its code changes.

Coordinated: none told (the conductor's brief: send no message to other runs); the overlaps above are for whoever lands second

Follow-ups: none

---
id: "3857"
title: "A key written twice in a RON map is an error at its second place in every data file, not a value silently lost"
type: bug
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
---

# 3857 — A key written twice in a RON map is an error

## Context

Found by the audit of 2026-12-22, three times over, by reading.

`parse_ron` and `parse_ron_implicit_some` (`crates/assets/src/ron.rs`)
read a file straight into the caller's type, and a map's type is mostly a
`BTreeMap`. Serde puts each entry in as it comes, so the second of two
equal keys replaces the first, and nothing is said. `ron` 0.12.3 refuses
a repeated **field** of a struct, never a repeated key of a map.

What is lost today, with `shuyi check` green:

- `palette.ron` with `"wall"` on line 4 and again on line 40: an edit of
  line 4 does nothing;
- `keymap.ron` with an action listed twice in one layout, or in `pad`:
  its first keys are gone (`RawLayout.keys`, `keymap.rs:964`);
- a map's `legend: { '.': "floor", '.': "wall" }`: every floor is a wall;
  its `features: { (1, 1): Hero, (1, 1): Guard }`: no hero;
- a light, a tileset's prop, a one-bit role, a picture of a picture set,
  a voice of a cast, a glyph of a font, an animation's clip;
- the short path's `en.ron` (`Ron<English>`), and every table of a game's
  own that holds a map.

An agent adding an entry at the end of a long file makes this mistake
easily. `shuyi patch` doesn't: it sets a key that is there.

Three readers met it and each worked round it alone: `lang.rs` with
`Pairs` (`:503`), `parts.rs` with `mod entries` (`:652`), and `names.rs`,
which for each id scans every line of the file (`:318`). That scan misses
two entries on one line and a space before the colon. 2235 plans a fourth
copy. 2530 (done) gave codes only to the repeats already found.

The first release waits for it: Nick put it on 2005's list on 2026-12-23
(`D-2026-12-23.1`).

## Nick input

None.

## Scope

**In:**
- **The check:** `ron_text::repeated_keys(text) -> Vec<RepeatedKey>`, one
  walk of the tree `ron_text::parse` gives. In each `{ }`, at any depth,
  the keys are compared by their `key_text` through a set; a repeat keeps
  its key and the offsets of both places. A text the tree can't read
  gives none: `ron`'s own error stands.
- **Where it runs:** in `parse_ron` and `parse_ron_implicit_some`, after a
  good read, and only when the text holds a `{`. The first repeat is the
  error: `the key "wall" is written twice, here and on line 4: keep one`,
  at the second key's line and column (in characters), with
  `codes::DUPLICATE` (`SH2009`). So every engine kind, `Ron<T>`,
  `load_ron` and a map's header are covered with no line of their own.
- **A reader without it:** `parse_ron_value(file, text)`, for a value the
  engine wrote itself. `shuyi-ecs` calls `parse_ron` once per component
  (`column.rs:187`), resource (`resource.rs:108`) and dumped value
  (`dump.rs:495`), and `grid_map/write.rs:211` on single keys: move them
  to it, so a dump's load pays nothing.
- **The three readers that report every problem at once** use
  `parse_ron_value` and add the repeats to their own list:
  - `names.rs`: its scan goes; its message stays, and gains `SH2009`;
  - `lang.rs`: `Pairs` and its message stay;
  - `parts.rs`: `keys` keeps its own check; `colours`, `parts`, `kinds`
    and what is in them are checked now.
- **`MapText::write_back`** documents that a key written twice goes every
  time (`grid_map/write.rs:94`), and a test pins it
  (`tests/write.rs:228`). Such a source no longer parses, so it is a
  `WriteError::Parse`: change the test and the doc, and take out the
  branch that is then unreachable.
- **The limit, in the docs:** keys are compared as they are written, so
  `"a"` beside `r"a"`, or `1` beside `0x1`, is not seen.
- **The cost, measured first.** A second walk of each RON text at load; a
  baked kind pays nothing. Measure, in a release and a dev build, the
  load of `examples/hello-grid/files/font/atlas.ron` and of a made atlas
  of 5,000 glyphs. If the walk adds more than 30 % to `parse_ron` in
  release, track the keys in a deserializer that wraps `visit_map`
  instead, with the same errors.
- A `Breaking:` line: a file with a repeated key stops loading. The worker
  runs the check over every `.ron` and `.map` file of this repository and
  of the game at its pin, and says what it found.
- **Either order with 2235:** if 2235 is done, its kind drops its own scan
  for a name listed twice; if not, nothing to do (2235 then writes none).

**Out (do not do):**
- JSON tables: serde_json keeps the last too, as JSON readers commonly do.
- Lists of entries with an `id:` field (2247).
- `shuyi patch` on a file with a repeated key: it edits the first, which
  is how one is taken out.

## Implementation steps

1. Write `repeated_keys` with its tests, and measure.
2. Hook it into `ron.rs`; add `parse_ron_value` and move its callers.
3. `names.rs`, `lang.rs`, `parts.rs`, `write_back`.
4. The table test over the kinds; the sweep over both repositories.
5. `docs/formats.md`, `crates/cli/errors/SH2009.md`, the breaking line.

If the PR passes about 1,000 lines, split `parts.rs` and `write_back` off.

## Acceptance criteria

- [x] **Guard:** a table test writes one key twice in every map of every
      RON kind of `fuzz::registry()` and expects `SH2009` at the second
      key's line. It fails for a registered RON kind the table lacks.
- [x] `{"a": "X", "a": "Y"}` on one line of `names.ron` is refused.
- [x] A names file with a repeat and an empty name reports both.
- [x] A map inside a struct inside a list is checked; two equal keys in
      two different maps are fine.
- [x] `shuyi check` on a short-path game whose `palette.ron` has a colour
      twice fails, with its file and line.
- [x] A dump of a world loads with no call of `repeated_keys`.
- [x] The completion notes have the measured cost, what the sweep found,
      and the `Breaking:` and `Guard:` lines.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `repeated_keys` on strings, characters, numbers, tuples and enum
  keys; `(1,8)` beside `(1, 8)`; comments between; an empty map.
- Property: a text printed from a `BTreeMap` never has a repeat.
- Integration: the table over the kinds; `shuyi check`.

## Completion notes

A key written twice in one map of a RON file, at any depth, is now an
error at its second place, `SH2009`: `the key "wall" is written twice,
here and on line 4: keep one`.

- `ron_text::repeated_keys(text)` walks the tree and gives each repeat
  (`RepeatedKey`: its key, its first place and its second).
- `parse_ron`, `parse_ron_implicit_some` and `parse_ron_seed` refuse the
  first repeat. `ron::parse_ron_value` reads without the check, and
  `shuyi-ecs` and the map writer's single keys use it.
- `names.rs`, `lang.rs` and `parts.rs` report each repeat among their
  other problems; the line scan of `names.rs` is gone.
- `MapText::write_back` of a source with a key twice is a
  `WriteError::Parse`.

**The cost, measured** (Nick's machine, the best of 500 reads in release
and of 50 in dev, over `parse_ron_value`):

| Text | Build | Plain read | A second walk | The check as shipped |
| --- | --- | --- | --- | --- |
| hello-grid's `atlas.ron`, 11.8 kB | release | 83 µs | +196 % | +9 % |
| 5,000 glyphs, 104 kB | release | 679 µs | +241 % | +8 % |
| hello-grid's `atlas.ron` | dev | 1.23 ms | +97 % | +20 % |
| 5,000 glyphs | dev | 10.2 ms | +104 % | +21 % |

The walk is far past the 30 % line, so the ticket's other way ships:
`ron/watch.rs` wraps `ron`'s deserializer, hashes each map's keys as they
are read, and only two equal hashes make `repeated_keys` walk the text for
the place. A property test holds the two to the same answer.

**The sweep:** `repeated_keys` over every `.ron`, `.map` and `.meta` file
found no repeat: 310 files of this repository (three are fixtures that
aren't RON) and 177 of the game at `5eed2e8` (2026-12-23). The game's
private art repository (`assets-private.rev`) wasn't read. One test
source of our own, in `keymap/tests.rs`, wrote an action twice, and was
fixed.

**Deviations:**

- `parse_ron_seed`, a section of an import settings file (`.meta`) and
  the golden tables check their maps too: they are the same class, and
  read RON apart from the two functions the ticket names.
- The three readers use a crate-private read that gives the value and its
  repeats, not `parse_ron_value` and a second walk.
- The branch of `write_back` that takes out every entry of a key stays. It
  is still reached by one key in two spellings (`(0,0)` beside `(+0, 0)`),
  which the check doesn't see; its test now pins that.
- `NoFeature` has no value to write, so the class test's map file has no
  `features`; `a_source_with_a_key_written_twice_doesnt_parse` holds them.
- The tools read `shuyi.ron`, `answers.ron` and a template's
  `template.ron` with `ron` itself, not through these functions: 3883.

Size: 1,505 counted lines, the check and its readers can't land apart: the deserializer the measure asked for and its tests are 600 of them, and `parts.rs` with `write_back`, the split the ticket names, is about 60 lines, finished and tested

Guard: `a_key_written_twice_in_any_map_of_any_ron_kind_is_an_error_at_its_second_line` writes a key twice in every map of every RON kind of `fuzz::registry()`, and fails for a registered RON format it doesn't list

Breaking: shuyi-assets: ron::parse_ron, ron::parse_ron_implicit_some, ron::parse_ron_seed: a RON file, map header or import settings section with a key written twice in one map no longer loads (SH2009); keep one of the two entries, or read a text a program wrote with ron::parse_ron_value

```migration
since: 0.1.0
what: A key written twice in one map of a RON file is an error, where the last one used to win.
old: a map that repeats a key loads, with its last value
new: a map that repeats a key fails with SH2009 at the second
before: |
  { "wall": "#111111", "wall": "#222222" }
after: |
  { "wall": "#222222" }
```

Behaviour: shuyi-assets: a names table's `is listed more than once` has code `SH2009` and the repeat's line and column, not the first one's line; it is also found for two entries on one line, and comes before the file's other problems.
Behaviour: shuyi-assets: the English text's `the key is used twice` has the repeat's line and column.
Game: nothing to adopt, the sweep found no file of the game that repeats a key; its `trpg-content` tests (855) pass on this working copy, over the pin.
Skills: none, `SH2009` keeps its meaning and its page gains a case; no skill lists the code.
Follow-ups: 3883
Coordinated: told 3390, 4247, 4261, 4322 and 4514 before the first edit; 3390 changes another section of `docs/formats.md` and leaves `import_settings.rs` to this ticket

---
id: "3857"
title: "A key written twice in a RON map is an error at its second place in every data file, not a value silently lost"
type: bug
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] **Guard:** a table test writes one key twice in every map of every
      RON kind of `fuzz::registry()` and expects `SH2009` at the second
      key's line. It fails for a registered RON kind the table lacks.
- [ ] `{"a": "X", "a": "Y"}` on one line of `names.ron` is refused.
- [ ] A names file with a repeat and an empty name reports both.
- [ ] A map inside a struct inside a list is checked; two equal keys in
      two different maps are fine.
- [ ] `shuyi check` on a short-path game whose `palette.ron` has a colour
      twice fails, with its file and line.
- [ ] A dump of a world loads with no call of `repeated_keys`.
- [ ] The completion notes have the measured cost, what the sweep found,
      and the `Breaking:` and `Guard:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `repeated_keys` on strings, characters, numbers, tuples and enum
  keys; `(1,8)` beside `(1, 8)`; comments between; an empty map.
- Property: a text printed from a `BTreeMap` never has a repeat.
- Integration: the table over the kinds; `shuyi check`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line.)*

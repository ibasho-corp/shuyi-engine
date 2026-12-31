---
id: "3849"
title: "A game on the short path bakes its own data kinds into its pack, measured first"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3811"]
nick_input: none
completed:
---

# 3849 — A game on the short path bakes its own data kinds into its pack

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game on the
   short path (`BasicGame`, ADR-0036) with tables of thousands of rows,
   whose web build parses them as text at every start. The request is
   this engine ticket.
2. **The job:** a game's large data tables load from their binary form
   in a release, as the engine's own files do, so the web build starts
   fast.
3. *(No friction review: a missing feature, to be measured first.)*
4. **The generic shape:** `BasicGame::bake`
   (`crates/platform/src/basic.rs:442`) returns `BasicData::bake`
   (`crates/ui/src/basic.rs:186`): the English, the palette
   and the font atlas, and "the game's own part, whose kinds are its
   own" goes in as its own bytes. A short-path game can't add
   `Bake::asset` or `Bake::under` for its own `Bakeable` kinds, so its
   tables are parsed as text at each start, on the web too. A long-form
   game does this through `GameTools::bake`.
5. **An example from another genre:** a card game's few thousand cards;
   a roguelike's monster and item tables.
6. **What the game does today:** it parses its RON at start and benches
   its start-up with all its content (its `docs/architecture.md`, §15).

**Why 3811 comes first.** To bake a kind, the bake first loads it from
its text (`KindOf::encode`, `crates/assets/src/pack/bake.rs:164`), with
the formats `BasicTools::bake` hands it: `BasicData::<A, T>::formats()`
(`crates/cli/src/basic.rs:501`), a fixed list. A game's own text format
can't get into that list, so a kind added to the bake fails there. 3811
adds the hook, `BasicGame::formats`. The read side has a way today: a
game's `own` function may build its own `Formats` and register
`Packed<K>` in it.

Amended 2026-12-22 (audit): blocked by 3811, whose formats hook the bake
needs, and the design is one stored function on top of it.

## Nick input

None.

## Open questions

- Q1 [fact] Can the web start time be measured? | default: by a manual timed load | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] Where does the fixture live? | default: `crates/platform`'s tests | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) What is the hook's shape? | default: a builder method | settled by agent: Scope, *Settled by the cold read*
- Q4 [fact] Does this need 3811 first? | default: yes | settled by agent: Context, *Why 3811 comes first*

## Scope

**In:**
- **Measure first:** a fixture game on the short path with a
  10,000-row table of its own; `shuyi bench` its start time on the
  native and the web build. If the table's parse costs under 50 ms on
  the web build, stop: close the ticket with the numbers in its
  completion notes.
- **In the same run, time the engine's own small kinds** (the English,
  the palette, the font atlas) as text and baked, native and web. Hello,
  Grid's loose files load in 0.19 ms and its pack in 0.075 ms
  (`docs/formats.md`), so the baked form may earn little there, while
  each change of it moves `pack::VERSION` (33 today). If it saves under
  5 ms on every target, the Playdate included, write a ticket that ships
  those kinds as text (it amends ADR-0023) and names 3831, 3836 and 3837
  as narrowed by it. Change nothing of them here. A large table keeps
  its baked form: the game Visions of Shuyi took 3.7 s to read its data
  as text on a Playdate (game#1026).
- **Either order with 3011:** if 3011 is done, take the Playdate's two
  times for those kinds from its report (`docs/targets/playdate.md`); if
  not, leave that rule's Playdate half open in the notes, and 3011 times
  them.
- Otherwise: `BasicGame::bakes(fn(Bake) -> Bake)`, a builder method
  that stores one function. `BasicGame::bake` applies it to
  `BasicData::bake(stamp)`. It adds a game's own kinds, or a module's.
- Wherever 3811 builds a short-path game's formats, the game's bake adds
  its baked forms to them: `game.bake().register(&mut formats)`.
  `Bake::register` skips a format that is there already, so the engine's
  own three stay as they are, and `own` reads the baked form with the
  formats it asks the game for (3811's method of `BasicGame`; `Own<T>`
  keeps its signature).
- `Bake::check` proves the baked result equal to the source, as for the
  engine's kinds (ADR-0007: the text stays the source of truth).

- **Settled by the cold read:**
  - The measure is native with `shuyi bench`, and web by a manual timed load whose numbers go in the notes; the 50 ms rule reads the web number.
  - The fixture game lives in `crates/platform`'s tests, as a short-path game of one 10,000-row table.
  - `bakes(fn(Bake) -> Bake)` is a builder method of `BasicGame`.

- **From 3848 (done):** a table of rows is a `Table<T>`, an asset kind that
  bakes one file at a time (`Bake::asset::<Table<T>>`), and
  `TableSet::load` reads the baked files with the formats it is given,
  which must hold the bake's (`crates/assets/tests/it/rows.rs` does both).
  The fixture's 10,000 rows may be one.

**Out (do not do):**
- `GameTools::bake` for long-form games (unchanged).
- A new binary format: the pack's existing `Packed<K>` is used.
- A way to add text formats to a short-path game: 3811 does it.

**Estimated size:** about 450 lines (code 100, tests 250, docs 100).

## Implementation steps

1. Read `BasicGame::bake`, `BasicData::bake`, 3811's
   `BasicGame::formats`, `Bake::asset`, `Bake::under` and
   `Bake::register`, and `GameTools::bake`.
2. Write the fixture and measure (`shuyi bench`, native and web). Stop
   here, with the numbers, if it is under 50 ms.
3. Add `BasicGame::bakes`, and register the bake's formats where 3811
   builds the game's.
4. Add the `Bake::check` case and the before-and-after numbers.
5. Add a paragraph to the book's release chapter.

## Acceptance criteria

- [ ] The completion notes give the fixture's start time before the change, native and web, and the engine's small kinds' as text and baked.
- [ ] If it was 50 ms or more: a short-path game's own kind added through `bakes` is read from its baked form in a release export, and `Bake::check` passes on it; the start time after is in the notes.
- [ ] A game that adds nothing through `bakes` bakes byte-for-byte as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `bakes` adds the kind; the empty case is unchanged.
- Integration: the fixture's release export reads the baked table;
  `Bake::check` on it.
- Bench: the fixture's start time.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

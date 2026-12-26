---
id: "2162"
title: "`Dir::opposite` in the core, and Snake's rules on it and on the engine's `ActionIds::id`"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-11-28
---

# 2162 — `Dir::opposite`, and Snake on it and on `ActionIds::id`

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`),
which counts every item of `examples/snake` and names the engine change
that takes each one an author shouldn't have to write. Two of its
**real-time grid** rows, 16 code lines, are this ticket:

- `rules::opposite` (8 lines): the way back from a `Dir`. `Dir`
  (`crates/core/src/grid.rs`, line 60) has `delta` and `ALL` but no
  opposite. Any game on a grid in real time that refuses a turn back into
  its own neck writes it: a snake, a light-trail game (2788), a maze chase
  (2776).
- `rules::id` (8 lines): an action's place in `UiAction::ALL` as an
  `ActionId`. The engine already has it: `ActionIds::id`
  (`crates/ui/src/tick.rs`, line 43), for every `ActionSet`. Snake's rules
  copy it.

## Nick input

None.

## Scope

**In:**
- `Dir::opposite(self) -> Dir`, a `const fn` in `crates/core/src/grid.rs`,
  with its doc and a test that each direction's opposite is the one its
  `delta` negates, and twice is itself.
- `examples/snake/src/rules.rs`: `opposite` removed, `Dir::opposite` used;
  `id` removed, `turns_of` built with `ActionIds::id` (`use
  shuyi::ui::tick::ActionIds`, or the prelude's path if it has one). The
  rules crate stays pure: `shuyi::ui::tick` is in `shuyi`, which snake
  already uses in its rules (`UiAction`, `ActionSet`).

**Out (do not do):**
- Any other change to Snake: the other rows of 2921's table are other
  tickets'.

## Implementation steps

1. Add `Dir::opposite` and its test.
2. Move Snake onto it and onto `ActionIds::id`; its golden test
   (`tests/golden.rs`) and its records must pass unchanged.
3. `cargo xtask template-lines examples/snake`: code down by about 16.

## Acceptance criteria

- [x] `Dir::opposite` exists, documented, tested.
- [x] `examples/snake` has neither `fn opposite` nor `fn id`, and its tests
      (`cargo test -p snake`) pass with the golden table and records
      unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Dir::opposite` for the four directions, and its involution.
- Snake's own tests, unchanged.

## Completion notes

- `Dir::opposite(self) -> Dir`, a `const fn` with `#[must_use]`, in
  `crates/core/src/grid.rs`, with a unit test: each direction's opposite
  has its `delta` negated, differs from it, and twice is itself, and the
  four pairs by name.
- Snake: `rules::opposite` and `rules::id` removed; the turn check reads
  `last.opposite()`, and `turns_of` builds its ids with `ActionIds::id`
  (`use shuyi::ui::tick::ActionIds`; the prelude has no path for it).
  `ActionSet` dropped from snake's `use` line: only `id` read
  `UiAction::ALL`.
- `cargo xtask template-lines examples/snake`: code 937 to 922, down 15:
  the two 8-line functions, less the `use` line `ActionIds` adds.

Deviations:
- `examples/snake/src/rules/tests.rs` changed one line: its `ids` helper
  called the removed `id`, and now calls `a.id()`. The golden table and
  the records are unchanged, and all snake's tests pass.
- No prelude exports `ActionIds`, so `check-imports` refused the path in
  snake's rules: `tools/imports.ron`'s `shuyi::ui::tick` entry, which
  already allowed snake's screens, now allows `examples/snake/src/rules.rs`
  too, its `why` naming `ActionIds`.

Book: none, no chapter of the book uses a direction's way back; the grid
skill's table names `Dir`'s items, and gets `dir.opposite()`.
Skills: `skills/shuyi-stage-grid/SKILL.md`'s `Pos`, `Dir` row names
`dir.opposite()`; no schema, template, format or problem code changed.
Guides: none, no direction, module or move added (a method of `Dir`).

No break: an addition to `shuyi-core`; snake is an example, not API.

Follow-ups: none

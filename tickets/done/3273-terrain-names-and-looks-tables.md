---
id: "3273"
title: "A grid's terrains as two tables: their names for the `.map` legend in the rules, their glyphs and colours for the skin"
type: feature
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 3273 — Terrain names and looks as tables

## Context

Found by 2921's research (`docs/research/2921-where-snakes-lines-go.md`).
Every grid game writes the same three things for its terrains:

- in its rules, `TERRAIN_NAMES: [&str; N]` and `terrain_named(name) ->
  Option<TerrainId>`, the lookup `MapText::new` and `grid_map::parse`
  take for a `.map` legend;
- in its stage, `TERRAIN_LOOKS: [([char; 2], &str, &str); N]`, a unit
  struct `Terrain` and `impl Terrains for Terrain`
  (`crates/ui/src/grid/skin.rs`, line 120), indexing both arrays by
  `TerrainId`.

Snake writes 20 code lines of it (`examples/snake/src/rules.rs` and
`screens.rs`), the tutorial's last step 21
(`site/tutorial/10-ship/crates/game/src/level.rs` and `board.rs`), and
the grid template's part writes it too
(`templates/shuyi-default/stages/top-down-grid/crates/rules/src/lib.rs`
and its stage). Only the names and the looks are the game's.

The names live in the rules (pure; a `.map` is read there) and the looks
in the game's skin (ADR-0002 §4): two tables, not one.

## Nick input

None.

## Scope

**In:**
- `TerrainNames` (in the crate that has `TerrainId` and `grid_map`, so a
  rules crate can use it): `pub const NAMES: TerrainNames =
  TerrainNames::new(&["floor", "wall"]);` with `named(&self, &str) ->
  Option<TerrainId>` and `name(&self, TerrainId) -> Option<&str>`,
  `Copy`, so `MapText::new(FORMAT, move |n| NAMES.named(n))` reads.
- `TerrainLooks` in `crates/ui/src/grid/`: the names and, by
  `TerrainId`, each terrain's two glyphs and colours' names;
  `impl Terrains for TerrainLooks`. Built in a `const`.
- Both public types follow ADR-0039: say in the PR whether each is
  `#[non_exhaustive]` with a constructor (ADR-0151), or listed in
  `tools/exhaustive.ron`.
- `examples/snake`, the tutorial's last step and the grid template's part
  moved onto them; `cargo xtask template-lines` shows each shorter.

**Out (do not do):**
- The arcade part (2787): see the clause below.
- Sprite looks of terrain (the sprite skin's own table).

**Either order with 2787:** if 2787 is done, move its arcade part's
terrains onto the two tables too; if not, nothing to do (2787 writes its
part over what the engine has then).

## Implementation steps

1. Write `TerrainNames` with its tests and a doc example.
2. Write `TerrainLooks` with its tests (the glyph skin paints a map the
   same through it as through a hand-written `Terrains`: a snapshot).
3. Move the three games onto them; the book's chapters that show
   `terrain_named` or `impl Terrains` follow.

## Acceptance criteria

- [x] No `fn terrain_named` and no `impl Terrains` left in
      `examples/snake`, `site/tutorial/10-ship` or the grid template part.
- [x] Their snapshots and golden tables pass unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `named` and `name` round-trip; an unknown name is `None`.
- Snapshot: a map painted through `TerrainLooks` matches the hand-written
  `Terrains`'s picture.

## Completion notes

- `shuyi_core::TerrainNames` (in `grid.rs`, beside `TerrainId`, and in
  `shuyi_core::prelude`): `TerrainNames::new(&[...])` in a `const`,
  `named(&str) -> Option<TerrainId>`, `name(TerrainId) -> Option<&'static
  str>` and `names()`; `Copy`, so `MapText::new(FORMAT, move |n|
  NAMES.named(n))` reads. Unit tests: every name round-trips through its
  id; an unknown name, a name in another case, an empty table and an id
  past the table are `None`. A doc example.
- `shuyi_ui::grid::TerrainLooks` (`skin.rs`, also in
  `shuyi::prelude::grid`): `TerrainLooks::new(names, &[TerrainGlyphs::new(..),
  ..])` in a `const`, with `impl Terrains`. Its `new` asserts one look per
  name, so a table one row short doesn't compile in a `const`. Tests: a
  fixed map painted by the glyph skin through it is the same buffer as
  through the toy's hand-written `Terrains` (and its row reads
  `.,~~:.==`), and a property test over any scene and any area, unknown
  terrain ids included. A doc example.
- ADR-0039: both are `#[non_exhaustive]` with private fields and a `const`
  constructor; neither is in `tools/exhaustive.ron`, and neither
  constructor takes two numbers (ADR-0151).
- Moved onto them: `examples/snake`, the grid template's part (rules and
  stage) and the tutorial. No `fn terrain_named`, `TERRAIN_LOOKS`,
  `struct Terrain` or `impl Terrains` is left in any of them; a game's
  stage keeps `TERRAINS: TerrainLooks`. `cargo xtask template-lines`
  code lines, before → after: snake 911 → 899, grid 924 → 915,
  `site/tutorial/10-ship` 971 → 960. Snake's tests, the template game's
  (made fresh: fmt, clippy, tests, `shuyi check`, `shuyi lint`) and every
  tutorial step's (clippy, tests) pass with their snapshots unchanged.
- Deviation: the ticket put `TerrainNames` "in the crate that has
  `TerrainId` and `grid_map`", which are two crates. It is in
  `shuyi-core`, with `TerrainId`: every rules crate has it, and the
  `.map` reader takes any `Fn(&str) -> Option<T>`, so it needs nothing
  of `grid_map`.
- Deviation: the ticket named only the tutorial's last step, but every
  step from 02 to 10 wrote the same code, and the book's chapter 2 shows
  step 02's. All nine steps moved (their patches re-recorded with
  `cargo xtask tutorial-steps --record`), so the tutorial never changes
  its terrains between two steps. `cargo xtask exercises 02-board` and
  the `wall-look` try pass: its edit's `find` is still in the new row.
- `examples/hello-grid` and the toy (`crates/ui/src/toy/grid.rs`) still
  write their own `Terrains`. No ticket: hello-grid's files test reads
  its looks as tuples to build its tileset, and the toy's hand-written
  table is what the new snapshot compares against.
- The game: `gh search code --repo Zafnok/visions-of-shuyi 'impl Terrains'`
  finds its own `TerrainLooks<'_>` in `crates/ui/src/map_view/scene.rs`.
  The engine's type of the same name is new under `shuyi::prelude::grid`;
  a type the game defines wins over a glob import, so nothing in the game
  must change.

No `Breaking:` line: `TerrainNames` and `TerrainLooks` are additions.

Book: the box-pusher's step 2 (`site/content/learn/book/box-pusher/02-board.md`) and step 10's "Where next" are updated.

Skills: `skills/shuyi-stage-grid/SKILL.md` names `TerrainNames` and `TerrainLooks`, and the template's `TERRAIN_NAMES.named` and `TERRAINS`.

Guides: none, no direction, module or move is added.

Follow-ups: 2875 (two findings of CodeRabbit's review of #724, in tutorial code this PR didn't change)

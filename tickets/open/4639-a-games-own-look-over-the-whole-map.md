---
id: "4639"
title: "The grid kit leaves room for a game's own look: plain data over the whole map in its scene, and a step between the ground's pictures and their tint"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4639 — The grid kit leaves room for a game's own look: plain data over the whole map in its scene, and a step between the ground's pictures and their tint

## Context

A request from a game on the engine, from two rows of its friction list.

1. **The game tickets:** game#1316 and game#1356, both done with a
   workaround. Neither is a blocker of this one.
2. **The job in one sentence:** draw something of the game's over the
   whole map, or stand something tall on the ground, without copying the
   kit's painter.
3. **The friction numbers:** game#1316: an estimate of 300 lines, 307
   measured (1.0×), about 15 of them the workaround.
   game#1356: an estimate of 600 lines, 638 measured (1.1×), about 40 of
   them the workaround, which reads back what the ground painted and
   paints its tint a second time. Outcome 3 for both: kept in the game for
   now.
4. **The generic shape:**
   - `MapScene<U>` (`crates/ui/src/grid/scene.rs`) carries units and no
     other data of the game's. A look that belongs to the map and not to a
     unit (drifting leaves, a ripple where something fell, birds) has no
     place in it, so the game wraps the scene and the skin.
   - `UnitPainter<U>` (`grid/skin.rs`) has three steps: under the units,
     the units, over them. The first comes after the ranges are laid on.
     In `SpriteSkin::paint` the ground's pictures and their tint are one
     step (`ground::paint`, then `paint_tints`), so a tall tree is either
     under no range's colour or over it.
5. **An example from another genre:** a farming game's cloud shadows and
   its tall crops, a city builder's birds and cranes.

## Nick input

None.

## Scope

**In:**
- **A step on the ground.** `UnitPainter` gains a provided `paint_ground`:
  after the ground's own pictures, before their tint and the ranges. What
  it paints is tinted, flashed and shaded with the tiles it covers. On the
  glyph and one-bit skins it comes at the same place in their order. It
  does nothing unless the painter says.
- **A place for the game's data.** The scene carries one value of the
  game's own type, plain data like the units, which its painter reads in
  every step. The type is the game's; with none, nothing changes.
  - The shape is the worker's to settle, in an ADR, by this rule: no game
    that writes `MapScene<Piece>`, `MapScene::new` or `impl
    UnitPainter<Piece>` today may stop compiling. A second type parameter
    with a default (`MapScene<U, M = ()>`) is the first to try. If type
    inference breaks `MapScene::new` with it, use a type the painter names
    (`type Map`) or a wrapper scene instead.
- The scene stays comparable and printable, so a test reads what is over
  the map without painting it.
- The toy game shows both: a tall picture on the ground under an open
  range, and a drifting overlay.
- **Either order with 3221:** if 3221 is done, its rule that skips a tile
  with nothing to tint still sees what `paint_ground` painted; if not,
  3221 keeps the step between the pictures and the tint.
- Additive. `cargo xtask api` must show no break. No dependency. The
  game's PR that moves the pin follows this one and drops its two
  workarounds.

**Out (do not do):**
- Particles (2103) and weather (2370), both parked.
- Pictures blended to glow.
- Pictures placed by hand in the map's file, and those that hide a unit
  behind them: 4191.
- Sorting tall pictures with the units.

**Estimated size:** about 800 lines (code 280, tests 380, docs 140).

## Implementation steps

1. The ADR, after trying the default type parameter on the toy, the
   template and hello-grid.
2. Split `ground::paint` into its pictures and its tint, with the step
   between, and give the glyph skin the same place.
3. The scene's data, handed through to each step.
4. The toy, its snapshots, `skills/shuyi-stage-grid/SKILL.md` and the
   book's grid chapter.

## Acceptance criteria

- [ ] A picture painted in `paint_ground` over two tiles, one in a range, takes the range's colour on that tile alone.
- [ ] It lies under the path, the units and the cursor, in each skin.
- [ ] A painter reads the scene's own data in all four steps, and a test compares two scenes that differ only in it.
- [ ] The template's and the examples' grid code compiles unchanged, and `cargo xtask api` reports no break.
- [ ] Every grid snapshot of today is unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order of the steps, by a painter that records its calls.
- Snapshot: the toy's two looks, in the sprite and the glyph skin.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

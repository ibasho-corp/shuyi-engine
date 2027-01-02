---
id: "4639"
title: "The grid kit leaves room for a game's own look: plain data over the whole map in its scene, and a step between the ground's pictures and their tint"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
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

- [x] A picture painted in `paint_ground` over two tiles, one in a range, takes the range's colour on that tile alone.
- [x] It lies under the path, the units and the cursor, in each skin.
- [x] A painter reads the scene's own data in all four steps, and a test compares two scenes that differ only in it.
- [x] The template's and the examples' grid code compiles unchanged. (`cargo xtask api` reports one break, which none of them meets: the completion notes' `Breaking:` line.)
- [x] Every grid snapshot of today is unchanged.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order of the steps, by a painter that records its calls.
- Snapshot: the toy's two looks, in the sprite and the glyph skin.

## Completion notes

- **The shape:** `MapScene<U, M = ()>` with a field `map: M`, set by
  `MapScene::with_map`; `UnitPainter` and `GridSkin` take the same second
  parameter with the same default (ADR-0331). Type inference holds: the
  template's `GridSkin::<Piece>::view_tiles(..)` and every `MapScene::new`
  compile as they were, so no wrapper was needed.
- **The ground step:** `UnitPainter::paint_ground`, between the ground and
  every tint in the glyph, one-bit and sprite skins, and on the sprite
  skin's glyph ground. What it paints is moved under the glyphs and loses
  its sort keys, keeping their order, so `pieces::paint` stands tall trees
  there. A tile with something laid on it is tinted whole. A tile that
  would change is drawn as what it becomes before the step, so cells
  laid there stay, and a painter may seal the buffer or fill cells.
- **A limit:** a one-bit style that fills its ranges shows a laid picture
  over the fill, as one bit has no tint; cells laid there are filled as the
  ground's are.
- **With a light per tile (3286, merged into this branch):** a picture
  laid on the ground is lit as the ground's own are, inside each tile by
  that tile's light and cut at its edges (ADR-0331, 7). `with_map` keeps
  the scene's marks.
- **The toy:** `shuyi_ui::toy::grid::grove::Grove`, trees on the ground
  under an open range and leaves drifting over the map, with a snapshot in
  each skin. No snapshot of before changed.
- **One break:** `MapPicture::paint` with its type spelled out takes two
  types now. Neither this repository nor the game writes it so.
- **The searches** behind this and the `Behaviour:` line: the game's code
  for `every_field_is_listed`, `UnitPainter<`, `MapPicture::paint` and
  `paint::<`.
- 3221's clause on this ticket now says what holds.

Size: 1,541 counted lines, the ground step and the scene's data change the same traits, skins and ADR, and the last 400 are the review's fixes and the join with 3286's lights, finished and tested
Follow-ups: none
Game: game#1287 (small adoptions land in the PR that moves the pin): that PR drops the two workarounds of game#1316 and game#1356
Breaking: shuyi-ui: `MapPicture::paint` takes two generic types: a call that spells the first out adds the second, `MapPicture::paint::<Piece>(..)` becomes `MapPicture::paint::<Piece, _>(..)`; a call that leaves them out stays as it is

```migration
since: 0.1.1
what: MapPicture::paint names the type of the scene's own data too, after the units' type.
old: MapPicture::paint::<U>
new: MapPicture::paint::<U, M>
before: |
  MapPicture::paint::<Piece>(&looks, skin, units, &scene, console, blank)
after: |
  MapPicture::paint::<Piece, _>(&looks, skin, units, &scene, console, blank)
find: ["MapPicture::paint::<Piece>("]
```

Behaviour: shuyi-ui: a `MapScene` printed with `{:?}` ends with one more field, `map: ()`; a game's test that lists the scene's fields by name adds it
Coordinated: no peers told (the conductor's instruction)

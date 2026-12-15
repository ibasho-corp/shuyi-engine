---
id: "3289"
title: "Painted pictures and atlas sprites carry a sort key, and named bands put the engine's own marks over a game's units"
type: feature
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3282"]
nick_input: none
completed:
---

# 3289 — Sort keys on painted pictures and atlas sprites, and named bands

## Context

3282 (ADR-0196) gave `Sprite` and `Overlay` a `SortKey` (`z`, then the
foot's `y`, then `order`), and the frame keeps its items in draw order
by it. It kept to its scope, sprites and rectangles: a `PaintedSprite`
(ADR-0078) is drawn with the default key. But a sprite atlas's sprites
(ADR-0157, `frame::atlas::sprite`) are `PaintedSprite`s, so a game that
packs its units into an atlas, as a game with many small pictures
should, can't key them by their feet: they sort as band 0, row 0, and
stand under every keyed sprite of their layer.

**Named bands** (the retro of PRs #720–#830, 2026-12-04, reading #822).
A key's `z` is a bare `i32` (`SortKey::band(z)`), and the engine names
no band. The book (*What is drawn in front*) and the `shuyi-screen`
skill tell a game to key its units with `SortKey::band(1)`. The engine's
own `Over` items keep the default key, band 0:
- the key caps' arrow cluster (`crates/ui/src/frame/key_cap.rs:238`,
  `arrows_sprite`);
- the threat tints (`crates/ui/src/grid/threat.rs:381`);
- the grid sprite skin's cursor corner marks
  (`crates/ui/src/grid/sprite.rs:178`, `paint_own_cursor`).

So a game that keys its `Over` units as the book says draws them over
the cursor's marks, the threat tints and the key caps. Nothing gives the
engine's kits and a game a shared word for "over the units". ADR-0196's
*Consequences* says so only of a game's own health bar.

## Nick input

None. Nick's decision of 2026-12-01 (`docs/decisions.md`, *what 1.0 is
for*) made draw order part of 1.0; this extends it to the pictures it
left out.

## Scope

**In:**
- `PaintedSprite` gets a `sort: SortKey` (default from
  `PaintedSprite::new`, so no game changes a line), and `Item::sort`
  gives it.
- `PaintedSprite::foot` and `sorted_by_foot`, as `Sprite` has them (a
  painted picture has no `base`: the bottom row of its `dest`), and
  `with_sort`.
- `frame::atlas::sprite` keeps the key it is given or offers one: the
  smallest change that lets a game key an atlas sprite.
- Its snapshot line ends with ` sort=z,y,order` when it isn't the
  default, as a sprite's does.
- Two of the render card's sorted sprites (`raster::card`, `sorted`) are
  atlas sprites, so the window is held to the raster for them.
- **Named bands**, as `SortKey` constants: `GROUND` (equal to
  `DEFAULT`, so every item without a key stays ground), then `UNITS`,
  `EFFECTS` and `UI`, in that order. Leave room between them for a
  game's own bands (`SortKey::band(n)` stays), and say the numbers in
  the rustdoc. They are `const`s on a plain value (ADR-0039 kind 1), so
  they add no type.
- **The engine's own `Over` items go in `UI`:** the key caps' arrow
  sprite (`key_cap.rs:238`), the threat tints (`grid/threat.rs:381`)
  and the grid sprite skin's cursor marks (`grid/sprite.rs:178`). The
  tints and the marks then stay over a game's `UNITS`, as the glyph look
  draws them over the units' glyphs. Grep `crates/ui/src` for
  `Layer::Over` outside tests for any other item the engine adds, and
  key it too.
- The book's *What is drawn in front* (`frame-and-skins.md`) and the
  `shuyi-screen` skill use the names: units in `SortKey::UNITS`, a bar
  beside them in `EFFECTS` or `UI`, in place of `band(1)` and "a higher
  band".

**Out (do not do):**
- anything 3282 left out: cameras (1120), sorting across layers or of
  gizmos.
- Keys for the engine's `Under` items: they stay ground.

**Estimated size:** about 400 lines (code 120, tests 200, docs 80).

## Implementation steps

1. The field, its constructor default, `Item::sort`, the helpers.
2. The snapshot line.
3. The atlas sprite and the render card.
4. The bands (`crates/ui/src/frame/glyph_buffer/sort.rs`), and the
   engine's `Over` items keyed `UI`. Re-bless the snapshots that change:
   their lines gain ` sort=…` and move to the end of their layer. Search
   the game at its pin for frame snapshots holding threat tints, cursor
   marks or key caps (`gh search code --repo ibasho-corp/visions-of-shuyi
   'sort=' path:snapshots`, and its `.snap` files naming those items),
   and write a `Behaviour:` line saying its pin move re-blesses them.
5. The book's *What is drawn in front* (`frame-and-skins.md`) and the
   `shuyi-screen` skill name painted pictures, atlas sprites and the
   bands.

## Acceptance criteria

- [ ] An atlas sprite keyed by its foot is drawn in front of a sprite
      higher on screen in its layer, added in either order: a unit test.
- [ ] A frame whose painted pictures keep the default key draws as
      before. No checked-in snapshot changes but the render card's and
      those holding the engine's `Over` items, which now carry
      ` sort=` with the `UI` band.
- [ ] `GROUND == DEFAULT < UNITS < EFFECTS < UI`, with room between each
      (a unit test).
- [ ] A sprite keyed `UNITS` and added after them is drawn under the key
      caps' arrows, the threat tints and the grid sprite skin's cursor
      marks (a unit test for each).
- [ ] No break of the public API: CI's `api` job finds none. The bands
      are additive, and the completion notes have a `Behaviour:` line for
      the engine's `Over` items' new order.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the foot, the default key, an atlas sprite sorted among sprites;
  the bands' order; a `UNITS` sprite under each engine `Over` item.
- Snapshot: the render card, and those the engine's `Over` items change.

## Completion notes

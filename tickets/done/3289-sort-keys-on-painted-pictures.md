---
id: "3289"
title: "Painted pictures and atlas sprites carry a sort key, and named bands put the engine's own marks over a game's units"
type: feature
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["3282"]
nick_input: none
completed: 2026-12-19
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
- the threat tints (`crates/ui/src/grid/threat.rs`,
  `threat_overlays_shaped`);
- the grid sprite skin's cursor corner marks
  (`crates/ui/src/grid/sprite.rs`, `paint_own_cursor`).

So a game that keys its `Over` units as the book says draws them over
the cursor's marks, the threat tints and the key caps. Nothing gives the
engine's kits and a game a shared word for "over the units". ADR-0196's
*Consequences* says so only of a game's own health bar.

## Nick input

None. Nick's decision of 2026-12-01 (`docs/decisions.md`, *what 1.0 is
for*) made draw order part of 1.0; this extends it to the pictures it
left out.

## Open questions

- Q1 [fact] Do the files and lines the steps name still hold, 15 days on? | default: yes, but for the line numbers | settled by doc: `crates/ui/src/grid/sprite.rs` (`paint_own_cursor`), `crates/ui/src/grid/threat.rs` (`threat_overlays_shaped`); 4120 changed only how the frame sorts
- Q2 [technical] Which numbers do the named bands take? | default: 0, 100, 200, 300 | settled by agent: ADR-0245 §2, `crates/ui/src/frame/glyph_buffer/sort.rs`
- Q3 [technical] Which other engine `Over` items go in `UI`? | default: those each painter adds last (the glyph look's cursor marks); not the path's arrowhead or the tile flash, which a unit painter's own marks go over | settled by agent: ADR-0245 §3
- Q4 [technical] Does `atlas::sprite` take a key? | default: no, its result takes `with_sort` and `sorted_by_foot` | settled by agent: ADR-0245 §1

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
  sprite (`key_cap.rs`, `arrows_sprite`), the threat tints
  (`grid/threat.rs`) and the grid sprite skin's cursor marks
  (`grid/sprite.rs`, `paint_own_cursor`). The tints and the marks then
  stay over a game's `UNITS`, as the glyph look draws them over the
  units' glyphs. Grep `crates/ui/src` for `Layer::Over` outside tests
  for any other item the engine adds, and key it too: the glyph look's
  cursor marks (`grid/glyph/cursor.rs`, and its flat cursor in
  `grid/glyph/style.rs`) are keyed `UI`; the path's arrowhead and the
  glyph look's tile flash stay default (Q3).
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

- [x] An atlas sprite keyed by its foot is drawn in front of a sprite
      higher on screen in its layer, added in either order: a unit test.
- [x] A frame whose painted pictures keep the default key draws as
      before. No checked-in snapshot changes but the render card's and
      those holding the engine's `Over` items, which now carry
      ` sort=` with the `UI` band.
- [x] `GROUND == DEFAULT < UNITS < EFFECTS < UI`, with room between each
      (a unit test).
- [x] A sprite keyed `UNITS` and added after them is drawn under the key
      caps' arrows, the threat tints and the grid sprite skin's cursor
      marks (a unit test for each).
- [x] No break of the public API: CI's `api` job finds none. The bands
      are additive, and the completion notes have a `Behaviour:` line for
      the engine's `Over` items' new order.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the foot, the default key, an atlas sprite sorted among sprites;
  the bands' order; a `UNITS` sprite under each engine `Over` item.
- Snapshot: the render card, and those the engine's `Over` items change.

## Completion notes

Done as the ticket says: `PaintedSprite` has a `sort`, `foot`,
`sorted_by_foot` and `with_sort`, `Item::sort` gives it, and its snapshot
line ends with ` sort=…`. `frame::atlas::sprite` keeps its signature: its
result is keyed with those two calls (its rustdoc shows how). Two of the
render card's sorted sprites (the fifth and the eighth, the eighth no longer tinted) are drawn from an
atlas holding the test card, `card/sorted`. `SortKey::GROUND` (0, equal to
`DEFAULT`), `UNITS` (100), `EFFECTS` (200) and `UI` (300) are constants.
The key caps' arrows, the threat tints and both grid looks' cursor marks
are keyed `UI`. ADR-0245 records it, amending ADR-0196 §1.

Deviations:

- The ticket's line numbers had moved (Q1); the text names the functions
  instead.
- The grep found three more engine `Over` items. The glyph look's cursor
  marks (pulsing and flat) are keyed `UI`, as the sprite skin's are. The
  path's arrowhead and the glyph look's tile flash keep the default key:
  each is added before a unit painter's `paint_over`, and
  `what_lies_over_the_units_is_painted_under_the_cursor` holds that a
  painter's marks go over the arrowhead; `UI` would reverse that (Q3).
  Text runs (`TextStyle`) and the toy game's pieces are a game's own
  items, placed where it asks, and keep the key it gives.
- The snapshots that changed: the render card's (its two atlas sprites)
  and those holding the cursor marks and the key caps' arrows, which gain
  ` sort=300,0,0`. No line moved: each mark was already the last thing
  its painter added to `Over`. No checked-in snapshot holds threat tints.

The game: searched with `gh search code --repo
ibasho-corp/visions-of-shuyi 'cursor' --extension snap` (about 30
snapshots: battle, world map, key caps, controller tips, Playdate,
scene camera), `'sort=' --extension snap` (none: the game keys no unit
yet) and `'arrows.png'` (`it__key_caps__a_tip_draws_the_arrow_keys_as_their_picture.snap`).
Their lines for the cursor marks and arrow sprites gain ` sort=300,0,0` at
the pin move, which re-blesses them; their order doesn't change.

Behaviour: shuyi-ui: the key caps' arrow sprite, the threat tints and the grid looks' cursor marks (sprite skin and glyph look) are keyed `SortKey::UI` (z 300): a game's items keyed below 300 and added after them are drawn under them, not over, and their snapshot lines end with ` sort=300,0,0`; the game's pin move re-blesses its snapshots holding them.

No break: `PaintedSprite` is `#[non_exhaustive]`, so its new field adds
to it; the bands, `foot`, `sorted_by_foot` and `with_sort` are additions.

Book: `site/content/learn/book/frame-and-skins.md`, *What is drawn in
front*, names the bands, painted pictures and atlas sprites, and the
engine's marks in `UI`.

Skills: `skills/shuyi-screen/SKILL.md`'s paragraph on sort keys says the
same.

Game: nothing to adopt, the pin move only re-blesses the snapshots above.

Follow-ups: none

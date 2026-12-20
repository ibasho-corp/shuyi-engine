# ADR-0245: Painted pictures carry a sort key, and the bands are named

- **Status:** Accepted
- **Date:** 2026-12-19
- **Related tickets:** 3289 (this), 3282 (the sort key), 4120 (sorted
  once, at the seal)
- **Amends:** ADR-0196 §1 (a painted picture carries a key of its own; the
  bands have names)
- **Governs:** `crates/ui/src/frame/painted.rs`,
  `crates/ui/src/frame/atlas.rs`,
  `crates/ui/src/frame/glyph_buffer/sort.rs`,
  `crates/ui/src/frame/key_cap.rs`, `crates/ui/src/grid/threat.rs`,
  `crates/ui/src/grid/sprite.rs`, `crates/ui/src/grid/glyph/cursor.rs`,
  `crates/ui/src/grid/glyph/style.rs`

## Context

ADR-0196 gave `Sprite` and `Overlay` a `SortKey` and left a painted
picture (`PaintedSprite`, ADR-0078) at the default key. A sprite atlas's
sprites (ADR-0157, `frame::atlas::sprite`) are painted pictures, so a game
that packs its units into an atlas couldn't key them by their feet: they
sorted as band 0, row 0, under every keyed sprite of their layer.

A key's `z` was a bare `i32` with no named band. The book and the
`shuyi-screen` skill told a game to key its units `SortKey::band(1)`,
while the engine's own marks over the map (the grid's cursor marks, the
threat tints, the key caps' arrows) kept the default key, band 0. A game
that keyed its `Over` units as the book said drew them over those marks.
Godot (`z_index` with named canvas layers), Unity (named sorting layers)
and Bevy (a `z` the user picks) all give a game a shared word for "over
the units", or leave it entirely to the game; ADR-0196 did neither.

## Decision

1. **A painted picture is keyed as a sprite is.** `PaintedSprite` has a
   `sort: SortKey`, `SortKey::DEFAULT` from `PaintedSprite::new`, and
   `Item::sort` gives it. `PaintedSprite::foot` is the bottom row of its
   `dest` (it has no `base`), and `sorted_by_foot` and `with_sort` are
   as a sprite's. `frame::atlas::sprite` keeps its signature and returns
   the picture at the default key; a game keys it with those two calls.
   Its snapshot line ends with ` sort=z,y,order` when the key isn't the
   default.
2. **The bands are named**, as `SortKey` constants: `GROUND` (0, equal
   to `DEFAULT`, so every item without a key stays ground), `UNITS`
   (100), `EFFECTS` (200) and `UI` (300). They are 100 apart, so a game's
   own bands (`SortKey::band(n)`, which stays) fit between them.
3. **The engine's own marks drawn last are in `UI`**: the key caps'
   arrow sprite, the threat tints, and the cursor marks of the grid's
   sprite skin and glyph look. Each was already the last thing its
   painter added to `Over`, so a frame the engine alone draws keeps its
   order; a game's `UNITS` added after them are now drawn under them.
   The engine's other `Over` items keep the default key: the path's
   arrowhead and the glyph look's tile flash go under what a unit
   painter lays over the units (`paint_over`), as the sprite skin's tests
   hold, and a `UI` key would lift them over it. `Under` items stay
   ground.

## Consequences

- A game keys atlas units by their feet, among its sprites, in any order;
  two of the render card's sorted sprites are atlas sprites, so the
  window is held to the raster for them.
- Snapshots holding the engine's marks gain ` sort=300,0,0` on those
  lines; their order doesn't change.
- A game that keys its units `band(1)`, as the book said, still draws
  them under the engine's marks now, and over its own default-keyed
  `Over` items, as before.
- A game's own `Over` item that should stay over the engine's marks
  needs a band above `UI`.

## Alternatives considered

- **`atlas::sprite` taking a key.** A sixth argument, and an API break,
  for what `.with_sort(..)` on its result already does.
- **Named bands as an enum.** A new type a key would have to convert
  from, and no room for a game's own bands between two names; constants
  on the plain value add no type (ADR-0039 kind 1).
- **Bands 1, 2, 3.** No room between them for a game's own band.
- **Every engine `Over` item in `UI`.** It would lift the path's
  arrowhead and the tile flash over a unit painter's own marks,
  reversing an order the skins' tests hold.

---
id: "3286"
title: "A light per tile in the grid scene, and tile marks the kit's skins leave to the game"
type: feature
milestone: After MVP
tier: 0
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 3286 — A light per tile in the grid scene, and tile marks the kit's skins leave to the game

## Context

1. **The game ticket:** game#1458,
   [Dark floors on the tactics kit's per-tile light](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1458-dark-floors-on-the-tactics-kits-per-tile-light.md)
   (it lands with game#1278's PR, ibasho-corp/visions-of-shuyi#978).
   Nick said yes to this ticket on 2026-12-03.
2. **The job:** darken the tiles of a grid map that the player can't
   see, each by a light of its own, and show a game's own marks on some
   tiles (a pair of eyes in the dark) without the kit drawing them as
   ranges.
3. **The friction numbers** (the game's `docs/engine/friction.md`, row
   of 2026-12-03, game 1278): estimate 650, measured 806 (1.2×), net
   +784, area `grid skin`. Signals: workaround **yes**. Outcome 1, tactics kit:
   the kit lights only a whole map (`MapLook::light`), and it paints
   every `RangeLayer` of a scene as a range (tint, outline, spread
   from the selected unit, relief). The game works round both:
   - it clones the scene each frame and takes its own layers off it
     before the kit's skin paints (`MapSkin::paint_drifting`), then
     wraps its `UnitPainter` to paint them;
   - to shade only some tiles in the sprite skin, its `paint_under`
     copies every ground `Sprite` the kit drew on a dark tile and draws
     it again over it, clipped to the tile, with `Paint::Shaded(dark)`.
     On a dark floor that is about twice the ground's sprites. In the
     glyph skin it shades each cell's colours with `Light::apply` by
     hand.

   Both are marked `// engine-friction: 1458` in the game.
4. **The generic shape:** a **light per tile** in `MapScene`, which
   every kit skin shades that tile by (the sprite skin its ground
   pictures, as it does a map's light today; the glyph skin its cells'
   colours by the same `Light`), and **tile marks**: named tile layers
   a scene carries for the game's own `UnitPainter`, which no kit skin
   paints.
5. **Other games:** a roguelike shades the tiles its hero remembers
   but doesn't see now (2120's remembered tiles); a farming game's night
   map has lamps that light the tiles round them; a puzzle game dims
   the tiles a move can't reach. A game's own marks: a roguelike's
   footprints, a farming game's watered-soil sparkles. None of it names
   a unit, faction or class.

Near it, and not this ticket's job: 2120 (parked: field of view, which
tiles a viewer sees; this ticket shows the answer, whatever computed
it), 2328 (parked: 2D point lights in free space, normal maps), 2713
(parked: RTS fog per team, `TeamView`), 2742 (parked: the crawl view's
darkness). Each could set this ticket's per-tile light when it lands.

What the code has today (checked at `origin/main`, 2026-12-03):

- `TileView { terrain, flashes, becomes }` (`crates/ui/src/grid/scene.rs`),
  under ADR-0039 since 3901: `#[non_exhaustive]`, built with
  `TileView::new(terrain)` and its other fields assigned;
- `MapLook::light`, one light name for the whole map, read by the
  sprite skin's ground (`crates/ui/src/grid/sprite/ground.rs`,
  `looks.lights.get(&scene.look.light)` → `Paint::Shaded`); the glyph
  skin reads no light;
- `Looks::lights`, the game's `Lighting` by name
  (`crates/ui/src/grid/skin.rs`);
- `RangeLook::Fill { skip }` skips some ranges on the one-bit fill;
  `RangeLook::Tint` skips none (`crates/ui/src/grid/glyph/style.rs`).

## Nick input

None.

## Scope

**In:**
- **`TileView::light: Option<String>`**: the name of a light of
  `Looks::lights` that tile is in, in place of the map's;
  `None` = the map's (`MapLook::light`), as today. `MapScene::light_tile`
  (or the shape ADR-0039 and ADR-0151 prefer) sets it on a visible
  tile. A name `Looks::lights` doesn't have counts as the map's light.
  - The **sprite skin** shades a tile's own picture and every layer
    picture it draws inside that tile by the tile's light: a picture
    that spans tiles of different lights (a corner picture, a prop) is
    clipped per tile, each part in its tile's light.
  - The **glyph skin** shades the tile's cells, glyph and background
    colours, by `Light::apply`, after the ranges' tints, so a range on
    a dark tile reads dark too. Today the glyph skin applies no light
    at all, and it still applies none to a tile whose light is `None`
    (the map's light stays a picture look).
  - The **one-bit style** (`GlyphStyle` with `RangeLook::Fill`) does as
    the glyph skin; a game maps the shaded colours to patterns as it
    does any colour.
- **`MapScene::marks: Vec<RangeLayer>`** (or `TileMarks`): named tile
  layers in the scene that no kit skin paints, for the game's
  `UnitPainter` to read (`paint_under`, `paint_over`). `MapScene::mark`
  adds one as `tint` adds a range, its tiles filtered to the view.
  `to_text` lists them after the ranges.
- **`TileView`'s new field.** **From 3901 (done):** `TileView` is
  `#[non_exhaustive]` (ADR-0039 kind 3, a view a skin reads), built with
  `TileView::new(terrain)` and out of `tools/exhaustive.ron`. Add
  `light` as an additive field, starting at none in `TileView::new` and
  assigned (ADR-0151), with no `Breaking:` line for it. 3901's
  `Breaking:` line carries the game's finds for the move: its struct
  literal in `crates/ui/src/map_view/glyph/tests.rs` and its
  field-by-field destructure in `crates/ui/src/map_view/sprite.rs`'s
  every-field test,
  which the game's PR that moves the pin updates. Found on 2026-12-03,
  the game pinning engine `81ff016feb4c4c5dc6edb73a4df526f7b4c24128`
  (`gh api repos/ibasho-corp/visions-of-shuyi/contents/shuyi-engine.rev`):
  `gh search code --repo ibasho-corp/visions-of-shuyi 'TileView'` lists
  those two among its code, beside `map_view.rs` and `map_view/scene.rs`
  (a re-export, no literal) and a proptest regression file (a printed
  value); `git grep -n "TileView {" origin/main -- crates` finds only
  the two.
- The game's PR that moves the pin follows this one (game#1458).

**Out (do not do):**
- Computing which tiles are seen (2120), light sources or how far they
  reach (2328, game#1445): the game sets each tile's light.
- A soft edge between lights: a game picks an edge tile's light itself
  (the game has `dark` and `dark_edge`).
- Animating a light over time (2369).
- How the window draws many lights in few draw calls: 3228 does it (the
  light travels in each sprite's vertices).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. `TileView::light`; `MapScene::light_tile`; `to_text` marks a tile
   with a light (a column of its own, or a letter, as the ranges are).
2. The sprite skin's ground (`sprite/ground.rs`): the paint of each
   picture per tile, from the tile's light, else the map's; a picture
   crossing tiles of different lights drawn once per light, clipped.
   Keep the common case (every tile the map's light) drawing exactly
   the sprites it draws today: a corner picture over a skipped tile is
   already several clipped parts (`paint_corners`, `parts`), and stays
   so.
3. The glyph skin (`glyph/style.rs`, `draw_tiles_shown`): after a
   tile's tints, shade its two cells by its light, if it has one.
4. `MapScene::marks` and `MapScene::mark`; no skin paints them; the
   module docs say what they are for.
5. `TileView` is out of `tools/exhaustive.ron` already (3901), and
   `TileView::new` takes no two neighbouring numbers (ADR-0151), so it
   has no entry in `tools/constructors.ron`, which lists only the
   exceptions; the book's grid chapter and
   the `shuyi-stage-grid` skill (the grid kit's table) say what a tile's
   light and the marks are.

## Acceptance criteria

- [x] A tile with a light is shaded by it in the sprite skin (its
      pictures' paint) and the glyph skin (its cells' colours), and a
      tile without one is drawn as today (the snapshots don't change).
- [x] A picture crossing a lit and an unlit tile is drawn in each
      tile's light, clipped, and with every tile the map's light the
      frame's sprites are the same as today's (their count and their
      clips, a corner picture's parts included).
- [x] A scene's marks are kept and filtered to the view, and no kit
      skin paints them (a test paints a scene with marks and without:
      the same frame).
- [x] The book is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/shuyi-stage-grid`) is updated, or the completion notes have a `Skills:` line saying why not.
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a tile's light in each skin; an unknown light name; a
  picture across two lights; marks filtered to the view and unpainted.
- Property: over random scenes, a scene with no tile lights paints the
  same frame as before this ticket.
- Snapshot / integration: a sprite and a glyph frame with a dark
  region.

## Completion notes

`TileView::light`, `MapScene::light_tile`, `MapScene::marks` and
`MapScene::mark`. Additions only. With none of them used, every frame and
every scene text is as before: no snapshot changed.

- The sprite skin cuts a picture over tiles in two lights at the tiles'
  edges, a part per tile. It compares what the lights do, not their names,
  so two names of one light, or an unknown name beside the map's, cut
  nothing.
- The tints of the sprite skin (ranges, flashes) are not shaded by a tile's
  light, as they aren't by the map's. On the glyph skin they are, as the
  ticket asks: a range blends into the cells it shades. The lines round a
  range and an inverted flash are rectangles over the cells, and stay
  unshaded there.
- The glyph skin shades a tile shown as what it would become too, and no
  tile off the map: there is no ground there.
- `to_text` writes a tile's light after its ranges (`grass+m@dark`), and a
  line for each layer of marks under the rows (`mark eyes (3,4)`).
- Marks are `RangeLayer`s, as the ticket offers: no second type for the
  same data.
- The book page was at its word cap, so other sentences of it are shorter.
- No guide changed: this adds no direction, module or move.
- 4639 changes the same scene and skins on its own branch, and isn't
  merged. Whichever lands second carries `marks` in its
  `MapScene::with_map`, and decides the light of what a painter lays on the
  ground over a tile with a light of its own: there it takes the map's.

Follow-ups: 4639
Game: game#1458
Coordinated: no peers told (the conductor's instruction)

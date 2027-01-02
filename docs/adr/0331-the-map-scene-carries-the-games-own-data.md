# ADR-0331: The map scene carries the game's own data, and a painter lays things on the ground under its tint

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 4639 (this), 3250 (pictures taller than their tile),
  3221 (the ground's allocations), 4191 (pictures placed by hand)
- **Extends:** ADR-0039 §7 (a trait a game implements may also gain a type
  parameter, if it has a default)
- **Governs:** `crates/ui/src/grid/scene.rs`, `crates/ui/src/grid/skin.rs`,
  `crates/ui/src/grid/laid.rs`,
  `crates/ui/src/frame/glyph_buffer/laid.rs`

## Context

A grid map's look had two gaps, each worked around in a game:

- `MapScene<U>` holds units and nothing else of the game's. What belongs
  to the map and to no unit (drifting leaves, a cloud's shadow) had no
  place in it, so a game wrapped the scene and the skin.
- A `UnitPainter` starts after the ranges are laid on. The sprite skin
  painted the ground's pictures and their tint in one step, so a tall tree
  was under no range's color or over it.

No game that writes `MapScene<Piece>`, `MapScene::new` or `impl
UnitPainter<Piece>` may stop compiling.

**A defaulted type parameter was tried first,** with rustc 2024 on a small
model of the kit, then on the toy, the template and the examples. All of
these compile unchanged with `MapScene<U, M = ()>`, `UnitPainter<U, M =
()>` and `GridSkin<U, M = ()>`:

- `MapScene::new(..)` and `MapScene::<Piece>::new(..)`, as long as `new` is
  on `impl<U> MapScene<U>`, where `M` is `()` and nothing is inferred;
- `impl UnitPainter<Piece> for Letters`, `dyn GridSkin<Piece>`;
- `GridSkin::<Piece>::view_tiles(&GLYPHS, AREA)`, which the template
  writes: a path that gives some parameters takes the others' defaults.

Only `GridSkin::view_tiles(&GLYPHS, AREA)`, with none given, can't be
inferred, and it couldn't before.

## Decision

1. **`MapScene<U, M = ()>` has a field `map: M`:** one value of the game's
   own type, plain data as the units are. `MapScene::new` gives `()`;
   `scene.with_map(data)` gives the scene with it. The derives stay, so a
   scene is compared and printed with its data when `M` can be.
   `MapScene::to_text` doesn't print it.
2. **`UnitPainter<U, M = ()>` and `GridSkin<U, M = ()>`** follow, and each
   of the painter's steps gets the whole scene. The engine's skins and
   `NoUnits` are implemented for every `M`. A painter that doesn't read the
   data is written `impl<M> UnitPainter<Piece, M>`.
3. **A public function that reads any scene takes `&MapScene<U, impl
   Sized>`** and keeps its one named parameter, so a call that names it
   (`draw_tiles::<Piece>`) still compiles. `MapPicture::paint` names both,
   as its skin, painter and scene must agree.
4. **`UnitPainter::paint_ground`** is a provided step that does nothing. It
   comes after the ground's pictures (or glyphs) and before every tint, in
   every skin.
5. **What it paints is laid on the ground** (`GlyphBuffer::lay_down`):
   put in the order it would have been drawn in (by layer, `Under` before
   `Over`, then by sort key), then moved to `Layer::Under` with its keys
   cleared. So it lies under the path, the units and the cursor
   whatever layer it was painted in, and `pieces::paint`, which paints over
   the glyphs in the units' band, stands trees on the ground row by row. An
   image in its own colors is lit as the ground's own pictures are: see 7.
6. **A tile with something laid on it is tinted whole:** one see-through
   rectangle of its tints, over the ground and what is laid there. Other
   tiles are tinted as before, so no frame changes without the step. A
   one-bit style's filled range stays a fill, under what is laid on it: one
   bit has no tint.
7. **A picture laid on the ground takes the light of each tile it is over**,
   not of the tile it stands on: inside a tile of the map with a light of its
   own (`TileView::light`, ticket 3286) that one, elsewhere the map's on
   terrain tiles and none on glyph ground, which the map's light never
   shades. It is cut at the tiles' edges where two lights meet, as the
   ground's layers and hand-placed pictures are: what lies on the ground
   belongs to it, and a dark region keeps one straight edge. A painter that
   wants the whole of a tree in one light paints it in `paint`. Rectangles
   and pictures in a solid color keep theirs. On glyph ground a tile's light
   shades its tints too, so the wash over something laid there is shaded as
   the cells are.

## Consequences

- Weather, birds, crops and tall trees need no copy of a skin, and a test
  reads them from the scene.
- A game with data of its own names its type in `dyn GridSkin<Piece,
  Sky>` and in its painter.
- A scene's `{:?}` text has one more field, `map: ()`.
- The glyph ground is painted in two passes over its tiles, the terrain
  and then what shows on it.
- A step put between the ground's pictures and their tint later (3221's
  skip of a tile with nothing to tint) keeps the order: a tile with no tint
  leaves what is laid on it as painted.

## Alternatives considered

- **A type the painter names (`type Map`)** — an associated type can't have
  a default in stable Rust, so every `impl UnitPainter` would break.
- **A wrapper scene beside `MapScene`** — what games do now: the skin takes
  a `MapScene`, so the data reaches the painter by a second way, and a
  second painter trait is needed.
- **A boxed value read back by its type (`dyn Any`)** — one scene type and
  no parameter, but a painter asking for the wrong type finds nothing at
  run time, and comparing, cloning and printing each need a trait method.
- **The data in `U`, as a unit that isn't one** — every reader of the units
  (`unit_at`, the debug view) would meet it.
- **Tinting each laid picture in its own shape** — right for what is laid,
  but the ground's own wash covers the same pixels, so they would be tinted
  twice.
- **Asking the painter for `Layer::Under` and no key** — `pieces::paint`
  couldn't be used, and a wrong layer would show a tree over the units.

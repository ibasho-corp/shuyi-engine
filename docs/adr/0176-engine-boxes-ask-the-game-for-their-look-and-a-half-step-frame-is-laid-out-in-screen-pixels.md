# ADR-0176: Engine boxes ask the game for their look by kind, and a half-step frame is laid out in screen pixels

- **Status:** Accepted
- **Date:** 2026-11-30
- **Related tickets:** 3280 (this), 3249 (picture frames on panels),
  2338 (tiled pictures, which builds on this hook), game#1433 (the
  first game to use it)
- **Extends:** ADR-0163 (a panel's border may be a picture)
- **Amends:** ADR-0163 §5 ("every backend draws them unchanged")
- **Governs:** `crates/ui/src/ctx.rs`, `crates/ui/src/frame/draw.rs`,
  `crates/ui/src/game.rs`

## Context

ADR-0163 let a panel wear a picture frame, but only a skin that builds
its own `PanelLook` could ask for one. The engine's own boxes (the
options, key bindings, profiles and layout picker screens, the dialogue
text box, the question and name entry widgets, the menu) built theirs,
or drew lines with `draw_box`, and no game could reach them. A game's
windows then wore its frames up to the engine's screens and stopped
there.

The same game draws a portrait's frame at one and a half times its
picture, so its carving reads at the font's size. A nine-slice's zoom was
whole console pixels per picture pixel. At a window scale of 3 a
34-pixel border at 1.5x is 136 screen pixels: 45 and a third console
pixels. No layout in console pixels gives every picture pixel the same
whole width there.

## Decision

1. **A box asks by kind.** `PanelKind` (non-exhaustive) names each
   engine box. `GameData::panel_look(kind, look)` takes the look the
   skin built and gives back the look to draw; by default `look`
   itself. `Ctx::panel_look` asks it, and every engine skin that draws a
   box asks before drawing, through `GlyphBuffer::panel` (the boxes
   that called `draw_box` draw the same lines and colours through it).
   A palette-only painter of a widget (`ask::glyph::paint`,
   `name_entry::glyph::paint_typing`, `paint_grid`) keeps drawing the
   engine's look; its `_in` twin takes the `Ctx` and asks. The menu's
   `paint_with` keeps the look its caller gives.
2. **The hook is at the look, not the frame.** A `PanelLook` carries the
   frame, the title's plate and the colours, so the text box's speaker
   gets a plate, which a frame-only hook can't give. 2338's frame data
   builds on this hook rather than a second one.
3. **A half step is a flag on the slice.** `NineSlice::half_step` draws
   each picture pixel as `half_step_zoom(zoom, scale)` screen pixels:
   the whole number nearest `(zoom + ½) × scale`, a tie rounding down,
   at least 1 (1, 3, 4, 6 at scales 1 to 4 for 1.5x). No column of the
   picture is wider than another, and a frame is exactly 1.5 times its
   picture at an even scale.
4. **A half-step slice is laid out where the scale is known.** Its
   sprites are one a part, each carrying its `SliceBand` (the slice's
   place, borders, zoom and which part), with a `dest` and `clip` that
   cover all the part may take at any scale. Each backend (`shuyi-app`,
   `frame-png`'s raster, the one-bit renderer and its reference) lays a
   band out in screen pixels with the one shared `Sprite::on_screen`,
   by `nine_slice_sprites`'s own rule, so they agree to the pixel. What
   cuts a sprite in console pixels cuts its band too.

## Consequences

- With no hook set every engine screen and widget draws exactly as
  before: their snapshots are unchanged.
- A title is now cut to its panel on the profiles screen and the name
  boxes, as `GlyphBuffer::panel` cuts every title; before, a title too
  long for its box ran over the border.
- A backend that doesn't know `Sprite::band` draws a half-step part
  stretched over its console cover: misplaced, but nothing breaks. Every
  backend in the engine knows it.
- A `TitlePlate` sizes its caps by its slice's whole zoom; a half-step
  plate is drawn by the half-step rule inside that size.

## Alternatives considered

- **A ratio zoom (`3/2`) on the slice.** More than any game asks, and
  every ratio needs the same screen-pixel layout this does.
- **A new kind of item for a nine-slice.** Every place that cuts, moves
  or fades items would learn it; a field on the sprite rides along with
  what they already do.
- **Rounding to console pixels.** Uneven columns at odd scales, and a
  frame that doesn't meet its panel's edge.
- **A hook per screen.** Eight hooks where one with a kind does.

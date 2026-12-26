# ADR-0231: Tiled pictures are plain sprites, and a game frames every engine box by naming its frames

- **Status:** Accepted
- **Date:** 2026-12-15
- **Related tickets:** 2338 (this), 3249 (the nine-slice and the panel's
  frame), 3280 (each engine box asks the game for its look), 1127 (a
  backdrop that repeats sideways), 2235 (frames in a data file)
- **Extends:** ADR-0163 §5 (a picture repeated over an area is plain
  sprites too); ADR-0176 (the default look reads the game's named frames)
- **Governs:** `crates/ui/src/frame/slice.rs`, `crates/ui/src/ctx.rs`,
  `crates/ui/src/frame/draw.rs`, `crates/ui/src/widgets/menu/text.rs`

## Context

Every 2D engine repeats a picture over an area (Bevy's tiled image mode,
Construct's Tiled Background, Godot's `TextureRect` in tile mode), and
Shuyi had nothing for it: a game laid each tile's sprite by hand. A
nine-slice's tiled edges and middle already cut their last tile with the
sprite's `clip` (ADR-0163 §5).

3280 (ADR-0176) made every engine box ask the game for its look by kind
(`GameData::panel_look`). A game that wants every box framed alike then
writes the same hook body for every kind. The end goal (2026-10-19) asks
for a game in few lines: framing every engine panel should be naming
one picture.

## Decision

1. **Tiled pictures are plain sprites.** `frame::slice::tiled_sprites`
   gives one `Sprite` a tile that touches the area: its `dest` a whole
   tile, its tiles laid from an origin that may lie outside the area (a
   scrolling backdrop moves it), its `clip` the tile's part inside the
   area. `GlyphBuffer::tiled` makes only the tiles the buffer shows, so
   an area of any size costs what the screen shows. No new item and no
   backend change; a GPU wrap mode is a backend's optimisation, tested
   equal to the sprites, if ever.
2. **A game names its frames.** `GameData::nine_slice(name)` gives the
   `PanelFrame` the game calls `name`, none by default. The engine asks
   for two names, `frame::draw::PANEL_FRAME` (`"panel"`) for its
   single-lined boxes and `FOCUS_FRAME` (`"focus"`) for its
   double-lined ones, which fall back to `"panel"`
   (`ctx::named_frame`, `Ctx::panel_frame`).
3. **The default look wears them.** `GameData::panel_look`'s default is
   `ctx::named_look`: the look in its named frame, unless it already has
   one. A game that overrides `panel_look` decides for itself, and can
   call `named_look` for the kinds it leaves alone.
4. **The menu's text look asks too.** `widgets::menu::text::paint`
   lays the frame of `panel_look(PanelKind::Menu, …)` over its
   rectangle, in its layer, before its bars and runs (its middle as the
   slice says: the text look's items are runs, not cell backgrounds).

## Consequences

- A game frames every engine box with one `nine_slice` that answers
  `"panel"`; with none, every screen draws as before.
- A game that already overrides `panel_look` (as the engine's first game
  does) sees no change.
- `grid::sprite::src_rect` is `frame::slice::src_rect` re-exported, so
  `frame` doesn't reach into the grid kit.

## Alternatives considered

- **A `Ctx::panel_frame` that every painter calls.** 3280's `panel_look`
  is already asked by every painter; a second question would split the
  look between two hooks.
- **A fill mode on `Sprite` or a new tiled item.** Every backend would
  draw it; plain sprites need nothing new (ADR-0163 §5).
- **Frames by kind only (`PanelKind`).** A game with one frame would
  name it eight times; the two names follow the lines the engine already
  draws.

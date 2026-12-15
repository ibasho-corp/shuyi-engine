---
id: "2338"
title: "Nine-slice and tiled pictures as plain sprites, and a picture frame for engine panels and text boxes"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 2338 — Nine-slice and tiled pictures, and picture frames for panels

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and the 2D engines GameMaker, Defold and Construct 3.
Every one of them draws a picture in nine slices (the corners kept, the
edges and the centre stretched or repeated) and repeats a picture over
an area: Bevy's sliced and tiled image modes, Godot's `NinePatchRect`
(<https://docs.godotengine.org/en/stable/classes/class_ninepatchrect.html>)
and `StyleBoxTexture`, Unity's 9-sliced sprites, Unreal's box brushes,
GameMaker's nine-slice per sprite, Defold's slice-9, and Construct's
9-patch and Tiled Background. Most 2D game UI is dialogue boxes, menus
and frames drawn from one small picture.

What Shuyi has today:

- `Sprite` (`crates/ui/src/frame/glyph_buffer.rs`) shows one `src`
  stretched into `dest`, with a `clip` that only ever shrinks what is
  drawn (`Sprite::clipped_src`). Nothing tiles or slices a picture.
- `BoxStyle` (same file) is `Single` or `Double` box-drawing glyphs.
- `PanelLook` (`crates/ui/src/frame/draw.rs`) holds a `BoxStyle` and
  four colours, and no picture. `GlyphBuffer::panel` draws the options,
  key bindings and layout picker screens and the menu widget. The
  dialogue text box (`dialogue/text_box/glyph.rs`, `paint_frame`), the
  question widget (`widgets/ask/glyph.rs`, `paint`), the name boxes
  (`widgets/name_entry/glyph.rs`, `paint_box`) and the profiles screen
  (`screens/profiles/glyph.rs`, `paint` and `paint_actions`) call
  `draw_box` directly.
- `grid::sprite::src_rect` turns an `ImageRect` into a sprite's `src`,
  and `grid::sprite::tile_sprite` makes the sprite of one map tile. A
  game can build a frame by hand from many `Sprite`s in its own
  painter. Nothing in the engine helps.

Plans that touch it: 1127 (parked) wants "a backdrop that repeats
sideways"; 2722 (parked) keeps the visual novel's text box in glyph
cells; 2329 and 2330 lay out widgets but give them no look; 1123
(parked) reads Aseprite's JSON, whose slices can carry a 9-patch; 2229
plans import settings beside a file.

Why it matters:

- The game's panels stay glyph boxes (game ADR-0038 §3), so it doesn't
  need this, and it costs the game nothing: with no frame set, every
  screen draws exactly as today.
- For other 2D games, a framed menu or text box is the first thing a
  pixel-art RPG, a visual novel or a platformer's menu asks for. Today
  an engine panel can't have one. Nick said glyphs alone undersell the
  engine's 2D side (`docs/decisions.md`, the name).
- The parked styles that would use it (2722, 1127) get one shared
  primitive instead of each inventing its own.
- The end goal (2026-10-19) asks for games in few lines: a game frames
  every engine panel by naming one picture, with no drawing code.

Two choices, checked against the code:

- **Plain sprites, not a new kind of item.** The helpers push ordinary
  `Sprite`s. A partial tile is a whole-size `dest` with a cut `clip`,
  so the existing `clip` already gives "cut, never squeezed".
  `shuyi-app` (`crates/app/src/render.rs`, `draw_sprite`), the
  `frame-png` painter (`crates/cli/src/frame_png.rs`, `draw_sprite`)
  and the one-bit renderer (`crates/ui/src/frame/onebit.rs`,
  `draw_sprite`) each draw a sprite from its `src`, `dest` and `clip`,
  so none of them changes. The Playdate backend (3010) and 2222's
  atlases take these sprites like any other. `Item` and `overhang`
  don't change.
- **An engine panel's frame shows over its border cells only.**
  Highlight bars are cell backgrounds: the options and profiles screens
  print the focused row with `print(x, y, label, bg, bar)`, and the
  question widget its focused answer. `Layer::Under` items are drawn
  after cell backgrounds, so a frame part over an inside cell would
  hide a bar there. So an engine panel draws no centre, and the parts
  of its edges that reach past the border cells are cut off there:
  their `clip`s are split as `cut_items` splits an item's, and other
  items are left alone. The inside stays `look.bg` cells. A game's own
  panel can still draw a centre with `GlyphBuffer::nine_slice`.

[ADR-0003](../../docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)
§5 says menus, text boxes and help bars stay glyph cells in every
style. Their text still does: only the border becomes a picture, under
the glyphs. A short ADR records that as an extension of §5.

**From 3249 (done):** 3249 built this ticket's first part for the game
(game#1380): `shuyi_assets::nine_slice` (`NineSlice` with its borders in
a `Borders` value, `NineSlice::new(picture, borders)` and `with_edges`,
`with_center`, `with_zoom`, as ADR-0151 asks), `frame::slice`'s
`nine_slice_sprites` and `GlyphBuffer::nine_slice` by the rule below,
and the panel's frame: `PanelLook::frame` is an `Option<PanelFrame>` (a
`NineSlice` and an `outset` in console pixels past the panel, for
corners wider than a cell), set with `with_frame`, drawn by
`GlyphBuffer::panel_border`; `PanelLook::plate` (`TitlePlate`) draws a
plate behind the title; the menu widget has `glyph::look` and
`glyph::paint_with` (a caller's look, its frame included), so its frame
argument below is `paint_with`'s look. ADR-0163 is the ADR this ticket planned. What is
left here: `tiled_sprites` and `GlyphBuffer::tiled`, `src_rect`'s move,
`GameData::nine_slice` (giving a `PanelFrame`, so a game's outset comes
with it) and `Ctx::panel_frame`, the toy's frames, every engine panel and
text box asking for it, and the menu's note rule. Where this ticket's text
says `PanelLook::framed(Option<NineSlice>)` or flat `left`, `top`,
`right`, `bottom` fields, read 3249's names.

**From 3280 (done):** every engine panel and text box asks the game for
its look by kind: `PanelKind` and `GameData::panel_look(kind, look)`,
asked through `Ctx::panel_look` (ADR-0176), with the toy's hook
`toy::framed_by_kind`. "Every engine panel and text box asking for it"
is done. This ticket's `GameData::nine_slice` and `Ctx::panel_frame`
build on that hook: a default `panel_look` that frames each kind from
the game's named frames, or are dropped for it. A frame drawn at 1.5x is
`NineSlice::half_step` (3280).

## Nick input

None.

## Open questions

- Q1 [technical] Keep `Ctx::panel_frame`, or drop it for a default `panel_look` (3280's note)? | default: both: the default `panel_look` reads the named frames, and `Ctx::panel_frame` answers for a style | settled by agent: ADR-0231 §2–3
- Q2 [technical] What does `GameData::nine_slice` give, a `NineSlice` or a `PanelFrame`? | default: a `PanelFrame`, so an outset comes with it (3249's note) | settled by agent: ADR-0231 §2
- Q3 [fact] Do the painters need a `frame` argument (`paint_framed` beside each)? | default: no: since 3280 every painter asks `ctx.panel_look`, which brings the frame | settled by doc: ADR-0176
- Q4 [fact] Is the menu's note rule left to do? | default: no, 3249 did it | settled by doc: crates/ui/src/widgets/menu/glyph.rs:188

## Scope

**US spelling:** 3442 (done, #687, ADR-0170) renamed the nine-slice's names: write `CenterFill`, `center`, `with_center` and `color`, never the UK names, which 3556 removed before 0.1. `cargo xtask api-text --check` fails a new UK name.

**In:**
- **`shuyi_assets::nine_slice`** (`crates/assets/src/nine_slice.rs`,
  `pub mod` in `lib.rs`), `no_std`, plain types beside
  `image::Picture`, so 2235's format can read into them:
  - `EdgeFill { Stretch, Tile }` and `CenterFill { Stretch, Tile,
    Empty }`;
  - `NineSlice { picture: Picture, left: u32, top: u32, right: u32,
    bottom: u32, edges: EdgeFill, center: CenterFill, zoom: u8 }`: the
    picture (an `ImageId` and an `ImageRect`), its borders in image
    pixels, and how many console pixels one image pixel is;
  - all three derive `Debug, Clone, Copy, PartialEq, Eq, Hash`, so
    `PanelLook` stays `Copy` and `Eq`.
- **`shuyi_ui::frame::slice`** (`crates/ui/src/frame/slice.rs`),
  `no_std`, integers only; `frame` re-exports `NineSlice`, `EdgeFill`
  and `CenterFill`:
  - `tiled_sprites(picture: Picture, area: PxRect, origin: (i32, i32),
    zoom: u8, layer: Layer) -> Vec<Sprite>` (named apart from the grid
    kit's `tile_sprite`): one sprite per tile that touches `area`. A
    tile is `picture.rect` times `zoom`, and the tiles are laid from
    `origin`, which may lie outside `area` (a scrolling backdrop moves
    its origin). Each sprite's `dest` is a whole tile and its `clip` is
    the tile's part inside `area`. An empty picture or area gives none;
  - `nine_slice_sprites(slice: &NineSlice, dest: PxRect, within:
    PxRect, layer: Layer) -> Vec<Sprite>`: up to nine parts, more where
    a part tiles (the rule below). Every clip is also cut to `within`,
    and a part or tile wholly outside it is not made, so a tiled centre
    over a huge `dest` makes only the tiles `within` shows. An empty
    `dest` or `within` gives none;
  - `GlyphBuffer::tiled(picture, area, origin, zoom, layer)` passes
    `area` cut to `pixel_bounds()`, and `GlyphBuffer::nine_slice(slice,
    dest, layer)` passes `pixel_bounds()` as `within`. Both push the
    sprites with `add_sprite`;
  - `src_rect` moves from `grid::sprite` to `frame::slice`, and
    `grid::sprite` re-exports it (`pub use`), so `frame` doesn't reach
    into the grid kit and the old path still works. A `zoom` of 0
    counts as 1. `left` and `right` are cut so that together they are
    at most the picture's width (`right` first, then `left`), and `top`
    and `bottom` likewise to its height, so neither function panics on
    a slice built by hand. Positions are worked out in `i64`, and a
    tile whose `dest` doesn't fit in `i32` is left out;
  - the sprites are plain: a caller may set `paint`, `opacity` or
    `brightness` on them before pushing them.
- **The nine-slice rule**, in console pixels, with `z = slice.zoom`:
  - each corner is its border sizes times `z` (the top-left is
    `left * z` by `top * z`), anchored at its corner of `dest`;
  - when `dest` is narrower than the left and right corners together,
    they are cut on their inner side: the left keeps
    `lw = min(left * z, max(dest.w - right * z, (dest.w + 1) / 2))`
    columns and the right keeps `dest.w - lw`. The top and bottom are
    cut the same way, the top taking the odd row. A corner is never
    squeezed: its `dest` keeps its full size and only its `clip`
    shrinks;
  - the edges fill what lies between the corners. `Stretch` is one
    sprite stretched along the edge, as thick as the border times `z`.
    `Tile` repeats the edge's picture from the corner's inner edge, and
    the last tile is cut;
  - the centre fills what is left: `Stretch`, `Tile` from its top-left
    corner, or nothing (`Empty`);
  - an edge or a centre whose picture is 0 wide or tall (borders that
    meet) is not drawn.
- **Panels wear the frame:**
  - `PanelLook` gains `frame: Option<NineSlice>` (`None` from
    `PanelLook::new`) and `PanelLook::framed(self, frame:
    Option<NineSlice>) -> Self`;
  - `GlyphBuffer::panel_border(rect: Rect, look: &PanelLook)`. With no
    frame it is `draw_box(rect, look.style, look.border, look.bg)`, as
    today. With one, it sets the border cells to blanks in `look.text`
    on `look.bg` (a `fill_rect` of each side), makes the frame's
    corners and edges (its centre taken as `Empty`) on `Layer::Under`
    over the panel's pixels with `nine_slice_sprites`, splits each
    sprite's `clip` with `subtract` so no part lies over the inside
    cells (`rect` less one cell on each side), and pushes the parts with
    `add_sprite`. Like `draw_box`, it leaves the inside cells, and the
    items already over them, as they are. `panel` calls it in place of
    `draw_box`;
  - a title stays glyphs over the frame's top edge;
  - the frame keeps its own colours: `look.border` is not applied to
    it.
- **The game names its frames:** `GameData::nine_slice(&self, name:
  &str) -> Option<NineSlice>`, `None` by default. The engine asks for
  two names, constants in `frame::draw`: `PANEL_FRAME` (`"panel"`) for
  `BoxStyle::Single` panels, and `FOCUS_FRAME` (`"focus"`) for
  `BoxStyle::Double` ones (questions, name boxes, the key bindings
  screen's choices, the focused layout in the layout picker), which use
  `"panel"` when the game has no `"focus"`. `Ctx::panel_frame(&self,
  style: BoxStyle) -> Option<NineSlice>` gives the one for a style. The
  toy (`crates/ui/src/toy.rs`) gets `pub frames: BTreeMap<String,
  NineSlice>`, empty by default, which its `nine_slice` reads, so tests
  frame its `CARD`.
- **Every engine panel and text box asks for it:**
  - through `panel`: the options screen, the key bindings screen (its
    panel and its choices), the layout picker and the menu widget, each
    building its look with `.framed(ctx.panel_frame(style))`;
  - through `draw_box` today: each call becomes `panel_border` with the
    same rect, style and colours, and the rest of the painter stays as
    it is. That is the text box (`paint_frame`), the question widget,
    the name boxes (`paint_box`), and the profiles screen (its panel and
    its actions menu);
  - `ask::glyph::paint`, `name_entry::glyph::paint_typing` and
    `paint_grid`, and the text box's private `paint_frame` get a
    `&Palette`, not the `Ctx`, so they take the frame as a new argument
    (`frame: Option<NineSlice>`). **From 2082 (done):** each keeps its
    signature, and the one with the frame is a new function beside it
    (`paint_framed` and the like), so a game's call doesn't break. The engine's callers pass
    `ctx.panel_frame(BoxStyle::Double)` (`BoxStyle::Single` for the
    text box). **From 2346 (done):** `paint_typing` sets the frame's
    text caret (`buf.set_text_caret`) on the cell after the name; the
    framed function beside it sets it the same way;
  - the menu's note rule (`widgets/menu/glyph.rs`) leaves out its `├`
    and `┤` joins when its look has a frame; the rule's `─` stays.
  - **Either order with 2371** (the one-bit look): if 2371 is done, the
    menu, question and name box painters take a `WidgetLook`, which
    makes their `PanelLook`: put the frame in it (`WidgetLook::framed`,
    passed on to that `PanelLook`) instead of a new `frame` argument,
    the callers setting it from `ctx.panel_frame(style)`;
    `WidgetLook::ONE_BIT` has none. The text box keeps its argument. If
    not, add the argument as written, and 2371 moves it into
    `WidgetLook` (its clause says so).
  - **From 3297 (done):** the menu's text look
    (`widgets::menu::text::paint`) draws a plain `Panel` rectangle. Make
    it draw the game's panel frame (`ctx.panel_frame(BoxStyle::Single)`),
    when it has one, over that rectangle with `GlyphBuffer::nine_slice`,
    in its `style.layer`, before the items, with a look test.
  - **Either order with 3235:** if 3235 is done, add an optional
    `frame: "name"` to each look in `UiLook` (`*.look.ron`), resolved
    by `GameData::nine_slice` and passed to `WidgetLook::framed`; if
    not, nothing to do (3235 adds it).
- With no frame, every screen draws as today, and every existing
  snapshot is unchanged.
- **Public types (ADR-0039):** `NineSlice`, `EdgeFill` and `CenterFill`
  follow it. **From 2082 (done):** `PanelLook` is already under it
  (kind 2: `new`, `with_border`, `with_title`), so its new field is
  additive, with a `with_<field>` of its own.
- **For the game:** additive. **From 2082 (done):** a painter whose
  signature changes (`ask::glyph::paint`, the name boxes' painters)
  keeps its old signature, and the one with the new argument is a new
  function beside it. The game sets no frame, so it draws as before.
- **Lines in other tickets**, so the plans that touch this stay true:
  - 1127 (parked), its step 2: the backdrop that repeats sideways is
    `tiled_sprites` with an origin that scrolls;
  - 2722 (parked): its text box, name box and choices wear the game's
    `"panel"` and `"focus"` frames through these painters;
  - 1123 (parked): its Aseprite reader also reads slice centres into
    2235's kind, as a second format (rule 10);
  - 2330, if it is not done: a node may name its frame (a
    `GameData::nine_slice` name), and with none its boxes wear
    `"panel"` and `"focus"`.
- **An ADR** (the `write-adr` skill picks the number) that extends
  ADR-0003 §5: a panel's border may be a picture on `Layer::Under`
  over its border cells only, while its text and title stay glyph
  cells; nine-slice and tiled pictures are plain sprites made by
  helpers, not a new kind of item. ADR-0003's status line and its row
  in `docs/adr/README.md` say "extended by ADR-NNNN". **From 2224 (done):**
  ADR-0178 (text and UI off the cell grid) replaced what ADR-0163 left
  of ADR-0003 §5's last line: this ADR cites both, and records only the
  helpers and the panel's frame.
- **Docs:** module docs for `frame::slice` with a doc test of each
  helper; `GameData::nine_slice`'s doc names the two names; and,
  **from 2802 (done)**, a short section on nine-slice and tiled
  pictures and picture frames in the book's chapter 2
  (`site/content/learn/book/frame-and-skins.md`), its code in
  `site/snippets/`.

**Out (do not do):**
- a fill field on `Sprite`, a new kind of `Item`, or any change to
  `shuyi-app`, the `frame-png` painter or the one-bit renderer;
  drawing tiles with a GPU wrap mode (a backend may do that later as an
  optimisation, tested equal to the sprites);
- a file format for nine-slices, and the pack's form of it (2235).
  Until then a game builds its `NineSlice`s in `GameData::nine_slice`;
- slice borders read from Aseprite (1123) or from 2229's import
  settings (2229 plans no section for them: a follow-up if a game
  asks); image paths checked by `shuyi check` (2235);
- a frame name per node in 2330's `.ui.ron`: 2330's boxes draw through
  these painters, so they wear the game's `"panel"` and `"focus"`
  frames with no field. A name per node is 2330's if it is not done
  when this lands (its line above), and 2235's if it is;
- a picture inside engine panels (it needs highlight bars that are
  items, not cell backgrounds);
- mirrored or hidden slices, random tiles, rotation (2335), SVG (2293);
- tinting the frame with `look.border` (2337's tints apply to the
  sprites these helpers return);
- borders scaled by anything but a whole zoom;
- see-through frame pixels that show what is behind the panel (border
  cells are solid `look.bg`), and a gap in the frame behind a title;
- a font's own frame glyphs as a third `BoxStyle`;
- the debug view's boxes (`crates/ui/src/debug/glyph.rs`), which stay
  plain glyphs;
- other panels placed in pixels, which call `nine_slice` with their own
  rect (3297's menu text look is its clause above);
- the parallax backdrop on world layers (1127, with `tiled_sprites`) and
  the visual novel's boxes (2722);
- frames in the templates and the examples.

**From 3260 (done):** paint through `GlyphBuffer::panel`,
`GlyphBuffer::bar_label`, `Rect::centered_in` and
`widgets::list::window_for` rather than at each screen's own copy.

## Implementation steps

1. Read ADR-0003 §5; `Sprite`, `add_sprite`, `cut_items`, `subtract`
   and `draw_box` in `crates/ui/src/frame/glyph_buffer.rs`;
   `crates/ui/src/frame/draw.rs`; and `grid::sprite::src_rect`.
2. Write `shuyi_assets::nine_slice`.
3. Write `frame::slice` (with `src_rect` moved in) and its property
   tests.
4. Add `PanelLook::frame` and `panel_border`, and draw `panel` through
   it. `cells_to_px` and `subtract` in `glyph_buffer.rs` are private:
   make them `pub(crate)` for `panel_border`.
5. Add `GameData::nine_slice` and the toy's `frames`, and frame the
   engine's boxes from them through 3280's `GameData::panel_look` (the
   painters already ask it): `Ctx::panel_frame`, or a default
   `panel_look` that does its work.
6. Write the look tests and the `frame-png` test.
7. Write the ADR, the docs and the lines in other tickets.
8. If `shuyi_assets::nine_slice`'s types came out other than this
   ticket says, update 2235 (nine-slices in a data file), which reads
   into them.
9. Run the gates. If the PR still grows well past about 600 changed
   lines (fixtures and snapshots aside), leave the moves of the
   `draw_box` callers (text box, question, name boxes, profiles) out,
   and write a ticket for them too (After MVP, not parked). The
   acceptance criteria on those painters then move to it.

## Acceptance criteria

- [x] With no frame, every existing snapshot and look test is
      unchanged.
- [x] No file under `crates/app/` changes, nor
      `crates/ui/src/frame/onebit.rs`, nor the drawing code of the
      `frame-png` painter.
- [x] `tiled_sprites`: the clips cover `area` exactly with no overlap,
      every `dest` is a whole tile on the `origin` grid, and there is
      one sprite per tile that touches `area` (property tests).
- [x] `GlyphBuffer::tiled` over an area a thousand times the buffer's,
      and `GlyphBuffer::nine_slice` with a `Tile` centre over a `dest`
      that big, push only the sprites that touch the buffer (a test of
      the count).
- [x] `nine_slice_sprites`, for slices whose edges and centre have
      pictures, with `within` equal to `dest`: the clips lie inside
      `dest`, don't overlap, and cover all of it but the centre when the
      centre is `Empty`; no corner's `dest` is smaller than its picture
      times the zoom. With a smaller `within`, the sprites are those
      clips cut to `within` (property tests).
- [x] The cut rule gives hand-checked numbers for a `dest` narrower
      than its corners, one with no room for edges, and one a pixel
      wide.
- [x] With a `"panel"` frame (4-pixel borders at zoom 2, on 8 × 16
      cells), the options screen's border cells are blanks, the frame's
      sprites are on `Layer::Under` and show over the border cells
      only, and the focused row's bar still shows (a look test reading
      cells and sprite items, and a text snapshot).
- [x] A frame thicker than a cell (6-pixel borders at zoom 3) shows no
      part over the inside cells of the menu widget or the question
      widget (a look test).
- [x] A double-lined box takes the game's `"focus"` frame, or
      `"panel"` when the game has no `"focus"`, or none (a unit test of
      `Ctx::panel_frame(BoxStyle::Double)`, or of the `panel_look` that
      replaces it).
- [x] `panel_border` with a frame keeps a sprite that was already over
      the panel's inside cells (a unit test).
- [x] A panel framed with the test card
      (`shuyi_ui::frame::raster::test_card`) shows the card's corner pixels at
      the panel's corners in a `frame-png` picture (hand-checked
      pixels). The test uses
      `shuyi_ui::frame::raster`.
- [x] 1127, 2722 and 1123 have their lines (2330 too, if it is not
      done), and 2235 matches the types written here.
- [x] `shuyi-assets` and `shuyi-ui` still build for
      `thumbv7em-none-eabihf`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cut rule's hand-checked cases; `panel_border` with and
  without a frame, and keeping a sprite inside; `Ctx::panel_frame`
  falling back from `"focus"` to `"panel"`; the item count of a huge
  tiled area and of a huge nine-slice with a tiled centre.
- Property: the tile and nine-slice coverage above, at random sizes,
  zooms and origins; with `origin` and `dest` at `i32` extremes and
  `area` or `within` no bigger than a console, never a panic.
- Snapshot / look: the framed options screen (cells and sprite items,
  and a text snapshot); the thick frame on the menu and the question
  widget; the `frame-png` picture.

## Completion notes

- Built what 3249 and 3280 left: `frame::slice::tiled_sprites` and
  `GlyphBuffer::tiled` (plain sprites, tiles from an origin that may lie
  outside the area, only the tiles the buffer shows); `src_rect` moved
  into `frame::slice`, `grid::sprite` re-exporting it;
  `GameData::nine_slice` (an `Option<PanelFrame>`), `PANEL_FRAME` and
  `FOCUS_FRAME` in `frame::draw`, `ctx::named_frame`, `ctx::named_look`
  and `Ctx::panel_frame`; the default `GameData::panel_look` now wears the
  game's named frame; the toy's `frames` (and `Toy::whole_card_frame`,
  `toy::card_sprites_over` for tests); the menu's text look lays the
  menu's frame over its rectangle in its layer, before its bars and
  runs.
- Deviations, on top of the 3249 and 3280 notes already in the Context:
  no `paint_framed` painters beside the old ones: every painter asks
  `ctx.panel_look` since 3280, so the frame arrives through the look;
  the menu's text look asks `ctx.panel_look(PanelKind::Menu, …)`, not
  `ctx.panel_frame(BoxStyle::Single)`, so a game's per-kind hook frames it
  too (by default the same `"panel"` frame); the menu's note rule was
  already done by 3249. The test card is
  `shuyi_ui::frame::raster::test_card`, painted by the raster painter
  `frame-png` uses (`raster/tests.rs`).
- ADR-0231 records the tiled sprites and the named frames; ADR-0163
  (3249) is the one that extends ADR-0003 §5.
- 2235 now says `GameData::nine_slice` gives a `PanelFrame`; 2330 adds
  its `frame` field itself, 2371 and 3235 say how a frame reaches their
  looks; 1127, 2722 and 1123 already had their lines.
- No break: a trait method with a default, new functions and constants,
  a field on `Toy` (built only by its constructors), and `src_rect` at
  its old path. Searched the game (`gh search code --repo
  ibasho-corp/visions-of-shuyi 'fn panel_look'`): it overrides
  `panel_look`, so the new default doesn't reach it, and it has no
  `nine_slice` method of its own.
- Book: *The frame and skins* gains named frames and tiled pictures, its
  code in `site/snippets/src/frame.rs` (anchor `tiles`).
- Skills: none, no schema, template, format or problem code changed.
- Game: nothing to adopt, the game frames its boxes in its own
  `panel_look` (game#1380) and sets no named frame.
- Coordinated: 4105 (both edit `crates/ui/src/toy.rs`, apart: 4105 in `Lobby::update`; whichever lands second merges `main`; the toy names no frame, so 4105's lobby snapshots stand)
- Follow-ups: none

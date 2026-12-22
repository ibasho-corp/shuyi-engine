---
id: "1120"
title: "World layers in the frame: cameras that follow, parallax and viewports, over 3282's sort keys"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2184", "2335", "2336", "3282", "2005"]
nick_input: none
completed:
---

# 1120 — World layers: cameras, parallax, viewports

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. 2005 in `blocked_by` holds it until then.

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): on the sprint's critical path. The `Perspective` trait and its 2D markers moved to 2184, so 3101 and 3610 start without the frame. Write a `Breaking:` line: the game's next pin bump follows.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

> **Split** (Nick, 2026-12-01, `docs/decisions.md`, *what 1.0 is for*): draw order is in the first release as 3282 (sort keys on the frame's items). This ticket keeps cameras, scrolling, zoom, parallax, world pixels and viewports, at tier 2. 1.0 leaves no room for them: Nick chose to break the frame's API when they come, once the game's watcher reads breaks on released versions (2005's game ticket).

## Context

ADR-0003 §5. Today's frame places items on integer console pixels in two
layers (Under, Over) with no sort key, cuts items where cells are
replaced, and has one backdrop with whole zoom 1–4
(the game repository's [boundary map](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/docs/engine/boundary.md), *What other game styles would break*). A
free-moving world needs layers placed in world pixels, a camera, and
depth sorting.

The 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6 and Unreal
5.8 found one more thing a camera needs: a rectangle of the screen to
draw into. Godot draws a camera into a `SubViewport`
(docs.godotengine.org/en/stable/tutorials/rendering/viewports.html),
Bevy has `Camera::viewport`, and Unity has `Camera.rect`. That is how
split screen for local co-op and versus is made, and an inset such as a
boss camera or a security monitor. As written, a world layer covers the
whole frame and nothing clips it to a rectangle. Adding that after this
ticket lands would change the frame's API and every snapshot, so it is
part of this ticket: each world layer gets an optional viewport, and a
layer without one draws exactly as before. Grid games already have
this: the grid kit's `GridSkin::paint` draws a `MapScene` into any
`area: Rect` of cells (`crates/ui/src/grid/skin.rs`), so two map views
or a map inset need nothing here. Which player or device a viewport
belongs to is 2406's.

Leave room for 2361 (parked: world layers drawn between the last two
steps on displays faster than 60 Hz). Keep the camera's and the items'
positions in `Fx` world pixels in the frame, floored to whole world
pixels when drawn. Build items, the camera and world layers through
constructors, so 2361 can add an item's `key` and `snap`, the camera's
`snap` and a layer's `Smoothing` without breaking the API that
templates and games use. Put the placement of a world item in window
pixels in one function in `shuyi-ui` that both painters call, as
`Backdrop::scene_offset` (`crates/ui/src/frame/glyph_buffer/backdrop.rs`)
does for the backdrop.

**From 4120 (done):** items are pushed as added and put in draw order once by `GlyphBuffer::seal` (ADR-0242), which `Game::redraw` calls after the screens draw and at its end, and the `&mut` paths that need order (`cut_items`, `copy_from`) call first. The world layers' sort seals through it: a new list of items keeps `sort::Tails` true by going through `GlyphBuffer::set_items`, and `seal`'s order is the one the property test `sealing_gives_the_order_of_the_walk` holds.

## Nick input

None. Our game's frames don't change.

## Scope

**In:**
- `WorldLayer` in `shuyi-ui::frame` has:
  - a `Camera`: a position in `Fx`, a whole zoom 1–4, follow with a dead
    zone, and clamp to bounds;
    - **damped follow:** each step the camera moves a whole-number
      fraction `(num, den)` of the gap to where the dead zone wants it
      (`(1, 1)` is a hard follow), with `Fx`'s rounding. A move that
      rounds to zero moves the rest, so a still target is reached
      exactly and never overshot;
    - **a shake that decays**, which moves only the drawn view: 2340's
      `FrameShake` maths (trauma in thousandths, seeded, whole pixels,
      pure in time), advanced to each step's time in whole ms, so it
      falls to zero over a set number of steps. The player's
      `shake_strength` scales it (0 turns it off), and there is none
      under `Motion::Reduced` or with idle motion off
      (`Ctx::shows_idle_motion`). **From 2340 (done):**
      `shuyi_ui::frame::shake` (`Shake`, `FrameShake`) and the player's
      `Settings::motion` and `Settings::shake_strength` exist; the
      camera's shake uses them;
  - a parallax factor per axis (two fractions, x and y): Tiled and LDtk
    give one per axis, and a side-view background often scrolls only
    sideways (2360 reads them);
  - items placed in world pixels with 3282's `SortKey` (`z`, `y`, `order`), kept in
    draw order as they are added by 3282's one function
    (`glyph_buffer::sort::draw_position`, ADR-0196), which every painter
    reads through `GlyphBuffer::items()`: the frame's
    `Sprite`, with 2335's angle, pivot and flips, and 2336's `Shape`,
    drawn by the same pixel rules as on the console. **From 2337
    (done):** they carry its `blend` and draw `Paint::Tinted` as
    `Sprite` does, through the same code in every painter
    (`shuyi_ui::frame::blend`'s rules). **From 2334 (done):** a world
    layer also takes text runs (`GlyphBuffer::add_text`), such as names
    over things: a run's sprites placed in world pixels and sorted as
    one item, with its one snapshot line in the layer's list;
  - a `viewport: Option<PxRect>` in console pixels (`PxRect` is the
    alias in `crates/ui/src/frame/glyph_buffer.rs`, re-exported from
    `shuyi_ui::frame`). `None` is the whole frame. The layer's items are
    clipped to it, and its camera's position, dead zone and clamp to
    bounds are measured against the viewport's place and size, not the
    frame's.
- `split_viewports(frame: PxRect, n: u8) -> Vec<PxRect>` in
  `shuyi_ui::frame`, pure: for n = 1 to 4, the frame; two side by side;
  one wide on top and two below; two by two. The rects are whole
  pixels, don't overlap and cover the frame exactly; an odd pixel goes
  to the first column or row. Any other n gives an empty `Vec`. A game
  may place a viewport anywhere else, such as a small inset over
  another layer. Split screen repeats a stage's layers once per
  viewport, each with its own camera.
- The camera is view state. It is stepped once per simulation step
  (`FrameInput::ticks()`, `crates/ui/src/input/frame.rs`) in `Fx`, and
  kept out of `TickSim::hash` unless a game puts it in its simulation,
  as ADR-0015 (§2, §9) keeps the RTS camera out.
- World layers are drawn between the backdrop and the cells. Their items
  are never cut by cells.
- Snapshots list world layers and their items, one line each. A layer's
  line names its viewport, or `frame` when it has none. `frame-png` and
  the renderer in `shuyi-app` draw them, each layer clipped to its
  viewport, with the same pixels. Both already clip the backdrop to a
  rectangle: `Renderer::draw_backdrop` in `crates/app/src/render.rs`
  with a `Camera2D` viewport (macroquad's scissor needs `unsafe`, which
  the workspace forbids), and `Painter::draw_backdrop` in
  `crates/cli/src/frame_png.rs` through a picture the size of the
  window. Viewports clip the same way.
- **Either order with 2507:** if 2507 is done, the editor's tree lists
  a stage's world layers under the stage; if not, nothing here (2507
  lists them).
- Whole-frame effects (fades, game ADR-0060's brightness) include world
  layers, in every viewport. So do the transition looks (2339's `Fade`
  shows one frame whole; 4105's `Wipe` and `Dissolve` take each cell
  from one frame with `GlyphBuffer::copy_from`, and this PR makes it
  bring the world-layer items over those cells with them, with a test
  in `frame/transition/tests.rs` beside 4105's), 2339's veil, drawn
  over them, and 2340's shake offset (`GlyphBuffer::set_shake`, done),
  which moves them with the rest of the frame in every painter: the
  world layers take part, with a test.
- **Either order with 2363:** if 2363 is done, add
  `Camera::listener(&self) -> shuyi_ui::audio::spatial::Listener` for
  the world camera: the centre of the view in whole world pixels and
  half the view's width (its viewport's, or the frame's) at the
  camera's zoom, with a test that sounds at the left and right edges of
  the view get pans of the same size and opposite sign. If 2363 isn't
  done, 2363 adds it.
- **Either order with 2406:** if 2406 is done, the test scene adds two
  seats, each with the stage's layers in its own viewport from
  `split_viewports` and a camera following that seat, redone when one
  joins or leaves. If not, 2406 adds that scene.
- **From 1134 (done):** its `shuyi-stage-field` skill
  (`skills/shuyi-stage-field/SKILL.md`) lists this ticket in
  `waits_for`: drop 1120 from it, and teach world layers in the skill
  (the camera with its follow, dead zone and shake, parallax, sort keys
  and viewports). `check-skills` passes. **Either order with 2899:** if
  2899 is done, the skill's room scrolls by an offset written by hand:
  put this ticket's camera in its place; if not, nothing to do.
- **Either order with 2103:** if 2103 is done, add its sprite skin,
  `particles::sprite`: each particle of a `ParticlesView` drawn as a
  frame of its clip on a world layer, with its look's tint and blend.
  If not, nothing to do (2103 adds it).
- Perspective (ADR-0009 §3): `WorldLayer`, `Camera` and a world scene
  are generic over `P: Perspective2d` (in `shuyi_ui::frame::perspective`),
  and the drawing side reads `P`'s projection (`P::PROJECTION`; a
  projection that carries per-map data, as 2740's hex rows do, is read
  from the map instead, as 2740 changes `Perspective2d` to say). The
  trait, the 2D trait and the markers `TopDownGrid` and `TopDown` are
  2184's (done): `Perspective2d` is behind `shuyi-ui`'s `grid` feature,
  as `Projection` is, so the world layers either sit behind it too or
  move `Projection` into the frame. 1126 and 1127 add `Isometric` and
  `SideView`.
- **Either order with 3610:** if 3610 is done, its `stage-top-down`
  part's camera follows the mover through this ticket's `Camera`; if
  not, 3610 does.
- **Either order with 4102:** if 4102 is done, its `EdgeMarker` takes
  a world point through this ticket's `Camera` (a function from world
  pixels to frame pixels, tested at a zoom of 2); if not, 4102 adds it.

**Out (do not do):**
- a light blended over the time of day on world layers: 2369 gives the
  grid scene `look.light_blend`, and a world layer takes the same
  field in the ticket that first needs it;
- isometric projection (1126);
- a backdrop drawn at half size: 3287 (done) made `BackdropScale::Half`;
  the camera's zoom stays whole (1–4) and the backdrop's `Half` is left
  as 3287 made it;
- drawing between the last two steps (2361);
- look-ahead, rooms that hold the camera, blends between camera goals,
  and the camera's numbers as a `camera.ron` (2362);
- ease curves for camera moves, such as a blend: they come from
  `shuyi_core::ease` (2109) and 2362, never from a curve of this
  ticket's own. The shake dies down by 2340's trauma rule, not a curve;
- tile layers from Tiled and LDtk maps (2360 adds them as one item per
  map layer, never one sprite item per tile);
- which player, seat or device a viewport belongs to (2406), the
  layouts for each player count beyond `split_viewports`' one shape
  each, side by side or stacked, and the player's pick (2385, which
  keeps `split_viewports` as it is), and a view per seat with its own
  camera (2386);
- a HUD per viewport as a system of its own: a game draws cells or
  items into the viewport's rectangle with what the frame already has;
- Voronoi or other splits that move with the players;
- drawing a layer into a texture of its own and running shaders on it:
  no ticket plans it (2326's passes and 2327's shaders work on the
  whole frame or on one sprite); a ticket when a game asks;
- a minimap through a second camera: 2716 draws its minimap from coarse
  grids;
- more than one screen: a surface (3023) is a physical screen, and a
  viewport is a rectangle inside one surface. Neither builds a second
  layout system for the other;
- world layers on the GBA's hardware backgrounds (3021). **Either order
  with 3021:** if 3021 is done, the follow-up ticket it wrote (blocked
  by this one) maps them; if not, 3021 does. Nothing to do here either
  way;
- grid games: the grid kit already paints a `MapScene` into any
  `area: Rect`.

**Estimated size:** about 1,900 lines (code 900, tests 700, docs 300).

**Split:** past 1,000 lines, split off `split_viewports` and the split-screen scene into a new ticket.

## Implementation steps

1. Add the types, the viewport and `split_viewports`, and their
   snapshot lines.
2. Sort items once per frame.
3. Draw them in `shuyi-app` and in the raster (`shuyi_ui::frame::raster`),
   each layer
   clipped to its viewport, with the same results.
4. A test scene with two parallax layers and twenty sprites, y-sorted,
   with the camera following one of them. Then the same scene twice
   more: split side by side by `split_viewports(frame, 2)`, its layers
   repeated per viewport, each camera following a different sprite; and
   with a small inset viewport over the full-frame layers.
5. The `shuyi-stage-field` skill's part (from 1134), and the
   either-order parts for 2103, 2337, 2340, 2363 and 2406, and 4105's
   world-layer items (above).

## Acceptance criteria

- [ ] The test scene's snapshot and `frame-png` picture match at three
      camera positions.
- [ ] The side-by-side and inset cases' snapshots and `frame-png`
      pictures match their checked-in files, and no item is drawn
      outside its layer's viewport.
- [ ] For n = 1 to 4 and any frame size, `split_viewports` gives rects
      that don't overlap and cover the frame exactly (property test).
- [ ] `frame-png` and the window draw the same pixels: the test
      scene's world layers go on the render card
      (`shuyi_ui::frame::raster::card`, 2392), and 2018's `render` CI job
      passes.
- [ ] No snapshot of the game changes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: camera follow, clamp, dead zone, sort order; follow, clamp and
  dead zone again in a viewport that isn't at (0, 0); `split_viewports`
  for n = 0 to 5; damped follow reaches a still target exactly without
  overshoot; the shake is zero after its last step and at a shake
  strength of 0.
- Property: `split_viewports` covers any frame exactly with no overlap.
- Snapshot: the test scene full frame, side by side, and with an inset.

## Completion notes

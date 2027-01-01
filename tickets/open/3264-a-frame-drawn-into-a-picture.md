---
id: "3264"
title: "A view inside the frame: a second frame a skin paints through its own camera, drawn scaled in a rectangle among the frame's items, for minimaps, monitors and replays"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3264 — A view inside the frame

## Context

Bevy's cameras can render into an image that is then drawn elsewhere
(`RenderTarget::Image` in `crates/bevy_camera/src/camera.rs`;
`examples/3d/render_to_texture.rs`). The Bevy coverage audit of
2026-11-28 (`docs/ROADMAP.md`, *Bevy's game coverage*) found the games
that need it: a minimap that shows the live world itself, security
camera monitors in a puzzle game, portals and mirrors, and a replay
window beside the play. No ticket plans it: split screen (2385 and
2386, parked) puts views side by side over the whole window, and
2716's minimap draws coarse grids.

**Shuyi has one such view already.** A buffer's `Backdrop`
(`crates/ui/src/frame/glyph_buffer/backdrop.rs`) is an `Rc<GlyphBuffer>`
scene seen through a window, from an origin, at a `BackdropScale`: 1 to 4
times, or half. The raster, both one-bit renderers and `shuyi-app` draw
it, each in a `draw_backdrop` of its own or in its `draw`. In the window
it costs only its own draw calls (`Renderer::draw_backdrop` calls
`draw_layers` through a viewport camera, `crates/app/src/render.rs`).
What it can't do: a frame has one, its window is in whole cells, and it
lies behind the frame's see-through cells.

So a view is a backdrop that is an item: many in a frame, in console
pixels, placed among the other items by its layer and key. Rule 9 holds:
the rules never see it; a view is a skin's choice.

Read in the code, and in the way:

- `Item` is `Copy`, `Eq` and `Hash`, and `GlyphBuffer` is none of them,
  so the item can only name its scene.
- `shuyi-app` keeps a mask's texture by its number and the surface's size
  (`MaskTargets`, `render/target.rs`), and a buffer's first mark clears
  it (`Masks::flush`, `render/masks.rs`). A view drawn in the middle of
  the frame's items would wipe the frame's own masks.
- `shuyi-app` keeps one target for half size (`Renderer::half`), made
  again when its size changes: two half-size views of two sizes would
  remake it twice a frame.
- The one-bit renderer draws a half-size backdrop at 1:1 today; 3290
  gives it half size.

Amended 2026-12-22 (audit): a view is drawn by the backdrop's own path, not painted by the raster and uploaded as a picture; its scales are the backdrop's; blocked by 3290.

Amended 2026-12-31: it no longer waits on 3290, which moved to after 0.3.0
with the Playdate (D-2026-12-31.2). The clause with 3290 says what it does
without it.

## Nick input

None.

## Scope

**In:**
- **The item.** `Item::View(ViewItem)` in `crates/ui/src/frame/`: a
  `ViewId`, a destination rectangle and a clip in console pixels, a layer
  and a `SortKey`. The scene (`Rc<GlyphBuffer>`), its origin and its
  `BackdropScale` are in a table on the buffer, boxed and `None` when
  there is none, as `runs` is.
  `GlyphBuffer::add_view(scene, dest, origin, scale)` builds it. A skin
  paints the scene with any painter and camera it likes (for example the
  grid kit's painter with a second `GridCamera`).
- **The buffer's own methods carry views:** `clone_from`, equality,
  `cut_items`, `fade` (as `Backdrop::fade`), `blit`, and `copy_from` with
  `copy_cells_from` (`glyph_buffer/copy.rs`), which bring the scenes of
  the views they copy. `add_view` takes in the scene's painted pictures,
  as `set_backdrop_scaled` does.
- **One drawing path a renderer.** In the raster, the one-bit renderer,
  its reference and `shuyi-app`, the body that draws a backdrop becomes a
  function that a backdrop and a view both call.
  - `shuyi-app` gives the pass, the camera and the outer buffer's mask
    state back afterwards, keeps a view's masks apart from the frame's
    (a target or a key of their own), and keeps one half-size target for
    each size used in a frame.
  - The one-bit `render_changed` marks a view's rectangle when its scene,
    or a painted picture its scene shows, changed.
- **Snapshot text** lists the view and its items indented under it, so
  a test of what happened reads it as it reads the frame.
- **Hits:** hit areas recorded inside the scene are mapped to the outer
  frame through the scale and the origin, so a click on the minimap
  reports the nested widget and a point in its pixels.
- **Limits:** one level only. `add_view` refuses a scene that holds a
  view, adds nothing and says so in its answer. A budget of views per
  frame is in the target profile, counted in `limits`.
- **The render card** gains a view with a masked sprite before it and one
  after it, both of the frame's own mask.
- New types follow ADR-0039.

**Out (do not do):**
- a view smaller than half size (a quarter, an eighth): `BackdropScale`
  can grow, so a follow-up if a game asks. A skin can paint its scene
  smaller;
- a view's pixels as a picture or a texture another item samples;
- world layers and their cameras (1120): its layers are painted into a
  scene like any other painter;
- split screen (2385, 2386, parked);
- 3D views drawn into images: 3120 (parked);
- filtered (smooth) scaling: 3236's smooth tier.

**Either order with 3290:** if 3290 is done, a view at half size is half
size in the one-bit renderers too; if not, they draw it as they draw a
half-size backdrop today, at 1:1 from the same origin and cut to its
rectangle, and the docs say so (3290 changes the one function both use).

**Estimated size:** about 1,000 lines (code 400, tests 450, docs 150).

**Split:** past 900 lines, split off hits through a view into a new
ticket.

## Implementation steps

1. Read `glyph_buffer.rs`, `glyph_buffer/backdrop.rs` and `copy.rs`,
   `snapshot.rs`, `hit.rs`, `raster.rs`, `onebit.rs` and its reference,
   and `crates/app/src/render.rs`, `render/masks.rs` and
   `render/target.rs`.
2. Take the backdrop's drawing out into one function in each renderer,
   every picture and snapshot unchanged.
3. Add the item, its table and `add_view`; then the buffer's methods.
4. Draw it in each renderer; then the masks and the half-size targets.
5. Add snapshot text and hit mapping.
6. Add the per-target budget.
7. Write the docs page: a live minimap of a grid map beside the map.

## Acceptance criteria

- [ ] A view and a backdrop of the same scene, window, origin and scale
  give equal pixels in every renderer, at each `BackdropScale`.
- [ ] A view of a 64 by 64 frame at half size fills 32 by 32 pixels of
  the outer frame, equal to the golden picture. In the one-bit renderers
  the picture is the 1:1 one until 3290 is done.
- [ ] A sprite inside the frame's mask, drawn after a view whose scene
  marks the same mask number, looks as it does with no view (the render
  card, in the window too).
- [ ] The one-bit `render_changed` equals `render` when only a view's
  scene changed (property test).
- [ ] A click on the minimap's pixel (10, 10) at scale 2 reports the
  nested hit at (5, 5).
- [ ] A scene that holds a view is refused, and the frame is as before.
- [ ] A game without `shuyi-ui`'s `raster` feature draws a view.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: scaling, the nesting refusal, hit mapping, `blit`, `copy_from`
  and `fade` with a view.
- Property: a view at scale 1 equals painting the nested items offset.
- Snapshot / integration: goldens in each renderer; the capture (2018).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

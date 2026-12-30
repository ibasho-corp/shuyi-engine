---
id: "4185"
title: Neighbouring sprites of one picture, blend and mask share a draw call and a texture lookup
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 4185 — Neighbouring sprites of one picture, blend and mask share a draw call and a texture lookup

## Context

Found by the audit of 2026-12-22, by three finders, by reading
`shuyi-app` and macroquad 0.4.16. Nothing was timed.

**Blended and masked items never batch.** `Renderer::draw_sprite` and
`draw_rect` (`crates/app/src/render.rs:620-632` and `640-658`) call
`gl_use_material` before each added, multiplied or masked item and
`gl_use_default_material` right after it. macroquad starts a new draw call
whenever the pipeline changed since the last quad, even back and forth
with nothing drawn between (`QuadGl::pipeline`, `src/quad_gl.rs:865`). So
1,000 added sparks of one picture are 1,000 draw calls. A masked sprite is
worse: `Masks::ready` (`crates/app/src/render/masks.rs:362-365`) sets
three uniforms each time, and `set_uniform` always starts a new call.

Each draw-call slot also has its own GPU buffers, 410 KB, kept for the
run (`quad_gl.rs:682-700`). 1,000 slots ask the driver for 410 MB. By
3034's measurement on a fast laptop, (78.4 − 4.3) ms ÷ 7,190 calls is
about 10 µs a call, so 1,000 calls are about 10 ms of a 16.7 ms frame.

2337's scope asked for a switch only when the blend changes. Its notes
record the switch per item as a deviation, with `Follow-ups: none`.

**Each sprite hashes its picture's path three times.**
`ImageTextures::texture` (`crates/app/src/image_textures.rs:57-84`) calls
`contains_key` and then indexes, and `draw_sprite` then calls `get`. An
`ImageId` is a path, so each is a hash of the whole string. A recoloured
sprite does more, and a painted one does three lookups in
`PaintedTextures` after one in the frame's table. A tile map draws
hundreds of sprites in a row from one sheet. Estimated: about 0.28 ms for
4118's 3,686-sprite test scene, at 25 ns a lookup; less for a real map of
about 600.

**Who reaches it.** No example or engine skin draws many blended or masked
sprites today: only tests, the render card and a snippet use them. A
game's sparks would, and so will particles (2103) and the effect presets
(4104). The lookups are every game's, but small.

## Nick input

None.

## Scope

**In:**
- The renderer binds a material before each item and gives the default
  back once, after the last item of a layer.
- A mask's texture and uniforms are set only when they change.
- The last texture found is remembered, and a miss costs one lookup.
- The picture stays the same. No public API changes.

**Out (do not do):**
- Reordering items to make longer runs. Items draw in key order (ADR-0196).
  4626, which waits for this ticket, lets items that don't overlap change
  places.
- One page for all of a game's pictures: ADR-0136 §2 chose one texture an
  image.
- The size of a draw call's buffers (4166).
- `Paint::Shaded` in a shader, and the cap on recoloured copies (3228).
- Interning `ImageId` as a number (4122).

**Either order with 3228:** if 3228 is done, its light material is one
more way to bind, and its uniforms go through the same "set only when
changed" check; if not, 3228 binds its light material through the helper
made here, and its step of switching only on change is already done.

**Either order with 3341:** if 3341 is done, add an `added` frame (1,000
added sprites of one image: 3 draw calls with the clear rectangle, 2 if a
call holds 1,000 quads or more) and a `masked` frame (1,000 sprites inside
one mask) to its stress example, and count a changed uniform as a reason a
call starts. If not, 3341 builds both frames.

**Either order with 3229:** if 3229 is done, `forget_textures` also
clears the remembered texture. If not, 3229 clears it.

**Either order with 4620:** if 4620 is done, `Uploaded` already has the
frame it was last drawn in: leave step 6's second half out, and clear the
remembered texture of a painted picture when its texture is dropped. If
not, 4620 uses the frame number put there here.

## Implementation steps

1. In `draw_items`, `draw_sprite` and `draw_rect`: bind the item's own
   material, or the default, before **every** item, painted ones and
   gizmos too, and the default after the loop. macroquad ignores a bind of
   the pipeline already in use (`quad_gl.rs:866`), so a run costs nothing
   and the renderer keeps no state of its own. The bind after the loop is
   needed: macroquad doesn't reset the pipeline between frames, and the
   glyphs, the veil and the backend's text come after.
2. In `Masks::ready`, keep for each masked slot what it was last given:
   the mask's index, the surface's size and area, and the reach. Set the
   texture and the uniforms only when one differs. Forget all of it in
   `start_buffer`: `MaskTargets::end_frame` may drop a texture, and the
   next frame's is another. Keep the `pass.set()` before a change of mask:
   macroquad reads a material's textures when the calls are drawn, not when
   they are queued.
3. Make the decision testable without a window: a pure function or a small
   type that says, for a sequence of items, when a uniform is set.
4. `ImageTextures::texture` does one lookup on a hit and returns the
   texture; `draw_sprite` uses it and drops the second `get`.
5. Remember the last `(ImageId, Option<Recolour>)` and its `Texture2D` (a
   cheap handle) in the renderer. Compare the path by address and length
   first. Clear it in `remake`, and wherever a recoloured copy is dropped.
6. In `PaintedTextures`, keep in `Uploaded` the frame it was last drawn
   in, in place of the `drawn` set: one lookup on a hit, and `end_frame`
   allocates nothing.

## Acceptance criteria

- [x] For 1,000 added sprites of one picture in a row, the pure function
      binds once; for 1,000 inside one mask it sets the uniforms once. A
      change of blend, mask, reach, surface or buffer sets them again. (The
      check that keeps the gain.)
- [x] 1,000 sprites of one image do 1 map lookup, counted over the generic
      `ImageTextures<T>`; two images in turn do one a sprite.
- [x] A picture saved under `--watch` between two draws of it shows the
      new one.
- [x] The render card gains two different masks one after the other, and
      an added rectangle between two added sprites, and matches the raster
      in the `render` and `web-render` jobs.
- [x] The notes give the draw calls of 1,000 added sprites before and
      after, worked out or counted, and `paint_us` of a large tile map
      before and after.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pure function over sequences of ways, passes and buffers; the
  lookup counts; the painted textures' existing tests, unchanged.
- Property: for any sequence of draws and replacements, the texture given
  is the one the maps hold.
- Integration: the render card, desktop and web.

## Completion notes

Each item binds the material that draws it and none gives it back until the
layer's last, so a run of like items is one draw call. A masked material is
given its mask and its uniforms only when one changed: `Told`, in
`render/masks.rs`, decides it without a window. `ImageTextures` remembers
the last texture it gave, and `PaintedTextures` keeps the frame each
texture was last drawn in.

**Draw calls**, worked out from macroquad's `QuadGl::geometry` and the
1,023 quads a call holds (`window.rs`), the clear rectangle left out:

| Frame | Before | After |
| --- | ---: | ---: |
| 1,000 added sprites of one image | 1,000 | 1 |
| 1,000 sprites inside one mask (with the sprite that marks it) | 1,002 | 3 |

**Times**, medians of 200 frames in a release build on Nick's machine, in a
real window at 240 Hz. Paint is the time in `Renderer::draw`, which is
`paint_us`; a frame of 4.2 ms is the display's own.

| Frame | Paint before | Paint after | Frame before | Frame after |
| --- | ---: | ---: | ---: | ---: |
| 3,686 sprites of one image (4118's scene) | 899 µs | 715 µs | 4.2 ms | 4.2 ms |
| 1,000 added | 436 µs | 217 µs | 12.4 ms | 4.2 ms |
| 1,000 inside a mask | 863 µs | 896 µs | 13.4 ms | 4.1 ms |

They came from a scratch example, not committed: 3341 brings the counted
frames to CI.

**Deviations:**
- The remembered texture is in `ImageTextures`, not in the renderer, and
  the recoloured copies moved in beside it: one `replace` drops the copies
  and forgets the texture, and the tests count lookups over both.
- A recoloured sprite found in its map no longer looks its image up first.
- The property test is every sequence of five draws and saves over two
  images, not a random one: `shuyi-app` has no property-test dependency.

Checked: the render card's three captures match the raster in a window on
this machine; the `render` and `web-render` jobs check it in CI.

No break: no public item changed. The game has no use of the render card
(`gh search code --repo ibasho-corp/visions-of-shuyi 'raster::card'`: no
hit), and its one `Blend::Add` (the ripples' light) draws as before.

Follow-ups: none
Book: none, a game writes nothing differently and sees the same picture.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 2323 (two lines of `draw_layers`' glyph loop and a card in `render_card.rs` are its; this ticket touches neither, and whoever lands second merges `main`)
Coordinated: told 3345, 3447, 3811, 3848, 3852 and 4163 before the first edit; 4163 has no overlap, the others didn't answer
Coordinated: 4628 only waits, not told (it changes other lines of `render.rs`)

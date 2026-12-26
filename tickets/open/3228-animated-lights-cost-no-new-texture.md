---
id: "3228"
title: "Animated lights cost no new texture per light: Paint::Shaded drawn by a light shader in shuyi-app, and the recoloured copies bounded"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2337"]
nick_input: none
completed:
---

# 3228 — Animated lights cost no new texture per light

## Context

Found by the blind-spot audit of 2026-11-23 (rendering, "animated lights
make unbounded texture copies"). Checked against the code that day.

What `shuyi-app` does with a light today (`crates/app/src/render.rs`):

- `Renderer::draw_sprite` (lines 357-388) maps `Paint::Shaded(light)`
  to `Recolour::Shaded(light)`, and looks the texture up in
  `recoloured: HashMap<(ImageId, Recolour), Option<Texture2D>>`
  (line 72). A key it hasn't seen decodes the whole PNG again, recolours
  every pixel on the CPU with `Light::apply` and uploads a new texture
  (`fn recoloured`, lines 510-525).
- Nothing ever removes an entry, but `Renderer::remake` when an image's
  file changes (line 140). So each distinct light a sprite is drawn in
  costs one decode, one CPU pass and one texture, kept for the run.
- macroquad 0.4.16 frees a texture when its last `Texture2D` drops
  (`TextureSlotGuarded`'s `Drop`, `src/texture.rs`), so removing an
  entry does free it.

Today a map is in one light (`MapLook::light`, painted by
`crates/ui/src/grid/sprite/ground.rs:46`), so the map's images get one
copy each. A light that moves breaks this:

- **2369** (parked: a day and night cycle) paints the ground
  `Paint::Shaded(from.mix(to, permille))`. `permille` runs 0 to 1000
  between two stops, so one day makes up to about a thousand distinct
  lights per pair of stops, and each one is a new copy of every ground
  image: a decode, a CPU pass and an upload in the frame the light
  moves, and memory that only grows.
- **2337** (tint and blend modes, the blocker) gives a colour that
  changes every frame `Paint::Tinted`, drawn as the draw colour with no
  copy. But a light is more than a multiply: `Light::apply`
  (`crates/assets/src/lighting.rs:107`) first moves each pixel
  `grey` of the way to its own grey, so `Tinted` can't stand in for it.
  2337's **Out** says "freeing or bounding `render.rs`'s
  recoloured-texture cache for `Shaded` ... a follow-up if a game
  animates lights". No ticket was written for it; this is that ticket.

The fix: draw `Paint::Shaded` from the image's own texture through a
shader that does `Light::apply`'s sum, the light in the sprite's own
vertices, so a new light costs nothing. The recoloured copies that remain
(`Silhouette`, `Dimmed`, a `Shaded` sprite that is added, multiplied or
drawn inside a mask, and every `Shaded` one where the shader didn't load)
go in a cache with a cap.

**Why the vertices and not a uniform.** Setting a uniform always starts a
new draw call in macroquad 0.4.16 (`QuadGl::set_uniform`,
`src/quad_gl.rs:962`). That is no cost while a map is in one light, but
3286 gives each tile a light of its own. Its worst case, a 30 × 20 map
whose neighbours all differ, would be 600 calls for one ground picture,
about 6 ms at 10 µs a call (3034's measurement of macroquad on a fast
laptop: (78.4 − 4.3) ms over 7,190 calls more). Real maps have a few
lights in regions and would start some tens of calls.
macroquad's `Vertex` has a `normal: Vec4` its own shaders don't use,
documented as free for a program's data (`src/models.rs:14`), declared by
every material's pipeline (`quad_gl.rs:489`) and uploaded as zeros today.
A light is exactly four numbers: `grey` and the three of `tint`.

Whichever way a light is drawn, in the shader or as a capped copy, its
multiply is on sRGB-encoded values, as 3227's ADR (the frame's colour
space, blending and alpha) decides. 3227 leaves the cost of animated
lights to this ticket.

Graphics are a skin (ADR-0002 §4, `AGENTS.md` rule 9): nothing here
reaches a scene, a view or the rules. The reference stays the raster
(`shuyi_ui::frame::raster`, `Paint::apply`): the window must match it
within the render card's tolerance, 2 per channel and no pixel past it
(`Tolerance::default`, `crates/ui/src/frame/raster.rs:445`). The card
already draws a `Shaded` sprite (`raster/card.rs:335`), so CI's `render`
and `web-render` jobs check the shader on desktop GL and WebGL.

**The wgpu renderer.** PR 532 (research 3034, open on 2026-11-23)
writes ADR-0136, whose §2 says "Recolouring stays on the CPU" in the
planned `shuyi-gpu` renderer (parked 3325), to keep the integer rules
exact, and that "a shader can take them over later without a change to
the API". This ticket is that later, for `Paint::Shaded`, on today's
backend. Its ADR says why a light may be within 2 per channel rather
than exact.

Amended 2026-12-22 (audit): a light travels in the sprite's vertices, not
in uniforms, so sprites of one picture in different lights share a draw
call; and a masked `Shaded` sprite keeps its copy.

## Nick input

None.

## Scope

**In:**
- **A light material** in `shuyi-app`. **From 2337 (done):** the blend
  and mask materials are in `crates/app/src/render/masks.rs`, each made
  the first time an item needs it (`made`, a `Slot`; one refused is logged
  once), from a `VERTEX` copy of macroquad's vertex shader and a `HEAD`
  that asks for `highp` where the GPU has it, else `mediump`. The light
  material goes beside them, made the same way:
  - its vertex shader is `VERTEX` with `attribute vec4 normal`, passed on
    as the varying `light`: `grey` in x and `tint` in y, z and w, the
    light's thousandths over 1000;
  - the fragment shader samples the texel `t`, computes
    `g = dot(t.rgb, vec3(0.299, 0.587, 0.114))` and
    `rgb = mix(t.rgb, vec3(g), light.x) * light.yzw`, then multiplies by
    the draw colour as macroquad's own fragment shader does. Those are
    `Light::apply`'s weights and order. `HEAD`'s precision is never
    `lowp`, which may keep only about 8 bits: a mix then a multiply would
    round past 2 per channel;
  - it has no uniforms of its own;
  - it keeps 2337's alpha blending. A `Shaded` sprite with `Blend::Add` or
    `Blend::Multiply`, or drawn `Masking::Inside` a mask or on its `Edge`,
    needs that blend's or mask's own material, so it takes a recoloured
    copy, as today (it is rare).
- **`draw_sprite` draws `Paint::Shaded` through it.** It takes the
  image's own texture (`self.images.get`) and draws with the brightness
  and opacity as the draw colour, as today.
  - `draw_texture_ex` always writes a zero `normal`, so a lit sprite goes
    through `macroquad::models::draw_mesh`: one `Mesh` the renderer keeps
    (4 vertices, 6 indices), refilled for each sprite, so none allocates.
    A pure function builds the vertices, with the corners, texture
    coordinates and `flip_x` that `draw_texture_ex` gives.
  - `draw_items` switches material only when the item's material differs
    from the last item's, and returns to the default material after the
    last one, so items stay in order. Lit sprites of one picture in a row
    are one draw call whatever their lights; another picture, or an unlit
    sprite between them, starts a new one.
  - The choice is a pure function the tests call:
    `fn shading(paint: Paint, way: Way, light_material: bool) ->
    Shading`, where `way` is what `material_for(blend, masking)` gives
    today and `Shading` is `Own`, `Lit(Light)` or
    `Copy(Recolour)`: `Lit` only for `Way::Plain`. It lives in a module of
    its own (`crates/app/src/render/shading.rs`, beside `masks.rs`, whose
    `Way` it reads) so `render.rs` doesn't grow.
- **The recoloured copies are bounded.** `recoloured` becomes a
  `RecolourCache<T>` (generic over the texture, as `ImageTextures<T>`
  and `PaintedTextures<T>` are, so it is tested without a window), in
  `shading.rs`:
  - at most `RECOLOURED_MAX = 512` copies; a new one past that drops
    the copy drawn longest ago (each entry keeps the frame it was last
    drawn in);
  - `forget(image)` does what `Renderer::remake`'s `retain` does today;
  - a `None` (a file that doesn't decode) counts as an entry too, so a
    bad file isn't decoded every frame;
  - the module doc says why the cap exists and what it costs when a
    frame needs more than 512 (copies made again, never a wrong
    picture).
- **The light material fails to load:** logged once, and `Shaded`
  falls back to recoloured copies in the bounded cache, as 2337 falls
  back to `Alpha`. It never panics.
- **Docs:**
  - `Paint::Shaded`'s doc comment (`crates/ui/src/frame/glyph_buffer.rs`)
    says `shuyi-app` draws it from a copy made for each light, so a colour
    that changes every frame uses `Tinted`; replace it with: a light may
    change every frame and differ from sprite to sprite at no cost, but
    for a sprite that is added, multiplied or inside a mask, which takes a
    copy for each light;
  - `render.rs`'s module doc: a `Shaded` sprite is drawn from its
    image's own texture through the light material;
  - `docs/platform-backends.md`, *`present`*: a backend draws
    `Paint::Shaded` within the frame's tolerance of `Paint::apply`, and
    may do it in a shader;
  - an ADR (the `write-adr` skill, the next free number): `Shaded` is
    drawn in a shader within 2 per channel of `Light::apply`, the light
    is vertex data and why not a uniform, and `shuyi-app`'s recoloured
    copies are capped. If
    `docs/adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md`
    is in `main` by then, the ADR amends its §2, and the PR adds a line
    to 3325's **Scope**: `shuyi-gpu` draws `Paint::Shaded` through the
    same light shader, the light in its vertices (which that ticket plans
    at 20 bytes: say how much they grow), and its recoloured copies keep
    this cap.
- **The render card** (`shuyi_ui::frame::raster::card`, 2392): beside
  the `dusk` sprite, a sprite in each bound of a light: `grey` 0,
  `grey` 1000, a `tint` of 0 in one channel and 1000 in the others. The
  `render` and `web-render` jobs then check each bound against the
  raster.
- **Either order with 2335** (turned sprites): if 2335 is done, its
  texture made on the CPU for a turned sprite leaves a `Paint::Shaded`
  light out of its pixels and its cache key, and is drawn through the
  light material, as it does for 2337's `Tinted`. If not, nothing to do
  (2335 does it; its clause with 3228 says how).
- **Either order with 3341:** if 3341 is done, lower the `lights`
  frame's upload budget in `crates/app/examples/render_stress.rs` to 0
  (no recoloured copy per light once the plain images are up), pass each
  lit quad through 3341's draw counter with the light material's pipeline
  in its key, and add a frame of 600 sprites of one image in 600 lights,
  expected at one draw call besides the clear rectangle's; if not,
  nothing to do (3341 builds both frames on the light material).
- **Either order with 4185:** if 4185 is done, bind the light material
  through its bind before every item (macroquad ignores a bind of the
  pipeline in use). The light is in the vertices, so no uniform goes
  through its set-only-when-changed check, and the bullet above that
  `draw_items` switches material only on change is already true. If not, do
  that bullet here, and 4185 brings the added, multiplied and masked items
  onto it. Why it matters: today `draw_sprite` and `draw_rect`
  (`crates/app/src/render.rs`, about lines 620-658) give the default
  material back after every blended item, and a change of pipeline breaks
  the batch.
- **For the game:** no API change. A `Shaded` sprite's window pixels may
  move by up to 2 per channel; the raster and every snapshot are
  unchanged. The completion notes get a `Behaviour:` line:
  `Behaviour: shuyi-app: a Paint::Shaded sprite is drawn by a shader, within 2 per channel of Paint::apply, and recoloured copies are capped at 512`.
  The game's PR that moves the pin follows this one.
- **Public types (ADR-0039):** none new in a public API; `Shading`,
  `RecolourCache` and `RECOLOURED_MAX` are `pub(crate)`.

**Out (do not do):**
- Changing `Light`, `Light::apply`, `Paint::apply` or the raster: the
  CPU sum stays the reference.
- `Paint::Dimmed` and the silhouette in a shader: neither changes over
  time, so one copy per image is enough.
- The light cycle itself, `Light::mix` and `LightCycle` (2369 builds
  them; it waits on this ticket).
- Point lights, normal maps and lit world layers (2328 does them, on
  3237's materials), and a game's own shaders and materials (parked 2327).
- The wgpu renderer (parked 3325): only the ADR line and its **Scope**
  line above, and only if ADR-0136 is merged.
- How `recoloured` decodes a picture (2234 moved it off PNG only:
  `render::pixels`).
- The one-bit renderer: it computes each pixel already and makes no
  copy.
- Unlit sprites through the light material (a light that changes nothing
  would draw them the same): it would save the call that starts where lit
  and unlit sprites alternate, and put every sprite on a shader of ours.
- A light per tile: 3286 does it.

**Estimated size:** about 750 lines (code 330, tests 270, docs and the
ADR 150).

## Implementation steps

1. Read `crates/app/src/render.rs` (`Recolour`, `draw_sprite`,
   `draw_items`, `recoloured`, `remake`), `image_textures.rs` and
   `painted.rs` (the generic caches), 2337's materials in
   `render/masks.rs`, and macroquad 0.4.16's `src/models.rs` (`Vertex`,
   `Mesh`, `draw_mesh`), `src/texture.rs` (`draw_texture_ex`'s vertices)
   and `src/quad_gl.rs` (its shaders, and what starts a new draw call in
   `geometry`).
2. Write `crates/app/src/render/shading.rs`: `Shading`, `fn shading`, the lit
   quad's vertices, `RecolourCache<T>` with `RECOLOURED_MAX`, and their
   unit tests.
3. Write the light material's two shaders in `render/masks.rs`, made the
   first time a sprite needs it.
4. Change `draw_sprite` and `draw_items` to draw `Shading::Lit` through
   the light material and the kept `Mesh`, switching material only on
   change, and the copies through `RecolourCache`. `remake` calls
   `forget`.
5. Add the light's bounds to the render card, and run the `render_card`
   example locally against the raster (`--features capture`).
6. Write the doc comments, `docs/platform-backends.md`'s line and the
   ADR, then run the gates.

## Acceptance criteria

- [ ] With the light material loaded, `shading(Paint::Shaded(l),
      Way::Plain, true)` is `Lit(l)` for any light `l`, so no copy is
      made; with `false`, or for an added, multiplied or masked sprite, it
      is `Copy(Recolour::Shaded(l))`.
- [ ] 600 lit sprites of one image in 600 different lights set the light
      material once, no uniform, and need no texture but the image's: the
      light is only in their vertices (a unit test over the vertices, and
      the draw counter's count if 3341 is done).
- [ ] A lit quad's corners and texture coordinates equal
      `draw_texture_ex`'s, flipped and not (a unit test on hand-worked
      numbers).
- [ ] Drawing one image in 2,000 different lights, one after another,
      leaves `RecolourCache` at no more than 512 entries, through the
      fallback path (a unit test over `RecolourCache<u32>`).
- [ ] The entry dropped past the cap is the one drawn longest ago; one
      drawn in the last frame is never dropped while an older one is
      there.
- [ ] `forget(image)` removes every copy of that image and no other.
- [ ] The render card, with the four light bounds, matches the raster
      within `Tolerance::default()` (2 per channel, no pixel past it) in
      CI's `render` and `web-render` jobs.
- [ ] No existing snapshot or raster test changes.
- [ ] A light material that fails to load is logged once and the frame
      still draws, through copies.
- [ ] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (no API changes; likely the latter).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `shading` for every paint, each way (plain, blended, masked) and
  both material states; the lit quad's vertices;
  `RecolourCache` at the cap, past it, the order of eviction, `forget`,
  and a `None` entry kept.
- Property: for any sequence of draws, `RecolourCache` never holds more
  than `RECOLOURED_MAX` entries, and a lookup of a key just inserted
  hits.
- Snapshot / integration: the render card's four light bounds and
  `dusk`, window against raster, desktop and web (the `render` and
  `web-render` jobs).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

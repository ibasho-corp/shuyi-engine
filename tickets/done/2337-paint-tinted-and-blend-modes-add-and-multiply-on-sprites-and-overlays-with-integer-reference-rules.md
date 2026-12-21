---
id: "2337"
title: "Paint::Tinted and blend modes (add and multiply) on sprites and overlays, with integer reference rules in frame-png"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 2337 — Tint and blend modes on sprites and overlays

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and the 2D engines GameMaker, Defold and Construct 3.
Every one of them can tint a sprite, and most can blend it:

- Godot: `CanvasItem.modulate` tints, and `CanvasItemMaterial` blends
  (mix, add, subtract, multiply, premultiplied alpha)
  (<https://docs.godotengine.org/en/stable/classes/class_canvasitemmaterial.html>);
- Bevy: `Sprite::color` tints; additive needs a material of your own;
- Unity: `SpriteRenderer.color` tints; additive needs a shader;
- GameMaker: `image_blend` tints, `gpu_set_blendmode` blends;
- Defold: every sprite has a `tint` and a blend mode (alpha, add,
  multiply, screen) (<https://defold.com/manuals/sprite/>);
- Construct 3: blend modes on every object, screen included.

What Shuyi has today (checked 2026-10-20):

- `crates/ui/src/frame/glyph_buffer.rs:160-189`: `Paint { Image,
  Solid(Rgb), Dimmed, Shaded(Light) }`. `Paint::Solid` draws a
  silhouette in one colour, and its doc comment names a hit flash, so a
  flash in any colour already works.
- `glyph_buffer.rs:191-226`: a `Sprite` has `opacity` and `brightness`
  (a grey multiply).
- `Paint::Shaded(Light { grey: 0, tint })` is a per-sprite colour
  multiply (`crates/assets/src/lighting.rs`, `Light::apply`). But
  `shuyi-app` draws it from a recoloured copy of the image, cached per
  `(ImageId, Recolour)` and never freed (`crates/app/src/render.rs:58-60`,
  `249-263`). A tint that changes every frame (a colour pulse) would
  upload and keep a new texture each frame, though the renderer already
  multiplies by a draw colour for free (`render.rs:271-285`).
- `glyph_buffer.rs:142-158`: an `Overlay` (a rectangle) has a colour
  and a layer, and no opacity.
- No blend mode exists. A search of `crates/`, `docs/` and `tickets/`
  for blend, additive, multiply and modulate finds only 3D alpha
  (3102 to 3104), animation blending (2104, 3110), and a parked
  shader ticket's materials (2327).

The parked 2D effects (2326 screen passes, 2327 a game's shaders and
materials, 2328 lights) all wait for the wgpu renderer (3325). This
ticket doesn't: macroquad already multiplies a texture by a draw colour,
and `load_material` takes a pipeline with its own blend state
(macroquad 0.4.16, miniquad 0.4.11's `PipelineParams::color_blend`).

Why it matters:

- **The game** doesn't need it: it has `Solid`, `Dimmed`, `Shaded` and
  `brightness`. Its frames must not change (the defaults draw as today).
- **Other 2D games** expect it: one white or grey sprite drawn in many
  colours (bullets, pickups, icons by state), a colour pulse, additive
  glow for fire, lasers and sparks, multiply shadows. Particles (2103,
  parked) look flat without additive blending.
- Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)):
  the features most 2D games expect come after the MVP, not parked.
  This is the cheapest of the 2D effects, and the one 2103 wants when it
  is unparked.

Graphics are a skin (ADR-0002 §4, `AGENTS.md` rule 9). Tint and blend
are look data a skin sets on frame items. No scene, view, simulation or
record holds them.

**From 2399 (done):** a painted picture (`Item::Painted`, ADR-0078) has
no tint or blend mode, only a `brightness`. Whether this ticket's tint and
blend modes reach painted items too is its call; if they do, the raster,
`shuyi-app` and the one-bit renderer's `draw_painted` take them as they
take a sprite's.

**From 4127 (done):** `Blend` exists, in `glyph_buffer.rs` (not a
`frame/blend.rs` yet), with `Alpha` and `Add` and `Blend::name`, and
`Sprite.blend` with `Sprite::blended`; the snapshot word ` blend=add`
sits after the paint's word and before a masking's (` marks=N`,
` inside=N`, ` edge=N/W`). The raster adds in floats (`raster::mix`),
`shuyi-app` draws `Add` with its own material (`render/masks.rs`,
`add_state`), and the one-bit renderers skip an `Add` sprite. This
ticket builds on them: it adds `Multiply`, moves `Blend` and the
raster's rules to `frame/blend.rs` and integers, gives `Add` its one-bit
rule (in place of the skip) and keeps `render/masks.rs`'s masked
materials blending as their sprite's `blend` says.

## Nick input

None.

## Scope

**In:**
- **`shuyi_ui::frame::blend`** (`crates/ui/src/frame/blend.rs`,
  `no_std`, integers only), re-exported as `shuyi_ui::frame::Blend`:
  - `#[derive(Copy, Clone, PartialEq, Eq, Debug, Hash, Default)]
    pub enum Blend { #[default] Alpha, Add, Multiply }`, with
    `pub const fn name(self) -> &'static str` (`"alpha"`, `"add"`,
    `"multiply"`), as `Layer::name` is;
  - `pub const fn mul(x: u8, y: u8) -> u8`, the one rounding rule:
    `(x·y + 127) / 255` in `u32`, which is `x·y / 255` to the nearest
    (there is never a tie);
  - `Blend::mix(self, under: Rgb, over: Rgb, alpha: u8) -> Rgb`, per
    channel, with `s` the item's colour (`over`), `a` its alpha and `d`
    what is beneath (`under`), in `u32`, each rounded once:
    - `Alpha`: `(s·a + d·(255 − a) + 127) / 255`;
    - `Add`: `min(255, d + mul(s, a))`;
    - `Multiply`: `(d·(65025 − a·(255 − s)) + 32512) / 65025`, which is
      `d` times `s` at full alpha and `d` at none.
  - The module doc says where an item's `s` and `a` come from: for a
    sprite pixel, `s = mul(paint.apply(texel), brightness)` and
    `a = mul(texel alpha, opacity)`; for an overlay, its colour and its
    opacity. It also says that a GPU draws within one step per channel
    of these rules, and gives the one-bit rule (below). These rules are
    the frame's, like `Paint`'s; no ADR.
- **`Paint::Tinted(Rgb)`** (`glyph_buffer.rs`): each pixel multiplied
  by the colour, `mul` per channel; white leaves the image as it is.
  - Its doc comment says it is Godot's `modulate` and Bevy's
    `Sprite::color`, and that it costs nothing to change every frame.
  - `Paint::Shaded`'s doc comment gains a line: each light makes a copy
    of the image in `shuyi-app`, so a colour that changes every frame
    uses `Tinted`.
  - It composes with `brightness` and `opacity` as the other paints do.
- **`Sprite.blend: Blend`** (`Sprite::new` sets `Alpha`) and
  `#[must_use] pub const fn blended(self, blend: Blend) -> Self`, like
  `painted`.
- **`Overlay.opacity: u8`** (255 = solid) and **`Overlay.blend:
  Blend`**. `Overlay::new` keeps its signature and sets 255 and `Alpha`.
  `#[must_use] pub const fn with_opacity(self, opacity: u8) -> Self`
  and `#[must_use] pub const fn blended(self, blend: Blend) -> Self`.
- **`GlyphBuffer::fade`** (`glyph_buffer.rs:725-748`): `Alpha` and
  `Add` items fade as today. A `Multiply` item is left as it is: what is
  beneath it is already darkened, and fading it too would darken twice.
  Its doc comment says so.
- **Snapshots** (`crates/ui/src/frame/snapshot.rs`): words appear only
  when not the default, so no existing snapshot changes.
  - A sprite (`sprite_line`): ` tint=colour` in the paint's place
    (beside ` solid=`, ` dimmed`, ` shade=`), then ` blend=add` or
    ` blend=multiply`, before ` clip=`.
  - An overlay: `layer  x,y wxh  colour`, then ` opacity=N` (below 255),
    then ` blend=add` or ` blend=multiply`.
  - The module doc, which is the format's spec, lists the new words.
- **`frame-png`** (`crates/cli/src/frame_png.rs`), the reference:
  - `Image::blend(&mut self, x, y, color: Rgb, alpha: u8, blend:
    Blend)` calls `Blend::mix`. `Image::fill` passes `Blend::Alpha` at
    255. Floats leave the colour arithmetic; where a texel is sampled
    stays as it is.
  - `blit` takes `tint: Rgb`, `opacity: u8` and a `Blend` instead of
    `tint: [f32; 4]`: `s = mul(paint.apply(texel), tint)` per channel
    and `a = mul(texel alpha, opacity)`. `draw_sprite` passes its
    brightness as a grey tint, its opacity and its blend. The glyph path
    passes the cell's fg, 255 and `Alpha`.
  - `draw_items` draws an overlay with its opacity and blend.
  - The module doc's "pixel for pixel" line says: to `frame::blend`'s
    rules.
- **The one-bit renderer** (`crates/ui/src/frame/onebit.rs` and
  `onebit/reference.rs`, kept equal):
  - `Paint::Tinted` draws as `Paint::Image`, as `Shaded` does today
    (the `solid` match in `draw_sprite`);
  - `Add` lightens: only the item's white pixels are drawn (a set OR);
  - `Multiply` darkens: only its black pixels are drawn (a set AND).
    Drawing them as normal would show the black surround of additive
    art and the white surround of multiply art as solid boxes;
  - an overlay's opacity dithers in the Bayer order a sprite's does
    (`shows`, `onebit.rs:980`);
  - in the fast renderer an overlay at full opacity with `Alpha` keeps
    today's whole-byte `fill`; any other overlay may be drawn pixel by
    pixel with `set`, as a sprite is (they are rare);
  - a rectangle whose shade `flips` (`shades.shape(color).flips`)
    stays as it is: blend and opacity don't apply to it.
  - **From 2389 (done):** a flipping rectangle is one in a role whose
    pattern map says `invert: true` (2388), and the one-bit tests draw
    in `onebit::test_map`'s swatches (`Swatch::Invert` flips).
  - **From 3056 (done):** `draw_sprite` writes a byte at a time, its
    pixels from `Columns` (`Run` pixel for pixel, `Table` otherwise),
    as `out & !m | bits & m`: `Paint::Tinted` goes through it as
    `Image`; `Add` writes only the item's white pixels (`out | bits &
    m`) and `Multiply` only its black ones (`out & (bits | !m)`); and
    tinted, added and multiplied sprites join
    `sprites_draw_as_the_reference_does` (`onebit/speed_tests.rs`)
    against `reference`.
- **`shuyi-app`** (`crates/app/src/render.rs`):
  - `Paint::Tinted(c)` in `draw_sprite`: no recolour, and `c` is the
    tint (scaled by brightness, as `Solid`'s colour is). It never makes
    a recoloured copy.
  - Two materials, made once in `Renderer::new` with
    `macroquad::material::load_material` (a safe function; `shuyi-app`
    denies `unsafe_code`):
    - the vertex shader is a copy of macroquad's own GLSL 100 one
      (`shader::VERTEX` in macroquad 0.4.16's `src/quad_gl.rs`), which
      divides `color0` by 255;
    - the fragment shader computes `c = color * texture2D(Texture, uv)`
      and outputs `vec4(c.rgb * c.a, c.a)`. Every float in it is
      `lowp`, as in macroquad's own fragment shader, because GLSL ES
      1.00 has no default float precision there;
    - `MaterialParams { pipeline_params: PipelineParams { color_blend,
      ..Default::default() }, ..Default::default() }`, with
      `color_blend` from `macroquad::miniquad::{BlendState, BlendFactor,
      BlendValue, Equation}`:
      - `Add`: `BlendState::new(Equation::Add, BlendFactor::One,
        BlendFactor::One)`;
      - `Multiply`: `BlendState::new(Equation::Add,
        BlendFactor::Value(BlendValue::DestinationColor),
        BlendFactor::OneMinusValue(BlendValue::SourceAlpha))`.
  - `draw_items` calls `gl_use_material` when an item's blend differs
    from the last item's, and `gl_use_default_material` after the last
    one, so items stay in order.
  - Overlays draw with `Color::from_rgba(r, g, b, opacity)`.
  - A material that fails to load is logged once, and its items draw as
    `Alpha`; it never panics.
  - GLSL 100 runs on desktop OpenGL and the web build's WebGL 1.
    `window_conf` (`crates/app/src/lib.rs`) keeps miniquad's default on
    macOS, OpenGL; the module doc says a Metal build would need the
    shaders in MSL too.
- **Docs:**
  - `docs/platform-backends.md`, *`present`*: a backend draws a sprite's
    `paint` and `blend`, and an overlay's `opacity` and `blend`, as
    `shuyi_ui::frame::blend` says;
  - `crates/ui/src/frame.rs`'s module doc names `blend`.
- **Other tickets, edited in this PR** (`write-ticket`, *Check the
  dependency chain*):
  - 2103 (parked): its look keys may carry a `Paint::Tinted` and a
    `Blend` (additive sparks);
  - 2327 (parked): it already says that tint and blend exist per
    sprite, so its materials are for what they can't do; that a sprite
    with a material keeps its `blend` as the pipeline's blend state and
    takes its `Paint::Tinted` colour as an input; and that
    `palette_swap` stays the tool for team colours. Check that those
    lines still match what this PR builds;
  - 3325 (parked; ADR-0136 §10 planned it): the renderer draws
    `Paint::Tinted`, `blend` and an overlay's opacity to `frame::blend`'s
    rules. Check that its lines still match what this PR builds;
  - 3017 (parked): per-sprite tint and blend are optional capabilities
    (one-bit draws them by the one-bit rule; the GBA blends per layer).
- **The reference changes** go in `shuyi_ui::frame::raster` (2332), not
  in `frame_png.rs`.
- **The render card** (2392, which 2018's `render` job compares with
  the window): add tinted, added and multiplied sprites and an overlay
  at half opacity to the card (`raster::card`). **From 2019 (done):**
  CI's `web-render` job builds the card for the web and compares it with
  the raster in WebGL, so the web shows them too.
- **Either order with 2335** (turned sprites): if 2335 is done, its
  turned-sprite paths (`frame-png`'s per-pixel fill, the one-bit
  `dest_pixel` path, `shuyi-app`'s texture made on the CPU) take
  `Tinted` and `blend` too; `shuyi-app` leaves a `Tinted` paint out of
  that texture and its cache key and draws it as the draw colour. If
  not, nothing to do (2335 does it; its clause with 2337 says how).
- **From 2339 (done):** the veil is blended in the raster's
  `Painter::render` (`crates/ui/src/frame/raster.rs`) at `alpha / 255`
  through its `blend`: move that call onto `Blend::mix` with
  `Blend::Alpha`.
- **Either order with 1120** (world layers, parked): if 1120 is done,
  its world-layer sprite items draw `paint` and `blend` through the code
  here. If not, add a line to 1120 saying its sprite items carry them.
- **From 2802 (done):** the book's chapter 2, "The frame and skins"
  (`site/content/learn/book/frame-and-skins.md`), gets a short section
  with a tinted sprite and an additive one, its code in
  `site/snippets/`.
- **Public types (ADR-0039):** `Blend` (a set that may grow) is
  `#[non_exhaustive]`. **From 2082 (done):** `Paint`, `Sprite` and
  `Overlay` are already under the ADR (`#[non_exhaustive]`, built with
  `new`).
- **For the game:** its frames don't change. `Overlay` and `Sprite`
  gain fields that `new` sets, and `Paint` a variant: all additive,
  since 2082 made the three `#[non_exhaustive]`. No `Breaking:` line.
- **Either order with 3229:** if 3229 is done, nothing to do: its web
  plugin replays these materials' programs after a lost WebGL context,
  like macroquad's own, and its canvas check covers the blended items;
  if not, nothing to do (3229 covers them when it lands).

- **Either order with 3277** (Floating text for every game; written 2026-11-28): 3277 builds beside this ticket and its scope says what it takes from here. If 3277 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3277 does its part when it lands).

**Out (do not do):**
- **Screen**, subtract, min and max blending: a follow-up if a game
  asks (Defold and Construct have screen; it is one more material, one
  formula, and the lighten rule in one-bit);
- opacity and blend on 2336's drawn shapes;
- blending cells and glyphs (cells stay opaque; `blend_bg` stays);
- shaders, materials and per-pixel or masked blending (2327);
- palette swap and team colours on full-colour art (2327): a multiply
  tint over full-colour art looks muddy;
- screen passes and bloom (2326); full-screen flashes and fades (2340
  and 2339, on the frame's veil); lights (2328); emissive maps (a
  follow-up if a game asks, as 2328's **Out** says);
- building the wgpu renderer (3325) or target capabilities (3017): this
  PR only adds a line to each;
- freeing or bounding `render.rs`'s recoloured-texture cache for
  `Shaded` (`Tinted` makes no copy): 3228, which waits on this ticket;
- changing `Light::apply`, `Rgb::dimmed` or `Rgb::scale`.

## Implementation steps

1. Read `glyph_buffer.rs` (`Overlay`, `Paint`, `Sprite`, `fade`),
   `snapshot.rs`, `frame_png.rs` (`Image::blend`, `fill`, `blit`,
   `draw_items`, `draw_sprite`), `onebit.rs` and `onebit/reference.rs`
   (`draw_items`, `shows`, `draw_sprite`), `crates/app/src/render.rs`,
   and macroquad 0.4.16's `src/material.rs` and `src/quad_gl.rs`.
2. Write `frame/blend.rs`: `Blend`, `mul`, `Blend::mix`, the module doc
   and the property tests. Re-export `Blend` from `frame.rs`.
3. Add `Paint::Tinted`, `Sprite.blend`, `Overlay.opacity` and
   `Overlay.blend` with their builders and doc comments, and the `fade`
   rule. Add `blend: Blend::Alpha` to any full `Sprite` literal left in
   `shuyi-ui`'s own tests.
4. Add the snapshot words and their tests.
5. Move `frame-png`'s pixel path onto `frame::blend` and draw the new
   fields. Run the existing tests in `crates/cli/src/frame_png/tests.rs`
   before changing any of them.
6. Add the one-bit rules to `onebit.rs` and `onebit/reference.rs`, and
   extend `speed_tests.rs`'s random `Thing` with tints, blends and
   overlay opacities.
7. Add `Tinted` and the two materials to `render.rs`, with the pure
   choices (the recolour and draw colour a paint gets; the `BlendState`
   per mode) in functions the tests can call.
8. Check the window and the web build against `frame-png` (2392's card,
   in the `render` and `web-render` jobs).
9. Write the docs and the lines in the other tickets, and run the
   gates.

## Acceptance criteria

- [ ] ~~No existing snapshot changes: no `.snap` file and no snapshot
      string in a test is edited.~~ (not done: dropped, it contradicts
      the render card's bullet in **In**: the card's snapshot gains the
      nine lines of the items put on it, and no line of it changed; and
      `it__draw_order__draw_order.snap.png` moves by 1 in one channel on
      336 pixels of the one sprite on the card at opacity 128 and
      brightness 102, as the integer rule rounds its colour, then its
      mix, where floats rounded once. Every other snapshot, and every
      snapshot string in a test, is as it was.)
- [x] The existing tests in `crates/cli/src/frame_png/tests.rs` pass
      with their expected values unchanged.
- [x] A test frame (the test card tinted, added and multiplied over a
      known background, and an overlay at half opacity, alone and
      added) is drawn by `frame-png` with hand-worked pixel values in
      its test, and its picture is in the PR.
- [x] The desktop and web builds draw tinted, added and multiplied
      sprites and a half-opacity overlay within one step per channel of
      `frame-png` (2392's card, in the `render` and `web-render` jobs).
- [x] A `Paint::Tinted` sprite in `shuyi-app` never asks for a
      recoloured texture (a unit test of the pure choice).
- [x] The one-bit fast renderer still draws as the reference does, with
      random tints, blends and overlay opacities.
- [x] 2103, 2327, 3017 and 3325 each have their line, and 1120 and 2335
      theirs unless they are done.
- [x] `shuyi-ui` still builds for `thumbv7em-none-eabihf`.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit:
  - `mul` and `Blend::mix` on hand-worked values: `Add` of
    `(200, 100, 0)` at 255 over `(100, 200, 50)` is `(255, 255, 50)`;
    `Multiply` of black at 128 over 200 is 100; `Alpha` of
    `(10, 20, 200)` at 128 over 16 is `(13, 18, 108)` (as
    `frame_png/tests.rs` has it today);
  - `Paint::Tinted(white)` leaves a colour as it is; the test card's
    white border tinted is the tint;
  - `fade` leaves a `Multiply` item's colour and brightness as they are
    and darkens an `Add` one;
  - the snapshot words: each one alone, and none at the defaults;
  - one-bit: an `Add` sprite's black pixels and a `Multiply` sprite's
    white pixels leave the frame as it was; an overlay at opacity 128
    dithers as a sprite at 128 does;
  - `shuyi-app`'s pure choices: the recolour and draw colour per paint,
    the `BlendState` per mode.
- Property:
  - for every mode, `a = 0` leaves `d`; `Add` never darkens;
    `Multiply` never brightens; `Add` of black and `Multiply` of white
    leave `d`;
  - `Alpha` equals `round(s·a/255 + d·(255 − a)/255)` computed in `f64`
    for random `s`, `a` and `d`;
  - the one-bit fast renderer equals the reference (the existing
    property, with the wider `Thing`).
- Snapshot / integration: the test frame through `frame-png`; the
  desktop and web builds as above.

## Completion notes

Done 2026-12-21.

- `shuyi_ui::frame::blend` (new, `no_std`, integers): `Blend` moved
  here from `glyph_buffer.rs` (still re-exported there and from
  `frame`), with `Multiply`; `mul`; `Blend::mix`; the module doc gives
  the rules, where `s` and `a` come from, the GPU's step and the
  one-bit rule. Property tests: no alpha leaves `d`, `Add` never
  darkens, `Multiply` never brightens, adding black and multiplying
  white change nothing, `Alpha` is the float rule rounded once, `Add`
  and `Multiply` within a step of floats.
- `Paint::Tinted(Rgb)`, `Overlay.opacity` and `Overlay.blend` with
  `with_opacity` and `blended`; `fade` leaves a multiplied rectangle or
  sprite as it is; the snapshot words ` tint=`, ` blend=multiply`, and a
  rectangle's ` opacity=` and ` blend=` (the module doc lists them).
- The raster (`shuyi_ui::frame::raster`, frame-png's painter since 2332)
  mixes every pixel through `Blend::mix`: no float is left in its colour
  arithmetic; the veil too. `raster/blend_tests.rs` is the test frame,
  each pixel worked out by hand.
- One-bit: `Tinted` draws as `Image`; added items draw only their white
  pixels and multiplied ones only their black (`meet`, a byte at a
  time; `Target::meet` in the reference); a rectangle's opacity dithers
  as a sprite's (`fill_as`); full-opacity laid-over rectangles keep the
  whole-byte `fill`. An added sprite, which 4127 skipped, is drawn now.
  `speed_tests`' random `Thing` takes tints, every blend (added with a
  mask's marks too) and rectangles' opacities and blends.
- `shuyi-app`: `paint_choice` gives `Tinted` no recoloured copy and its
  colour as the draw colour; `render/masks.rs`'s `Way` and `Meet` give
  added and multiplied items (sprites and rectangles, masked sprites
  too) their materials; rectangles draw at their opacity.
- The render card gains a row of tints and blends (rows 12 and 13 from
  x 132): `render_card` in a window on this machine passed all three
  captures, the worst difference 1 a channel. CI's `render` and
  `web-render` jobs hold the same on Linux and WebGL.
- Docs: `docs/platform-backends.md` (*present*), `frame.rs`'s module
  doc, the book's chapter 2 (*Tints and blends*, `site/snippets`'
  `paint_seed` and its test), and the lines in 1120, 2335, 3017, 3325,
  3227, 3228, 3229 and 3277; 2103 and 2327 already said what this
  built.

Deviations:

- The reference changes are in `shuyi_ui::frame::raster`, not
  `frame_png.rs` (as **In** said, after 2332); the test frame is the
  raster's test, `frame-png`'s painter. Its picture in the PR is the
  render card's new row, as the window drew it.
- `shuyi-app`'s materials stay where 4127 put them (`render/masks.rs`):
  made the first time an item needs one (a `Slot`; refused, logged once
  and drawn laid over), not in `Renderer::new`; their fragments ask for
  `highp` where the GPU has it, else `mediump`, as 4127's do, not
  `lowp`. `Add` keeps 4127's state (`SrcAlpha`, `One`) over an
  unmultiplied colour, which is the ticket's (`One`, `One`) over a
  premultiplied one. Only `Multiply`'s fragment multiplies its colour by
  its alpha. Each blended item sets its material and gives the default
  back after it, as a masked sprite already did, rather than only when
  the blend changes: the items stay in order either way.
- `blend::mul_rgb` (crate-private) multiplies a colour by a colour, for
  `Paint::Tinted::apply` and the raster.
- Two goldens moved: the render card's snapshot (new lines only) and
  the draw-order band (1 step, one sprite), per the first criterion.

Coordinated: 4151 (both edit `site/content/learn/book/frame-and-skins.md`; 4151, #1094, lands first and raises the page's cap in `tools/book-budget.ron`; this PR merges `main` after it and raises that row again if the two together pass it)

Follow-ups: none

No break: `Paint`, `Sprite`, `Overlay` and `Blend` are
`#[non_exhaustive]`, and `Blend` is still at
`shuyi_ui::frame::glyph_buffer::Blend`.

Behaviour: shuyi-ui: the raster draws in integers by `frame::blend`'s rules: a pixel of a sprite below full brightness (or tinted) and partly see-through may be 1 off in a channel from before, so a game's kept shot (`frame-png --shots`) of such a frame is remade; hello-grid's shots and preview are unchanged, and the game's `shuyi.ron` shots were not checked here (they run behind its `private-assets`).
Behaviour: shuyi-ui: a one-bit frame draws a sprite of `Blend::Add` (its white pixels only), which it left out before.

Game: nothing to adopt, the game sets no blend, tint or rectangle opacity (searched `ibasho-corp/visions-of-shuyi` for `assert_binary_snapshot`, `frame::raster` and `Overlay {`: no binary snapshot, no raster use beyond the test card).

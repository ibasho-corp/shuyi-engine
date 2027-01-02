---
id: "3229"
title: Losing the GPU context or surface rebuilds every texture from its source
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3229 — Losing the GPU context or surface rebuilds every texture from its source

## Context

A browser can take a page's WebGL context away at any time: a phone
browser with the tab in the background, a GPU driver reset, too many
contexts open at once. The page gets `webglcontextlost`, and later
`webglcontextrestored` only if it called `preventDefault` on the first.
After a restore every GL object is gone: textures, buffers, shaders,
programs, uniform locations, vertex arrays and framebuffers.

Nothing in the engine handles this today. A grep of `crates/`, `docs/`
and `tickets/` for `webglcontextlost`, `context lost`, `device lost`
and `surface lost` finds no plan (the blind-spot audit of 2026-11-22,
checked again for this ticket). `crates/cli/web/mq_js_bundle.js`
(macroquad's loader, vendored) never listens for either event. So a
lost context leaves a black or frozen canvas, and the game can't come
back without a reload, which loses whatever the player hadn't saved.

What the renderer holds, and why it can't simply start over:

- `Renderer` (`crates/app/src/render.rs`) keeps the font atlas texture,
  `images: ImageTextures<Texture2D>`, `recoloured` copies and
  `painted: PaintedTextures<Texture2D>`. `Renderer::with_files` uploads
  the atlas PNG and then drops its bytes, so the atlas has no source to
  rebuild from.
- `ImageTextures` (`crates/app/src/image_textures.rs`, ADR-0128 §5,
  ticket 3317) makes each texture the first frame a sprite draws it and
  keeps it for the run. It also keeps each texture's file in `sources`,
  so it can make them again.
- `PaintedTextures` (`crates/app/src/painted.rs`, ADR-0078) uploads a
  picture only in a frame whose revision or size differs from the last
  upload. After a loss, a picture whose revision hasn't moved would
  never be uploaded again.
- `Renderer` also keeps render targets between frames: `stretch` and
  `half` (each a `Stretch`, `crates/app/src/render/target.rs`) and
  `masks.targets` (`MaskTargets`). What was drawn in them is gone too;
  each is drawn again in the frame that uses it.
- `Macroquad`, the backend (`crates/app/src/backend.rs`), keeps the loading
  card's picture as `card_picture: Option<(String, Option<Texture2D>)>`,
  and a `card_stretch: Stretch`.
- macroquad itself keeps GL objects we never see: its batcher's
  shaders, buffers and its own textures. They live in the bundle's `GL`
  tables (`GL.textures`, `GL.buffers`, `GL.programs`, `GL.shaders`,
  `GL.uniforms`, `GL.vaos`, `GL.framebuffers`, `GL.renderbuffers`), by
  id. Rust holds only the ids.

**The GL state is lost as well, and miniquad doesn't know it.** A
restored context has its state back at the defaults. miniquad 0.4.11
keeps a `GlCache` (`src/graphics/gl/cache.rs`) and skips a call whose
cached value hasn't changed; `commit_frame` clears only its buffer and
texture bindings. Two of its values bite, read from
`src/graphics/gl.rs`:

- **Blending.** `set_blend` returns early when the wanted blend is the
  cached one, and enables `GL_BLEND` only when the cached one was
  `None`. So after a restore a game that draws with macroquad's alpha
  pipelines alone never blends again: the clear pixels of its glyphs and
  sprites are drawn solid.
- **Vertex attributes.** `apply_bindings_from_slice` skips
  `glVertexAttribPointer` and `glEnableVertexAttribArray` when the
  attribute and its buffer are the cached ones, so a frame of one draw
  call would draw nothing. The one vertex array is bound once, in
  `GlContext::new`.

The colour mask, the cull face and the stencil are cached the same way,
but the engine leaves them at GL's defaults. The program, the viewport,
the scissor, the depth test and the front face are set again each pass
or pipeline.

The render card can't show the lost blending: the material that draws
its masks' marks (`mark_material`, `crates/app/src/render/masks.rs`) has
no blend, so it sets the cache to `None` each frame and the next blended
draw enables it again. A frame stretched to a fraction heals the same
way, by its opaque material. So a page that draws neither is checked
too.

`crates/cli/web/README.md` says the vendored files stay as vendored. So
the web part is a plugin of the engine's own, like `storage.js` and
`gamepad.js`. In `register_plugin(importObject)` it wraps the bundle's
`gl*` imports to record what it needs, and on a restore it makes every
object again under the same id. The Rust part is a backend-neutral
"forget every texture" path. The macroquad research (3034, PR #532)
writes in its ADR-0136 §15 that the wgpu backend makes textures and
pipelines again after a surface is lost. That backend can call the same
path when wgpu reports a lost surface or device.

Tests read pixels: the canvas after a loss and a restore must equal the
canvas before it. The render card (ticket 2392, ADR-0052 §6) draws every
kind of thing a frame draws, and on the web it keeps showing the card
after `shuyi-capture: done` (`crates/app/examples/render_card.rs`). CI's
`web-render` job (ticket 2019) already builds it for the browser and
runs `tools/web-check/check.py capture` on it. Chromium's
`WEBGL_lose_context` extension (`loseContext()`, `restoreContext()`)
makes a real loss and restore on demand, under SwiftShader as on a GPU.

**From 2222 (done):** an atlas's pages are painted pictures of the
frame (ADR-0157, `shuyi_ui::frame::atlas`), uploaded with the other
painted pictures (`PaintedTextures`, `crates/app/src/painted.rs`): the
forget path drops them with those, and they are uploaded again from the
frame's pixels on the next frame. Nothing to pack again.

**From 2337 (done):** its blend materials (`crates/app/src/render/masks.rs`:
added and multiplied, and masked in each blend) are programs like
macroquad's own, so the plugin replays them with the rest, and the render
card's blended items are part of the canvas check.

**Either order with 3507:** if 3507 is done, `check.py lose` takes
`--browser` as the other modes do, and the `web-browsers` job runs
`lose` on the render card's page and fails its copy without the plugin,
as `web-render` does; if not, nothing to do (3507 makes every
`check.py` mode take `--browser` and runs them in `web-browsers`).

Amended 2026-12-22 (audit): the plugin replays the GL state miniquad's
cache would skip, and CI loses the context of a page without masks too.

## Nick input

None.

## Scope

**In:**
- `Renderer::forget_textures(&mut self)` in `crates/app/src/render.rs`:
  drops every texture `Renderer` owns, keeps every source, and lets the
  next frame make each texture again as it is drawn. It covers the font
  atlas (its PNG is kept now), `images`, `recoloured`, `painted`, the
  targets of `stretch`, `half` and `masks`, and the backend's
  `card_picture` and `card_stretch`. The materials stay: the plugin
  replays their programs.
- `ImageTextures::forget_all` and `PaintedTextures::forget_all`. After
  `forget_all`, `ImageTextures::texture` makes a texture from its kept
  source first, and goes to `read` only for an image it never had. That
  way a picture saved under `--watch` comes back as saved, not as first
  read.
- `crates/cli/web/gpu-context.js`, a miniquad plugin of the engine's own:
  - It listens for `webglcontextlost` on `#glcanvas`, calls
    `preventDefault`, and marks the context lost.
  - It records, by id, what each GL object needs to be made again:
    - each shader's type and source;
    - each program's shaders, attribute bindings and the uniform names
      looked up;
    - each buffer's target, size and usage;
    - each texture's target, size, format and parameters;
    - each vertex array, framebuffer and renderbuffer's setup.
  - It keeps the pixels of a texture only when its last full upload was
    4,096 bytes or less (macroquad's own small textures, such as its
    white one). `forget_textures` makes the rest again from their
    sources.
  - It records the state miniquad's cache would not set again: blending
    (on or off, its functions and equations), the bound vertex array and
    each vertex attribute's pointer, buffer, divisor and whether it is
    enabled; and the last value of the colour mask, the cull face and the
    stencil calls, which cost a line each.
  - On `webglcontextrestored` it makes every recorded object again in
    the bundle's `GL` tables under the same ids, looks up the uniform
    locations again, and then sets the recorded state. Then it marks the
    context restored.
- The Rust side of the plugin in `shuyi-app`, for `wasm32` only. It
  follows the shape of `gamepad.js`'s Rust side: one import that says
  whether the context is lost, and whether it came back since the last
  call. While the context is lost the backend skips drawing (WebGL calls
  on a lost context do nothing, but no texture is made). On the frame it
  comes back, the backend calls `forget_textures` before it draws.
- The shell ships the plugin: a row in `SHELL` and `SHELL_NOTICES`
  (`Origin::Engine`) in `crates/cli/src/web.rs`, its `<script>` in
  `crates/cli/web/index.html` after `mq_js_bundle.js`, and the file in
  the list in `crates/cli/src/export/tests.rs`.
- `check.py lose <dir>`, a mode in `tools/web-check/check.py`. It waits
  for `shuyi-capture: done` and saves the canvas. Then it calls
  `loseContext()`, waits for the plugin's console line
  `shuyi-gpu: context lost`, calls `restoreContext()`, waits for
  `shuyi-gpu: context restored` and some frames, and saves the canvas
  again. It fails on a console or page error, on a missing line, or
  unless the two canvases are equal pixel for pixel.
- A step in CI's `web-render` job that runs `lose` on the render card's
  page and on Hello, Grid's capture page, both of which it already
  builds. Hello, Grid's is the proof of the blending: it draws at a whole
  scale (`ScaleMode::Integer`, the default) and with no masks.
- A copy of the render card's page without the plugin's `<script>`,
  which `lose` must fail, as the job already does for a copy of Hello,
  Grid's page without `var register_plugin;`.
- Docs: `crates/cli/web/README.md` names the file and says what it
  records and why. A short ADR (the `write-adr` skill) records the
  pattern: an engine plugin that wraps the vendored bundle's imports
  instead of editing the bundle.
- No public API changes: `forget_textures` and `forget_all` are
  `pub(crate)`. The new mode and the new shell file add nothing a game
  calls.

**Out (do not do):**
- Editing `mq_js_bundle.js` or `sapp_jsutils.js`: they stay as vendored.
- A loss on the desktop under miniquad. miniquad reports no lost GL
  context there, and a Windows driver reset is rare. Android and iOS
  have no backend yet.
- wgpu's lost surface and lost device. ADR-0136 §15 (PR #532) asks that
  of the wgpu backend, and this ticket only gives it `forget_textures`.
- Saving or reloading the page on a loss. The game keeps running,
  because the simulation never touches the GPU.
- Freeing textures under memory pressure (ADR-0128 §7 keeps them for the
  run).

**Estimated size:** about 1,350 lines (code 800, tests 400, docs 150).

**Split:** past 1,000 lines, split off steps 5–6 (the plugin's replay of
macroquad's own objects and state) into a new ticket. This PR then ships the
forget path, the plugin's loss and restore events, a skipped draw while
lost, and a console line on restore. The canvas check of the acceptance
moves to the new ticket.

**Either order with 3452:** if 3452 is done, the new plugin's
provides, version and load-order tests are one row in `web.rs`'s plugin
table. If not, write them as the existing plugins' are, and 3452 turns
them into a row.

**From 4620 (done):** an upload may be only the rectangle written since the
texture's revision. Clearing the entries is enough: a picture with no
entry is uploaded whole. `PaintedTextures::start_frame` clears them already
when a buffer of another shape is drawn: let it call `forget_all`.

**From 4185 (done):** `ImageTextures` holds the recoloured copies too, and
remembers the last texture it gave (`last`): its `forget_all` clears both,
as `replace` does for one image.

## Implementation steps

1. In `render.rs`, keep the atlas PNG in `Renderer` (a `Cow<'static,
   [u8]>` or the decoded `Image`). Let `remake`'s `Remake::Font` branch
   replace it too, so a font saved under `--watch` is the one rebuilt.
2. Add `ImageTextures::forget_all`. It clears `textures` and keeps
   `sources` and `undecodable`, and `texture` reads `sources` before
   `read`. Add `PaintedTextures::forget_all`, which clears `textures`
   (the next `texture` call finds no entry, so it is stale and made).
   Keep the test builds' upload counters counting.
3. Add `Renderer::forget_textures`. It remakes the atlas texture from
   the kept PNG, calls both `forget_all`s, clears `recoloured`, drops the
   targets of `stretch`, `half` and `masks` (a method each in
   `render/target.rs`, the one file that may name a render target), and
   leaves `warned`, `warned_images` and `remade` alone. In `backend.rs`,
   a `forget_textures` on the backend calls it, drops `card_stretch`'s
   target and clears the texture in `card_picture`, so the next frame
   decodes the card again.
4. Write `gpu-context.js`'s loss and restore listeners, its console
   lines (`shuyi-gpu: context lost`, `shuyi-gpu: context restored`), and
   the import Rust polls. Add the `wasm32` Rust side and call it once a
   frame in the backend's draw.
5. In `register_plugin`, wrap the bundle's `importObject.env` entries
   that make or set up objects: `glCreateShader`, `glShaderSource`,
   `glCreateProgram`, `glAttachShader`, `glBindAttribLocation`,
   `glLinkProgram`, `glGetUniformLocation`, `glGenBuffers`,
   `glBufferData`, `glGenTextures`, `glTexImage2D`, `glTexSubImage2D`,
   `glTexParameteri`, `glGenVertexArrays`, `glGenFramebuffers`,
   `glFramebufferTexture2D`, `glGenRenderbuffers`,
   `glRenderbufferStorage`, and each matching `glDelete*`. Wrap the state
   calls the Scope names too, those the bundle has: `glEnable`,
   `glDisable`, `glBlendFunc`, `glBlendFuncSeparate`,
   `glBlendEquationSeparate`, `glBindVertexArray`,
   `glVertexAttribPointer`, `glVertexAttribDivisor`,
   `glEnableVertexAttribArray`, `glDisableVertexAttribArray`,
   `glColorMask`, `glCullFace` and the stencil calls. Confirm first
   that a plugin's `register_plugin` runs after the bundle has filled
   `env`. If it runs before, wrap the functions at the first frame
   instead, and say so in the README.
6. Write the replay. For each recorded object, in dependency order
   (shaders, programs and their uniforms, buffers, textures with kept
   pixels, vertex arrays, renderbuffers, framebuffers), make it with
   `gl` and store it under its old id in the `GL` table. Read the
   bundle's `glGetUniformLocation` and `GL.programInfos` to see how
   uniform ids map, and rebuild that map. Last, set the recorded state:
   the vertex array, its attributes with their buffers, then blending and
   the rest. Write in the file why: miniquad's `GlCache` skips a call
   whose value it thinks is set. The restored context is the
   same `gl` object, so `gl` itself is not replaced.
7. Ship the file (`web.rs`, `index.html`, `export/tests.rs`).
8. Add the `lose` mode and the CI steps (the two pages, and the render
   card's copy without the plugin). Run it once on Hello, Grid's page
   with the state replay left out: it must fail. Say in the completion
   notes what it showed.
9. Write the README section and the ADR.

## Acceptance criteria

- [ ] `PaintedTextures`: after `forget_all`, a frame that draws a picture
      whose revision hasn't moved uploads it once, and the next frame
      uploads nothing.
- [ ] `ImageTextures`: after `forget_all`, each image drawn is made again
      from its kept source without calling `read`. An undecodable image
      stays given up. An image replaced under `--watch` comes back with
      the replaced bytes.
- [ ] `Renderer::forget_textures` drops and remakes the atlas texture
      from the kept PNG, and after a `--watch` font save it remakes the
      new one.
- [ ] `check.py lose` on the render card's web page passes: the canvas
      after a loss and a restore equals the canvas before it, pixel for
      pixel, with no console or page error.
- [ ] `check.py lose` passes the same way on Hello, Grid's capture page,
      at a whole scale, in the `web-render` job. With the plugin's state
      replay left out it fails there (tried once by hand, written in the
      completion notes).
- [ ] `check.py lose` fails on the copy of the page without the plugin,
      and names why.
- [ ] While the context is lost the game keeps stepping. No Rust panic
      and no console error is logged.
- [ ] `mq_js_bundle.js` and `sapp_jsutils.js` are unchanged
      (`git diff --stat` shows neither).
- [ ] The `web-render` job runs the new steps and uploads their canvases.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `forget_all` on both caches with the existing fake textures
  (`Fake` in `painted.rs`, the byte vectors in `image_textures.rs`):
  upload counts before and after, sources used rather than `read`, and
  `undecodable` kept.
- Unit: `render.rs` has no tests today, and `Renderer` uploads through
  macroquad, so it can't be built without a window. Split what
  `forget_textures` decides (what is dropped, what is kept, the atlas
  bytes after a `--watch` save) into a function over the caches' generic
  `T`, and test that.
- Integration: `check.py lose` on the render card and on Hello, Grid in
  CI, and the copy without the plugin that must fail.
- Snapshot: none. The canvas comparison is the check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

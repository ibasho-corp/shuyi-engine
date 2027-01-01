---
id: "3104"
title: "The GPU 3D painter, shuyi-app-3d, over shuyi-gpu: depth, textures, skinning, lights, a shadow map and the named effects, down to GL 3.3 and WebGL 2"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3103", "3326", "3330", "3003", "2018"]
nick_input: none
completed:
---

# 3104 — The GPU 3D painter, `shuyi-app-3d`

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.6): 3D up to a first small 3D game on the website's Examples page (3169) is in this release. What it waits for in the new renderer (3326 and 3330) is in 0.3.0.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0011](../../docs/adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)
§5 and §7. The software rasterizer (3103) is the reference and the
picture for `frame-png`. A game in a window needs a GPU painter: depth,
textures, skinning, lights, a shadow map, and the named effects that
make HD-2D look like a model under a lens.

It lives in its own crate, `shuyi-app-3d` (`crates/app-3d`), the winit
backend's part for 3D, and it is written over `shuyi-gpu`, our renderer
over wgpu.

**Why not miniquad.** ADR-0011 §5 chose miniquad because wgpu needs
`wasm-bindgen` on the web. Nick has since decided that macroquad and
miniquad leave the engine (2026-10-19), and
[ADR-0136](../../docs/adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md)
§13 takes `wasm-bindgen`. Its §6 allows a miniquad painter first and a
port later. That would write each shader in GLSL and again in WGSL, and
test each look twice. So this ticket is written once, over `shuyi-gpu`.

**What it costs.** The painter waits for the winit backend on the desktop
(3326) and the web (3330, after 3327). Nick has parked all three. So whoever
unparks 3D asks him about that chain too, and tells him the other way:
the miniquad painter of ADR-0011 §5, then a port. 3D shows in a window
before either, painted by the software raster (**Out**, below).

It builds on 3103 (the 3D view, the module layer hook, the painter
registry), 3326 (`shuyi-app`'s winit backend, which paints through
`shuyi-gpu`), 3330 (its web build) and 2018 (the capture mode and the
`render` CI job that compare a window with the raster). 3017 (parked:
target capabilities) gives a profile the `three_d` field that records what
the web can run. This ticket doesn't wait for it.

`shuyi-app` is a default crate, and 2003's `check-modules` fails when a
default crate depends on a module (ADR-0009 §4). So the painter is a
crate of its own that depends on `shuyi-app` and `shuyi-3d`, and
`shuyi-app` gains only a hook that knows no module (ADR-0011 §5). Only
`shuyi-app-3d` touches the GPU for 3D, so it counts as backend code
(`AGENTS.md` rule 5).

**A clip is sampled once, in fixed point.** ADR-0011 §4 samples clips in
floats, in drawing only, and says rules never read a bone. Four tickets
written on 2026-12-20 need the pose in the rules (3158, 3159, 3162 and
3165), so a sampler in this painter would soon have a twin. It goes in
`shuyi-3d`'s pure part instead, in `Fx12`, where the painter and the rules
can both call it. ADR-0011's *Alternatives* leaves room for that.

Amended 2026-12-22 (audit): the painter is written over `shuyi-gpu` alone
and waits for the winit backend, and the clip sampler is in `Fx12` in
`shuyi-3d`, not in `f32` here.

## Nick input

None.

## Scope

**In:**
- **An ADR** (the `write-adr` skill) that amends ADR-0011 §4 (one clip
  sampler, in `Fx12`; rules may read a pose it gives, and hits use 3105's
  shapes unless a game asks for more), ADR-0011 §5 and ADR-0136 §6 (the
  painter is over `shuyi-gpu`, with no miniquad version first).
- **A GPU painter hook in `shuyi-app`'s winit backend**: a `GpuPainter`
  trait and `register_gpu_painter(kind, painter)` for 3103's module layer
  kinds. The painter is a pass at its layer's place in the frame, through
  `shuyi-gpu`'s hidden `raw` module: it is given the device, the queue,
  the frame's command encoder, the target's view and a depth texture
  `Wants` asks for (ADR-0136 §6). It names no module.
- **The crate `shuyi-app-3d`** (`crates/app-3d`), with module metadata,
  a README in ADR-0009 §4's order and a catalog row. It depends on
  `shuyi-app` with its `winit` feature and on `shuyi-3d` with `draw`. The
  `3d` feature of `shuyi` turns on both `shuyi-3d` and `shuyi-app-3d`, so
  a game with it runs on the winit backend.
- **The view's own target.** The 3D view draws into an offscreen target
  with depth, which is then drawn into the frame at the layer's place, so
  2D layers and cells sit over and under it as in `frame-png`.
- **The clip sampler,** in `shuyi-3d`'s pure part: a skeleton, a `Clip3`
  and a time give each joint's local transform and then its matrix, in
  `Fx12`. Keys become `Fx12` by 3102's `fx12_from_f32_bits`; rotations go
  through 3101's `FxQuat` `nlerp` and `renormalize`.
- **The GPU painter**, registered for the `shuyi-3d` module layer
  (3103's `ModulePainter`, in its GPU form through the hook):
  - meshes and textures uploaded once per asset.
    **From 2220 (done):** upload them again on reload, from
    `Module::reloaded`, for the meshes and textures read from a changed
    file (`Hot<T>`, ADR-0071).
  - `Fx12` turned into `f32` here, after the scene is built (ADR-0011
    §3);
  - textures: `FilterMode::Nearest` when the material's `pixel` flag is
    set, linear with mipmaps otherwise;
  - alpha: cutout in the shader; blended draws after opaque ones,
    back to front by their centres;
  - **skinning**: the sampler's joint matrices turned into `f32`, up to
    64 a draw as uniforms, skinned in the vertex shader. A skin with more
    joints (3102 reads up to 256) is drawn in its bind pose, as 3103 draws
    every skin, and counted and listed in `shuyi run`'s `limits` (never
    silently). If games' rigs need more, a follow-up keeps the matrices in
    a texture;
  - **lights**: ambient, one directional, and up to 8 point lights a
    view. More are dropped, counted, and listed in `shuyi run`'s
    `limits` (never silently);
  - **one shadow map** for the directional light that has `shadows`
    set: 2048² on desktop, 1024² on the web, with 2 × 2 filtering.
    3103's `Billboard` gains `casts_shadow: bool` (off by default,
    printed on its snapshot line only when on), and only billboards
    with it on draw into the shadow map (3107's `shadow: Cast` sets
    it; `Blob` leaves it off);
  - **fog** in the main shader.
- **The named effects** of ADR-0011 §7, as a chain of passes over the
  offscreen colour and depth, in a fixed order:
  - `depth_of_field`: blur by depth around a focus distance, or by
    screen height around a band (tilt-shift, the default);
  - `bloom`: bright pass, downsampled blur, added back;
  - `light_shafts`: a radial blur from the sun's screen position,
    masked by depth;
  - `vignette`;
  - `colour_grade`: a 3 × 3 colour matrix with lift, gamma and gain;
  - each pass uses `RGBA8` targets only, so none needs float render
    targets on WebGL 2.
- **One WGSL source per pass.** GL 3.3 and WebGL 2 are the floor, through
  wgpu's GL backend.
- **The web check.** Run every effect in the web build in the browser
  pane, one at a time, and note in the PR what runs and what doesn't.
  **Either order with 3017:** if 3017 is done, set the `web` profile's
  `three_d` from the result, as below; if not, record the result in the
  Completion notes, and 3017 sets it when it lands:
  - if WebGL 2 runs every effect, `web` stays `three_d: Full`;
  - if it drops any, `web` becomes `three_d: Hardware { .. }` with the
    effects that run, and triangle and texture limits set from 3008's
    budgets (or high, with a comment saying why);
  - an effect the web can't run is then a `shuyi check --target web`
    error unless the skin marks it `optional` (3107).
- **Look tests.** Through 2018's capture mode and `render` CI job, as
  3326 runs them on winit (Mesa's lavapipe and llvmpipe): add 3103's
  fixture scene, with shadows and effects off, to its plans or render
  card. Compare it with the raster (2332, with 3103's painter registered) by `raster::compare`, at a plan
  tolerance of at most 2 % of pixels over 24 in any channel. It is
  never the exact gate; the exact gates stay on the software picture
  and on snapshot text (ADR-0011 §5). The same scene with each effect
  on is saved as a CI artefact for a look by eye.
- **The debug view (2320).** If 2320 is done, draw its `Gizmo3`s as a
  line pass, depth-tested unless `on_top`. If it isn't, 2320 does this.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3124 (float targets, a
  game's vertex stage and compute in 3D), 3136 (grading from a lookup
  picture);
- a painter over miniquad;
- the software raster's picture in the window (4101 does it);
- making winit `shuyi-app`'s default backend (3332 does it);
- several clips at once (3110 does it, over this ticket's sampler);
- other backends' painters (the DS's is ADR-0012's);
- more than one shadow-casting light, spot lights, cascades, a sky and
  more fog: 3117;
- colour grading from a lookup image;
- ray-traced and path-traced light (2911 researches it);
- screen-space reflections (3135), ambient occlusion (3128),
  anti-aliasing, tonemapping and other effects not in ADR-0011 §7 (3121);
- the diorama skin (3107);
- a CI job of its own for 3D: the look test runs in 2018's `render`
  job.

## Implementation steps

1. Write the ADR. Add the hook to `shuyi-app` and the crate
   `shuyi-app-3d`, with its metadata, README and catalog row (the row in
   `docs/modules.md` says "over miniquad" today).
2. Draw an untextured mesh into an offscreen target and composite it
   into the frame. Confirm it on the GL backend, on the desktop and in the
   web build.
3. Add textures, the `pixel` flag, alpha, and per-vertex lighting.
4. Write the clip sampler, with a test that samples 3102's arm clip at
   three times and checks the joint matrices against hand-worked values.
   Then add skinning. Measure how far the tip of a 10-joint chain lands
   from the same clip sampled in `f64`, and write the number in the ADR. If
   the step shows as jitter in a picture, the painter keeps an `f32` path
   for drawing and the `Fx12` sampler is for the rules; the ADR says which.
5. Add the shadow map, then fog.
6. Add the effect passes, one at a time, each checked on desktop and in
   the web build.
7. Add the fixture scene and its tolerance to 2018's `render` job.
   Record the web's effects (in its profile, if 3017 is done).

## Acceptance criteria

- [ ] `check-modules` passes with no exception added: `cargo tree -p
      shuyi-app` shows no `shuyi-3d` and no `shuyi-app-3d`.
- [ ] A game without the `3d` feature builds exactly as before.
- [ ] `shuyi-app-3d` names neither macroquad nor miniquad.
- [ ] The arm clip's sampled pose is a golden row, equal on native and
      wasm32, and the ADR gives the measured error of the 10-joint chain.
- [ ] The look test passes within the tolerance in 2018's `render` job.
- [ ] The web build passes and draws the fixture scene in the browser
      pane, and the PR notes each effect's result on WebGL 2.
- [ ] What ran on WebGL 2 is recorded: with 3017 done, in the `web`
      profile's `three_d` (and if it drops an effect, `shuyi check
      --target web` fails on a fixture skin that needs that effect);
      without it, in the Completion notes.
- [ ] Too many point lights, and a skin of more than 64 joints, are
      counted in `limits`, never dropped silently (tests).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Fx12` to `f32`; clip sampling; the light and joint limits.
- Integration: the look test in 2018's `render` job, on lavapipe and on
  llvmpipe's GL.
- Manual: each effect on desktop and on WebGL 2, noted in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

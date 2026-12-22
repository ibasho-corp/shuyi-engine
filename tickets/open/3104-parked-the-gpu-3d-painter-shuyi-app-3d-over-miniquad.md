---
id: "3104"
title: "The GPU 3D painter, shuyi-app-3d, over miniquad: depth, textures, skinning, lights, a shadow map and the named effects, on GL 3.3 and WebGL 2"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3103", "3003", "2018"]
nick_input: none
completed:
---

# 3104 — The GPU 3D painter, `shuyi-app-3d`

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0011](../../docs/adr/0011-3d-fixed-point-space-a-3d-view-in-the-frame-and-hd-2d-as-a-skin.md)
§5 and §7. The software rasterizer (3103) is the reference and the
picture for `frame-png`. A game in a window needs a GPU painter: depth,
textures, skinning, lights, a shadow map, and the named effects that
make HD-2D look like a model under a lens.

It lives in its own crate, `shuyi-app-3d` (`crates/app-3d`), the
macroquad backend's part for 3D (3003), over **miniquad**, the layer under macroquad. miniquad runs on
the web through macroquad's own loader, with no `wasm-bindgen` (game
ADR-0034). wgpu was set aside for that reason (ADR-0011,
*Alternatives*).

**miniquad:** version 0.4.11, MIT OR Apache-2.0, checked on crates.io
on 2026-10-17. It is already in the build under macroquad. Check that
the version macroquad pins is the one used, so there is only one copy.

It builds on 3103 (the 3D view, the module layer hook, the painter
registry), 3003 (`shuyi-app` as the macroquad backend of
`shuyi-platform`) and 2018 (the capture mode and the `render` CI job
that compare a window with the raster). 3017 (parked: target
capabilities) gives a profile the `three_d` field that records what the
web can run. This ticket doesn't wait for it.

`shuyi-app` is a default crate, and 2003's `check-modules` fails when a
default crate depends on a module (ADR-0009 §4). So the painter is a
crate of its own that depends on `shuyi-app` and `shuyi-3d`, and
`shuyi-app` gains only a hook that knows no module (ADR-0011 §5). Only
`shuyi-app-3d` touches the GPU for 3D, so it counts as backend code
(`AGENTS.md` rule 5).

macroquad and miniquad are to be replaced by winit and our own
renderer over wgpu, `shuyi-gpu` (Nick, 2026-10-19; research 3034, done,
ADR-0136; built by 3325–3333). **Either order with 3332:** if 3332 is
done, write this painter over `shuyi-gpu` as ADR-0136 §6 says (a pass
through its hidden `raw` module, with a depth texture `Wants` asks
for), its look test in the `render` job on winit; if not, write it over
miniquad as below (3332 moves it to `shuyi-gpu` before the switch).

## Nick input

None.

## Scope

**In:**
- **A GPU painter hook in `shuyi-app`**: a `GpuPainter` trait and
  `register_gpu_painter(kind, painter)` for 3103's module layer kinds.
  The painter is called at its layer's place with the GL context. It
  names no module.
- **The crate `shuyi-app-3d`** (`crates/app-3d`), with module metadata,
  a README in ADR-0009 §4's order and a catalog row. It depends on
  `shuyi-app` and on `shuyi-3d` with `draw`. The `3d` feature of `shuyi`
  turns on both `shuyi-3d` and `shuyi-app-3d`.
- **Access to miniquad** through macroquad's internal GL context
  (`get_internal_gl`), flushing macroquad's own batch before and after.
  The 3D view draws into an offscreen target with depth, which is then
  drawn into the frame at the layer's place, so 2D layers and cells sit
  over and under it as in `frame-png`.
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
  - **skinning**: each clip sampled on the CPU in `f32` at the pose's
    time, up to 64 joint matrices a draw as uniforms, skinned in the
    vertex shader. A skin with more joints (3102 reads up to 256) is
    drawn in its bind pose, as 3103 draws every skin, and counted and
    listed in `shuyi run`'s `limits` (never silently). If games' rigs
    need more, a follow-up keeps the matrices in a texture;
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
- **GL 3.3 and WebGL 2.** One shader source per pass with a `#version`
  line chosen from the backend miniquad reports. Check that miniquad
  0.4.11 can ask for GL 3.3 core and WebGL 2. If it can't, record what
  it gives, and which features that loses, in the Completion notes.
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
- **Look tests.** Through 2018's capture mode and `render` CI job (Xvfb,
  Mesa's llvmpipe): add 3103's fixture scene, with shadows and effects
  off, to its plans or render card. Compare it with the raster (2332,
  with 3103's painter registered) by `raster::compare`, at a plan
  tolerance of at most 2 % of pixels over 24 in any channel. It is
  never the exact gate; the exact gates stay on the software picture
  and on snapshot text (ADR-0011 §5). The same scene with each effect
  on is saved as a CI artefact for a look by eye.
- **The debug view (2320).** If 2320 is done, draw its `Gizmo3`s as a
  line pass, depth-tested unless `on_top`. If it isn't, 2320 does this.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3124 (the 3D painter on
  wgpu: float targets, a vertex stage, compute), 3136 (grading from a
  lookup picture);
- other backends' painters (the DS's is ADR-0012's);
- more than one shadow-casting light, spot lights, cascades, a sky and
  more fog: 3117;
- colour grading from a lookup image;
- ray-traced and path-traced light (2911 researches it);
- screen-space reflections, ambient occlusion, anti-aliasing,
  tonemapping and other effects not in ADR-0011 §7: 3121;
- the diorama skin (3107);
- a CI job of its own for 3D: the look test runs in 2018's `render`
  job.

## Implementation steps

1. Add the hook to `shuyi-app` and the crate `shuyi-app-3d`, with its
   metadata, README and catalog row.
2. Draw an untextured mesh into an offscreen target and composite it
   into the frame. Confirm the GL version on desktop and in the web
   build.
3. Add textures, the `pixel` flag, alpha, and per-vertex lighting.
4. Add skinning, with a test that samples 3102's arm clip at three times
   and checks the joint matrices against hand-worked values.
5. Add the shadow map, then fog.
6. Add the effect passes, one at a time, each checked on desktop and in
   the web build.
7. Add the fixture scene and its tolerance to 2018's `render` job.
   Record the web's effects (in its profile, if 3017 is done).

## Acceptance criteria

- [ ] `check-modules` passes with no exception added: `cargo tree -p
      shuyi-app` shows no `shuyi-3d` and no `shuyi-app-3d`.
- [ ] A game without the `3d` feature builds exactly as before.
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
- Integration: the look test in 2018's `render` job, under llvmpipe.
- Manual: each effect on desktop and on WebGL 2, noted in the PR.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

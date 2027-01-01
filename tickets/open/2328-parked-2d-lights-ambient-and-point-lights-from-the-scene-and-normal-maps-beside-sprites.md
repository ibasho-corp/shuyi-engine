---
id: "2328"
title: "2D lights: ambient light, point lights from the scene, and normal maps beside sprites, on today's renderer"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1120", "2229", "3237"]
nick_input: none
completed:
---

# 2328 — 2D lights and normal maps

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): 2D lights are in this release for its demo (3625), after the new renderer (3325 to 3333). If macroquad is gone (3333) when this starts, write the light material on `shuyi-gpu` only, in WGSL, against the same CPU reference, and drop what is written here for macroquad.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): visual effects moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6. Godot
has `PointLight2D`, `DirectionalLight2D` and normal maps on 2D sprites
(`CanvasTexture`); Bevy has no 2D lights of its own. A torch in a
cave, a lamp-lit town at night, a sprite that looks round because it is
lit from the side: 2D games use these often, and Shuyi has nothing.

Graphics are a skin (ADR-0002 §4). Logic says where the torch is; the
skin says how much light it gives. Lights are plain data in the frame,
on 1120's world layers. A light never changes the simulation: a game
that needs "can the guard see me" writes that as rules (as 2713 does
for RTS fog).

This runs on today's macroquad renderer, with what 3237 builds there:
materials in `shuyi-app`, uniform arrays, a CPU reference in the raster
and capture plans that compare the two in CI. A lit sprite is drawn with
a material whose second texture is its normal map; `shuyi-app` already
draws one that reads an extra texture and uniforms, the masked sprite's
(`crates/app/src/render/masks.rs`). ADR-0136 §8 plans the lights on the
wgpu renderer (`shuyi-gpu`), which no window uses before 3326, and 3326
is parked. The port to it is a WGSL shader checked against the same CPU
reference (*Scope*).

Amended 2026-12-22 (audit): the lights are built on 3237's macroquad
materials instead of the wgpu renderer, whose window is parked.

## Nick input

None.

## Scope

**In:**
- **The frame:** a world layer (1120) gains `lit: bool`, `ambient: (role,
  level: u8)`, and `lights: Vec<Light>`. A `Light` is a position in
  world pixels, a radius, a colour role, an intensity (0–255), and an
  optional `flicker { seed, amount }`, computed from the seed and the
  frame's time (as particles are, 2103), so a picture of any moment is
  the same. UI and glyph layers are never lit. Snapshot lines list the
  lights.
- **Normal maps:** an image's import settings (2229) may name a normal
  map image beside it, in a `lit` section: `hero.png.meta` holding
  `(lit: (normal: "hero_n.png"))`, a type implementing
  `ImportSettings`, registered in `Formats::register_standard`. It is
  checked to be the same size.
  A sprite without one is lit as if it faced the viewer.
- **The light:** per pixel on lit layers: ambient plus each light,
  Lambert with the normal map, falloff to zero at the radius. Up to 16
  lights per layer; more is an error in the check, naming the layer. An
  optional `bands: u8` steps the light into bands for a pixel-art look.
- **`shuyi-app`:** a GLSL 100 light material in `crates/app/src/render/`,
  made the first time a lit item needs it, as `masks.rs` makes its own
  (`load_material`). The lights are uniform arrays, and the shader's loop
  runs to a constant 16 and stops at the count.
  - **Flush before a new normal map.** macroquad 0.4.16 keeps a
    material's extra texture on the pipeline and reads it when the queued
    draws are flushed (`QuadGl::set_texture` and `draw`,
    `src/quad_gl.rs`); only uniforms are copied into each draw call. So
    two sprites with different normal maps in one flush would both get
    the last one. Set the pass's camera again before changing the
    texture, as `masks.rs` does for its mask (`pass.set()`), and don't
    when the map is the same. Each such flush starts a draw call; the PR
    says how many the night room takes.
  - **A small GPU.** GLSL ES 1.00 guarantees a fragment shader only 16
    uniform vectors, and 16 lights of two `vec4` each need 32. Where the
    driver refuses the material, it is logged once and lit layers are
    drawn unlit. It never panics.
- **`frame-png`:** a CPU reference of the same lighting, in integers, in
  the raster. 3237's capture plans compare the window with it within
  their tolerance, in the `render` and `web-render` jobs, with a plan of
  this ticket's own.
- **Either order with 2326** (3237's passes on `shuyi-gpu`): if 2326 is
  done, write the light material in WGSL there too, matched to the same
  CPU reference as 2326's passes are; if not, nothing to do (2326 ports
  it).
- **Targets without shaders:** lit layers are drawn unlit.
  **Either order with 3017:** if 3017 is done, add a `lights` need,
  always optional, and the `shaders: bool` capability it is checked
  against (false on `playdate`, `gba`, `nds` and `dsi`) if 3017 has
  none, so `left_out` lists lit layers drawn unlit; if not, nothing to
  do (3017 adds them, its scope says so).
- **The example:** 1119's tick example's room at night, with a torch
  the dot carries.
- **Either order with 2331** (the render graph on `shuyi-gpu`): if 2331
  is done, the WGSL lighting (the clause with 2326) is a node of its
  `RenderGraph`, with the lit layers and normal maps as its named
  inputs, turned on in `render.ron`; if not, nothing to do (2331 moves it
  into a node). The macroquad material is no node.
- **Either order with 2369** (the light cycle, parked): if 2369 is
  done, a lit world layer takes 2369's `look.blend` too, and when it
  is `Some` the mixed light (`Light::mix`) is the layer's ambient in
  place of `ambient`, so point lights show at night; if not, nothing
  to do (2369 adds it, its clause says so).
- **An ADR** (the `write-adr` skill): how a frame carries lights, the
  light's rule, and that it amends ADR-0136 §8's line on 2D lights: they
  land on macroquad first.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 4137 (shadows and
  occluders, directional and spot lights, emissive maps);
- shadows and occluders (a follow-up if a game asks; traced 2D light
  with soft shadows and bounces: 2911 researches it);
- the light cycle that blends lights over a day (2369; the clause
  with 2369 above says how its blend becomes the ambient);
- lights that change the simulation;
- 3D lights (3103, 3104);
- emissive maps (a follow-up if a game asks).

## Implementation steps

1. Read 3237 as it landed, `crates/app/src/render/masks.rs`, 1120's
   world layers, 2229's import settings, and macroquad 0.4.16's
   `src/material.rs` and `src/quad_gl.rs` (`draw`, `geometry`,
   `set_texture`).
2. Write the ADR.
3. Add lights to the frame, with snapshot lines and the checks.
4. Register the `lit` section (2229) and load normal maps through it.
5. Write the CPU reference, with unit tests.
6. Write the light material and its flushes, and the capture plan.
7. Add the example.
8. Run the gates.

## Acceptance criteria

- [ ] A light straight above a sprite with a flat normal map lights it
      fully; with the normal facing away, not at all (CPU tests).
- [ ] The desktop and web builds draw the night room within 3237's
      tolerance of the CPU reference, in the `render` and `web-render`
      jobs.
- [ ] Two sprites side by side with different normal maps, one frame, are
      each lit by their own map in those jobs.
- [ ] With the light material refused, the frame draws unlit and the log
      says so once (a unit test of the pure choice).
- [ ] The example's night room is reviewed with `frame-png`, and its
      replay hash is the same with lights on and off.
- [ ] A normal map of the wrong size fails with the file named.
- [ ] A frame with no lit layer draws the same pixels as before.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: falloff; ambient only; bands; flicker from seed and time.
- Property: brightness never rises with distance from a light.
- Snapshot / integration: the night room and the two normal maps, in
  `frame-png` and in the window through the capture plan.

## Completion notes

*(Filled in by the session that completes the ticket.)*

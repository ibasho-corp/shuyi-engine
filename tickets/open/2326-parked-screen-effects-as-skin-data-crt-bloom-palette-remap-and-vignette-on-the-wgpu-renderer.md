---
id: "2326"
title: "3237's screen effects on shuyi-gpu: the CRT, bloom, palette remap and vignette passes in WGSL, matched to the raster"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3237", "3325"]
nick_input: none
completed:
---

# 2326 — 3237's screen effects on shuyi-gpu

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): the rest of the 2D effects is in this release, built on the new renderer.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): visual effects moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6. Godot
has canvas shaders, `BackBufferCopy` and glow for 2D; Bevy has bloom on
2D cameras and post-processing through its render graph.

3237 gives a game its screen effects on today's macroquad backend: the
`EffectChain` asset (`effects.ron`), the frame's `effects` field, the
CPU reference of each pass in the raster, the player's `screen_effects`
setting and the example chain. This ticket is the port of those passes to
the renderer that replaces macroquad's, `shuyi-gpu` (3325,
[ADR-0136](../../docs/adr/0136-replacing-macroquad-winit-wgpu-and-wasm-bindgen.md)
§8): a full-screen quad drawn from one target into the next with the
effect's WGSL fragment shader. It designs nothing a game or a skin sees.

No window draws through `shuyi-gpu` before 3326, which is parked. The
passes don't need one: 3325 has `Gpu::headless`, targets and read-back,
and runs its pixel tests on lavapipe in CI's `render` job.

Amended 2026-12-22 (audit): cut to the wgpu half of 3237, which is now a
blocker, and tested headless instead of through the parked winit window.

## Nick input

None.

## Scope

**In:**
- **The passes in `crates/gpu`**, plain types of its own, as the crate
  names no `shuyi-*` crate (3325): one per kind of 3237's `EffectChain`
  (`Crt`, `Bloom`, `Remap`, `Vignette`), each with its numbers and its
  amount. Each is a WGSL fragment shader from the same rule as its raster
  reference and 3237's GLSL.
- **The chain:** passes run in order over a target, ping-ponging two
  render targets. `Bloom`, `Remap` and `Vignette` run at the frame's
  logical size; `Crt` runs last, at the size of the target it is drawn
  into. An empty chain makes no target.
- **GPU against CPU:** a test paints 3237's test frame of each pass with
  the raster, runs the pass on it through `Gpu::headless`, reads the
  target back, and compares it with the raster's own reference by
  `raster::compare`, within 3237's `Tolerance`. `shuyi-ui` is a
  dev-dependency for it, which the layers leave free
  (`crates/xtask/src/layers.rs`). It joins 3325's pixel tests in the
  `render` job. The raster draws only `Crt`'s scanlines, so `Crt` is
  compared with no curvature and no mask.
- **Either order with 3326** (the winit window, parked): if 3326 is done,
  its `paint.rs` runs a frame's `effects` through these passes, by the
  same drop rules as 3237's (`optional`, `flashing`, `screen_effects`),
  and the `render` job's winit run takes 3237's capture plans; if not,
  nothing to do (3326 does both).
- **Either order with 2328** (2D lights): if 2328 is done, write its light
  material in WGSL here too, matched to its CPU reference the same way;
  if not, nothing to do (2328 writes it).
- **Either order with 2331** (the render graph): if 2331 is done, each
  pass of the chain is a node of its `RenderGraph`, which `render.ron`
  turns on or off, while `effects.ron` keeps the passes' numbers and the
  frame's `effects` their amounts; if not, nothing to do here (2331 moves
  the chain's passes into nodes when it lands).
- **Either order with 3017** (target capabilities): nothing to do in
  either case. 3237, a blocker, settles the `shaders` capability and the
  `screen_passes` need with it.

**Out (do not do):**
- the `EffectChain` asset, the frame's field, the raster's references,
  the setting, its row and the example chain (3237 does them);
- the palette-swap material on `shuyi-gpu`, and a game's own shaders and
  sprite materials (2327 does them);
- 3D effects (3103, 3104, 3107);
- effects on targets without shaders (the Playdate, the GBA, the DS).

**Estimated size:** about 900 lines (code 500, tests 300, docs 100), with
2328's light material about 250 more.

**Split:** past 1,000 lines, split off the light material into a new
ticket.

## Implementation steps

1. Read ADR-0136 §8, 3325's `Gpu`, `Frame`, `Pass` and pixel tests, and
   3237 as it landed (`crates/assets/src/effects.rs`, the raster's
   references, the GLSL passes, the capture plans' tolerance).
2. Write the pass types and the four WGSL shaders.
3. Write the chain: the two targets, the sizes, `Crt` last.
4. Write the GPU-against-CPU test and add it to the `render` job.
5. Do the either-order parts that apply.
6. Update `crates/gpu`'s README, and run the gates.

## Acceptance criteria

- [ ] Each pass's GPU output matches its raster reference within 3237's
      tolerance, at amounts 0, 128 and 255, on lavapipe in the `render`
      job (`Crt` with no curvature and no mask).
- [ ] A chain of all four passes matches the raster's chain.
- [ ] A frame with an empty chain reads back the same bytes as before.
- [ ] `shuyi-gpu` still depends on no `shuyi-*` crate but for its tests,
      and its public API names no wgpu type (`cargo xtask check-layers`,
      `cargo xtask api`).
- [ ] The passes build for `wasm32-unknown-unknown`.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the chain's order and target sizes, and each pass's numbers
  packed into its uniforms, with no GPU.
- Pixel: each pass and the whole chain against the raster, on a software
  adapter, in the `render` job.

## Completion notes

*(Filled in by the session that completes the ticket.)*

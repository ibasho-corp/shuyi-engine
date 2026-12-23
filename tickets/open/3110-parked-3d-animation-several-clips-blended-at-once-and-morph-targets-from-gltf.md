---
id: "3110"
title: "3D animation: several clips at once with weights and smooth blends, and morph targets read from glTF"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3102", "3103", "3104"]
nick_input: none
completed:
---

# 3110 — 3D animation: blending and morph targets

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): 3D moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): every feature
on Bevy's homepage. Its animation: skeletal rigs, "multiple animations
can play at once with smooth blending", blend shapes (morph targets),
and import from glTF.

3102 reads meshes, skeletons and clips from glTF and leaves out morph
targets. 3104 skins meshes on the GPU from one clip at a time (the 3D
view's `MeshDraw.pose`, 3103). 3103's software rasterizer draws skinned
meshes in their bind pose. What is missing is playing more than one
clip on a skeleton at once, and morph targets.

Blending is in fixed point, so the rules may read a blended pose. ADR-0011
§4 kept clips in floats and out of the rules, and 3104's ADR changes that:
it puts the clip sampler in `shuyi-3d`'s pure part, in `Fx12`. The mix goes
beside it. Inverse kinematics in the rules, root motion, ragdolls and
simulated cloth (tickets of 2026-12-20) then all start from this one pose,
instead of each writing a sampler or feeding floats to the rules. What the
rules hit stays the simulation's own shapes unless a game asks for more.

Amended 2026-12-22 (audit): the mix is in `Fx12` in `shuyi-3d`'s pure part,
over 3104's sampler, not in `f32` in the painter.

## Nick input

None.

## Scope

**In:**
- **Blending:** an `AnimationMix` on a skeleton, beside 3104's clip
  sampler in `shuyi-3d`'s pure part: a list of (clip, time, weight), the
  weights in permille as 2D's are; the pose is the weights' sum of each
  clip's sampled pose, with rotations blended by normalized quaternion
  sums (3101's `FxQuat`), all in `Fx12`. Cross-fades over a time, and
  layers with a bone mask (an upper body that waves while the legs walk).
- **Morph targets:** 3102's reader keeps glTF morph targets (position
  and normal deltas, and their default weights) and clips that animate
  weights. The GPU painter (3104) applies them before skinning. The
  software rasterizer (3103) doesn't skin (it draws the bind pose), so
  it applies them to the bind pose.
- **The 3D view carries them.** 3103's `MeshDraw.pose` becomes an
  `AnimationMix` (one clip at weight 1 is today's `Pose`), and
  `MeshDraw` gains `morph_weights` (empty: the mesh's defaults; the
  weights the mix's clips animate come from the same sampler). The
  draw's snapshot line prints each (clip, time, weight, mask) and the
  morph weights; one clip at weight 1 and no weights print as before, so
  3103's golden text holds.
- **Drawing:** 3104's skinning turns the finished pose into `f32`. If
  3104's ADR kept an `f32` path for drawing, the painter blends there too,
  and a test holds the two poses within the bound that ADR gives.
- Fixtures: a small glTF of our own with two clips and one morph target.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 3157 (states, additive
  layers and blend spaces for 3D), 3158 (inverse kinematics), 3159 (root
  motion), 3160 (retargeting);
- animation state machines for 3D (a follow-up if a game asks, built
  like 2104's 2D ones);
- inverse kinematics.

## Implementation steps

1. Read 3102's types, 3104's sampler and its ADR.
2. Write the mix beside the sampler, with tests.
3. Carry the mix and the morph weights in the 3D view. Add morph
   targets to the reader and both painters.
4. Run the gates.

## Acceptance criteria

- [ ] A mix of one clip at weight 1 equals the clip's pose exactly.
- [ ] A cross-fade's pose moves from one clip to the other with no jump
      (property test on the step between frames).
- [ ] The pose of a two-clip mix with a bone mask is a golden row, equal on
      native and wasm32, and `clippy::float_arithmetic` finds nothing in
      the mix.
- [ ] A morph target at weight 1 moves its vertices by its deltas
      exactly in the software rasterizer (its pixel hash), and in the
      GPU painter within the tolerance of 3104's look test in the
      `render` job.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: blend weights; bone masks; quaternion normalization.
- Property: a cross-fade's step between frames is bounded.
- Golden: the mixed pose, native and wasm32.
- Snapshot: a morphed mesh's 3D view text and its raster pixel hash.
- Look test: the same mesh in the GPU painter, in the `render` job at
  3104's tolerance.

## Completion notes

*(Filled in by the session that completes the ticket.)*

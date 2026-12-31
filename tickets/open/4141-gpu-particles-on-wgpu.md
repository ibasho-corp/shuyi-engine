---
id: "4141"
title: "Particles on the GPU: the wgpu renderer draws an emitter's particles instanced and steps stateful ones in compute, equal to the CPU's picture"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2103", "3325", "4308"]
nick_input: none
completed:
---

# 4141 — Particles on the GPU

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): the rest of the 2D effects is in this release, built on the new renderer.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
GPU Particles, Instancing (of 2D quads), Async Compute (compute for
particles).

2103's Out defers GPU particles to the wgpu renderer (3325), which
scopes no particles. So the deferral lands nowhere.

Three facts shape the pure kind on the GPU:

- **The cap.** 2103's `burst` and `max_alive` are `u16`, so one emitter
  has at most 65,535 particles. `max_alive` drops particles by a count
  over those alive, which a vertex stage, working on one particle, can't
  know.
- **The numbers.** A particle's random numbers come from `mix_at`, which
  multiplies `u64`s (`crates/core/src/rng.rs:88`), and `Fx` products are
  worked in `i64` (`crates/core/src/fx.rs`). Portable WGSL has no 64-bit
  integer. (wgpu has a native-only feature for one, which the web can't
  use: check both against the version 3325 pins.) A 32-bit hash in its
  place would give another picture, and a tolerance over a cloud of
  small particles could hide it.
- **The layers.** `shuyi-gpu` depends on no `shuyi-*` crate (3325), so it
  takes an emitter as plain numbers, not as an `EmitterDef`.

Amended 2026-12-22 (audit): the count tested is one 2103 allows, the
hash and the motion are matched bit for bit, and the cap has a rule.

## Nick input

None.

## Scope

**In:**
- 2103's pure particles evaluated in the vertex stage from the emitter's
  data and the time: one instanced draw per emitter, no upload per
  particle.
- `mix_at`, and 2103's birth, life and motion in `Fx`, written in WGSL
  over pairs of `u32`, with the CPU's rounding, `sin_fx`'s quarter-wave
  table as data, no other hash, and no float before the final position.
- The cap: an emitter is drawn this way only when its cap can't bind,
  `burst + rate × longest life <= max_alive`. Any other is evaluated on
  the CPU and drawn as quads, and `limits` says so.
- 4308's stateful, look-only particles stepped in a compute pass where
  the target has compute, with depth-buffer collision as an option; a
  CPU fall back elsewhere.
- The raster reference stays the truth: the `render` job compares both,
  positions exactly and blended colours within the tolerance. It draws
  headless (`Gpu::headless`), so nothing here needs a window.
- A budget of particles alive per target profile.

**Out (do not do):**
- particles in the rules (they stay on the CPU);
- 3D (3152 draws through the same path when 3124 lands);
- a module graph on the GPU;
- counts in the capture report: 3341's `DrawCounts` count `shuyi-app`'s
  macroquad renderer. The tests here read `shuyi-gpu`'s own draw ranges.

**Estimated size:** about 1,200 lines (code 700, tests 380, docs 120).

**Split:** past 900 lines, split off step 4 (the compute pass for the
stateful kind and its fall back) into a new ticket.

## Implementation steps

1. Read 2103, 3325 and 4308 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the 64-bit arithmetic and `mix_at` in WGSL, with the test that
   reads the hashes back.
3. Evaluate the pure kind in the vertex stage, with the cap's rule and
   the comparison job.
4. Add the compute step and its fall back.
5. Add the budget and the docs.

## Acceptance criteria

- [ ] An emitter with 65,535 particles alive (2103's most) draws in one
  call, counted from `shuyi-gpu`'s draw ranges.
- [ ] For 1,000 pairs of a seed and an index, seeds past 32 bits among
  them, the WGSL hash read back from lavapipe equals
  `shuyi_core::rng::mix_at` in every bit.
- [ ] Each fixture particle's pixel position on the GPU equals the
  CPU's exactly; the frames match within the tolerance, which only
  blending uses.
- [ ] An emitter whose cap can bind is drawn on the CPU, shows the same
  particles as `particles_at`, and says so in `limits`.
- [ ] On a target without compute, the stateful kind runs on the CPU and
  says so in `limits`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cap's rule at and one past its bound.
- Snapshot / integration (the `render` job): the hash read back; the
  comparison of positions and frames; the draw-call count.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

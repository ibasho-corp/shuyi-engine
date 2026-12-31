---
id: "1128"
title: "Optional rigid-body physics: a shuyi-physics crate over rapier2d with cross-platform determinism"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122", "2116"]
nick_input: none
completed:
---

# 1128 — Optional rigid-body physics (rapier2d)

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): full physics is in this release.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

This is ADR-0004 §5. Most of the 2D styles Nick named are better served
by the pixel-stepping kit (1122). Some games want rigid bodies: crates
to push, ropes, things that tumble.

`rapier2d` (Apache-2.0, pure Rust) gives bit-for-bit identical results
on every platform, the web included, with its `enhanced-determinism`
feature. That feature can't be combined with `simd8`.

3161 later adds rapier3d to the same crate. So the 2D half sits behind a
feature from the start: made optional later, it would change what a game
with `default-features = false` gets.

Amended 2026-12-22 (audit): rapier2d sits behind a feature of the crate, so a 3D game need not build it.

## Nick input

None.

## Scope

**In:**
- A crate `crates/physics` (`shuyi-physics`), not a dependency of
  any other engine crate. It depends on `rapier2d` with
  `default-features = false` and `["dim2", "enhanced-determinism"]`
  (`dim2` there is rapier2d's own feature). `cargo deny` must pass.
- The dependency is optional, behind a feature `2d` of `shuyi-physics`,
  on by default, and `PhysicsWorld` with all that names rapier2d sits in
  a module behind it. What 2D and 3D can share (the layer mapping's rule,
  the events) stays outside it.
- A `PhysicsWorld` stepped from a `TickSim::step` at the fixed rate.
  Bodies and colliders are created from data. Positions cross between
  `Fx` and `f32` at this crate's edge. Events come back as engine events.
- Colliders take 1122's `CollisionLayers`, mapped onto rapier's
  `InteractionGroups` (`memberships` from `layer`, `filter` from
  `mask`) as each collider's `collision_groups`, so a game that moves
  from the default movers to this module keeps its layer data. A unit
  test shows two colliders interact in rapier exactly when 1122's rule
  says they meet.
- A `hash()` over body positions and velocities (their bits), so replays
  and networking (ADR-0006) can check agreement.
- A golden table (2116's `shuyi_assets::golden`),
  `crates/physics/tests/golden/scene.ron`, of the test scene's hash per
  step. The test that checks it has `golden` in its name, as 2116 asks.
  `-p shuyi-physics` joins the wasm32 `cargo test` of CI's
  `determinism` job, so the same hashes are checked on x64, ARM64 and
  wasm32.
- Measure the size it adds to a WASM build and record it.
- Module duties (ADR-0009 §4): the metadata (concern: bodies and motion;
  answer: rigid-body physics; alternatives: the default movers and
  `shuyi-procanim`), the README in its fixed order, the `physics`
  feature of the `shuyi` crate (2003), which names `shuyi-physics` with
  `default-features = false` and turns `2d` on itself, so that 3161 can
  add a 3D switch beside it that doesn't, the catalog row, and the
  `shuyi-physics` skill (**from 1134, done**): `skills/shuyi-physics/`
  in the pack's form, with a worked example, `example.ron`, that `shuyi
  add physics` and a few lines make run on a fresh game, which CI's
  `skills` job runs. It is a module's skill: `shuyi add physics` copies
  it into a game.
- **From 2003 (done):** a game steps the `PhysicsWorld` from its own
  `TickSim::step`, a library call (ADR-0040 §1), and a hook never
  changes a stage's state (§3). So this module needs no `Module` and no
  line in `shuyi::enabled_modules`; its README's "how to start" shows
  the call. If it adds a format, set `formats` in its
  `[package.metadata.shuyi]` to the function a game's `formats()`
  calls, so `shuyi add` prints that line (ADR-0041 §6).
- **Either order with 2704:** if 2704 is done, add a few rigid crates
  to `examples/cave-crawl` beside its creatures (ADR-0010 §1), update
  its pictures and hashes, and drop the README line saying this ticket
  adds them. If not, nothing to do: 2704 adds them.

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 4305 (joints and
  ragdolls), 4306 (destruction), 4307 (vehicles), 3161 (3D);
- making physics the default;
- joints beyond what the test scene needs;
- drawing its colliders in the debug view: 2373 (parked).

## Implementation steps

1. Write the crate, the stepping, the conversion and the layer mapping.
2. Write the golden table's test, add `-p shuyi-physics` to the
   `determinism` job, and measure the size.
3. Add a small example scene (boxes falling on a slope) in the crate's
   tests.

## Acceptance criteria

- [ ] The scene's hashes match its golden table in CI's `test` and
      `determinism` jobs.
- [ ] `cargo deny check` passes.
- [ ] `cargo tree -p shuyi-physics --no-default-features` shows no
      `rapier2d`, and the crate builds so.
- [ ] The size is recorded in the Completion notes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the layer mapping, against 1122's rule.
- Golden: the scene's table, natively in CI's `test` job (x64, ARM64)
  and on wasm32 in its `determinism` job.

## Completion notes

---
id: "2103"
title: "Particles: emitters as data, each particle a function of the seed and the time, painted by the skin"
type: feature
milestone: "Engine: animation"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["2114", "2231", "2337"]
nick_input: none
completed:
---

# 2103 — Particles: emitters as data, painted by the skin

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): 2D particles are in this release for its demo (3625), after the new renderer.

> **Sprint of 2026-12-15** (`docs/ROADMAP.md`, *The sprint of 2026-12-15*): particles are a function of seed and time over 2139's `Fx` (done), so this no longer waits on 1119; its example is in examples/trails. World-pixel placement is either order with 1120 (1120's clause says so).

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): visual effects moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6: both
ship particles (Godot's `GPUParticles2D` and `CPUParticles2D`; Bevy
through the `bevy_hanabi` crate), and no Shuyi ticket builds them.

The rule is already decided. [ADR-0004](../../docs/adr/0004-assets-standard-files-in-the-engines-own-data-out-and-a-deterministic-movement-kit.md)
§3: "an emitter's particles are a function of its seed and the time,
never stored one by one". ADR-0005's skill table lists particles in the
`shuyi-animate` skill beside clips. So a tick simulation (2137) stores
one small record per emitter, replays and rollback (1147) stay exact,
and `frame-png` can draw any moment without running the steps before it.

This ticket builds on, all done:

- 2137: `TickSim` and its steps;
- 2139: `Fx`, and `shuyi_core::Angle` (256 steps a turn) with `sin_fx`
  and `cos_fx`;
- 2114: `mix_at(seed, index)` in `shuyi_core::rng`, SplitMix64's
  `index`-th output with no state;
- 2231: `AnimationClip` and `frame_at`, so a particle can be a clip;
- 2337: `Paint::Tinted` and `Blend`, so a particle's look can be tinted
  and added or multiplied.

Graphics are a skin (ADR-0002 §4, `AGENTS.md` rule 9). Logic says where
the particles are, and the skin decides how they look: a glyph skin
draws a character in a cell, a sprite skin draws a sprite on a world
layer (1120).

Amended 2026-12-22 (audit): 2335 leaves `blocked_by`, as the `Angle` it
was wanted for came with 2139 and no particle is drawn turned.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::particles`**, the maths, pure and in `Fx` (no floats):
  - `EmitterDef`, plain data:
    - `burst: u16`, particles born at the start;
    - `rate: Fx`, particles a second after that (0 for a burst only);
    - `duration_ms: Option<u32>`, how long it emits (`None` = forever);
    - `life_ms: (u32, u32)`, the range a particle lives;
    - `angle: (Angle, Angle)` and `speed: (Fx, Fx)` (pixels a second),
      the ranges it starts with. The angles run clockwise from the
      first to the second, wrapping past zero (`(240, 16)` is a 32-step
      fan around zero), so no pair of angles is refused;
    - `accel: (Fx, Fx)`, pixels a second squared (gravity, wind);
    - `max_alive: u16`, a cap;
    - `look: Vec<LookKey>`, what the skin draws over the particle's
      life: each `(permille_of_life, look index)`.
  - `Emitter { origin: (Fx, Fx), seed: u64, start_step: u32 }`: all a
    simulation stores. It is `Copy` and serde.
  - `particles_at(def, emitter, step) -> impl Iterator<Item =
    Particle>`. The emitter's age is `ms_from_steps(step - start_step)`
    ms (the subtraction saturating), 2115's one rule from steps to ms in
    `shuyi_core::timer`, which `life_ms` and `duration_ms` are read
    against; no `steps_per_second` is passed. Particle `i` is born at
    `i / rate` seconds (after the burst), lives the life its own random
    numbers pick, and is at `origin + v·t + ½·a·t²` at age `t`. Its
    random numbers come from `shuyi_core::rng::mix_at(seed, i)` (2114),
    never from `SimRng`'s stream, so particle `i` never depends on the
    others or on which steps were computed before.
  - It walks only the indices born in `[now − longest life, now]`, so
    the cost is the particles alive, not every particle ever born.
  - `Particle { x: Fx, y: Fx, age_permille: u16, look: u8, index: u32 }`.
- **The format** (ADR-0007, ADR-0019): `EmitterDef` is an asset kind
  (`AssetKind::NAME = "emitter"`), and `shuyi_assets::particles::EmitterRon`
  reads it from RON, registered in `Formats::register_standard`, with
  its id, extension, size limit and a property test that random bytes
  never panic it. Errors name the file and line:
  - a `life_ms` or `speed` range whose minimum is above its maximum;
  - look keys not in rising order, or a look index past the skin's list;
  - `rate × longest life` above `max_alive` (a warning: the cap drops
    particles).
- **The view and the skins** (`shuyi-ui`):
  - `ParticlesView`: the particles of the emitters on screen, in
    console pixels, with their look index;
  - a glyph skin helper, `particles::glyph::paint(&ParticlesView,
    looks: &[(char, role)], &mut GlyphBuffer)`, that draws each particle
    as a character in the cell it is in, on the `Over` layer;
  - a sprite skin, `particles::sprite`, that draws each one as a frame
    of a clip (2231), on a world layer. **Either order with 1120:** if
    1120 is done, add it here; if not, leave the sprite skin to 1120
    (its own clause adds it).
  - the sprite skin's looks may carry a `Paint::Tinted` colour and a
    `Blend` (2337), so sparks can be additive (`Blend::Add`) and smoke
    can darken (`Blend::Multiply`);
  - snapshot lines for particles (`frame/snapshot.rs`), with positions
    rounded to pixels, and the format's doc comment updated.
- **An example:** in `examples/trails`, each rider gives off sparks
  while it rides. The screen makes the `Emitter` from the round it draws
  and the rules don't change, so the records and golden tables stay as
  they are. A test pins the snapshot at three steps.
- **From 1134 (done)** (the skill pack): its `shuyi-animate` skill's
  (`skills/shuyi-animate/SKILL.md`) note that particles are to come
  becomes a section on emitters (`EmitterDef` and its `.ron` file,
  `Emitter`, `particles_at`, the skins, and that a game keeps its
  `Emitter`s in whichever store it uses), and 2103 leaves the skill's
  `waits_for`. `check-skills` passes.
- **Either order with 3759:** if 3759 is done, the skill's worked
  example (`skills/shuyi-animate/example.ron`) gains a step with an
  emitter; if not, nothing to do (3759 adds that step when it writes the
  example).
- **Either order with 4104:** if 4104 is done, add an optional emitter to
  its impacts and a burst to each of its five defaults; if not, nothing to
  do (4104 adds both).

**Out (do not do):**
- follow-ups written on 2026-12-20 for what the lines below leave out
  (`docs/ROADMAP.md`, *A game-vocabulary list*): 4308 (collision,
  attractors, sub-emitters), 4309 (effects as module stacks), 4141
  (particles on the GPU), 3152 (particles in 3D);
- spawn shapes other than a point. **Either order with 2158:** if 2158
  is done, `EmitterDef` gains a `shape: SpawnShape` (point, disc, ring,
  rect, line) sampled through its `sample` module; if not, nothing to do
  (2158 adds the shape to `EmitterDef`).
- particles colliding with tiles or boxes (that needs state per
  particle; a follow-up ticket after 1122 if a game asks);
- a moving emitter whose old particles stay where they were born (that
  needs the emitter's past positions); particles here move with the
  emitter's `origin`, and a burst at a point is a new emitter;
- attractors, sub-emitters, trails as strips (2703 draws strips);
- particles that speed up or slow down over their life along an ease
  curve (a follow-up could give `EmitterDef` a `shuyi_core::ease::Ease`,
  2109);
- GPU particles and the wgpu renderer (3325);
- an editor for emitters (2506–2508);
- systems or components of `shuyi-ecs`, or code over `Arena<T>`:
  `EmitterDef`, `Emitter` and `particles_at` are plain values and a pure
  function that name neither store (2904's ADR), and a game keeps its
  `Emitter`s in whichever store it uses.

## Implementation steps

1. Read ADR-0004 §3, 2139's `shuyi_core::fx` and `shuyi_core::angle`,
   and 2231's `crates/assets/src/anim.rs`.
2. Use `mix_at` from `shuyi_core::rng` (2114); write no second mix
   function.
3. Write `EmitterDef`, `Emitter` and `particles_at`, with property tests.
4. Write `EmitterRon` and register it; add fixtures (ours, CC0).
5. Write the view, the glyph skin and, if 1120 is done, the sprite skin
   with its tints and blends (2337).
6. Add the example's sparks and their snapshots, and the `shuyi-animate`
   skill's section on particles (Scope).
7. Run the gates.

## Acceptance criteria

- [ ] `particles_at` for a step gives the same particles whether or not
      earlier steps were computed (a property test).
- [ ] The example's golden tables and records pass unchanged (particles
      never change the simulation).
- [ ] No more than `max_alive` particles are ever returned.
- [ ] Random bytes never panic `EmitterRon`; bad fixtures give errors
      naming the file and line.
- [ ] The example's snapshots at three steps are committed and reviewed
      with `frame-png`.
- [ ] All gates in the `run-gates` skill pass, including the `no_std`
      build of `shuyi-core`.

## Tests required

- Unit: a burst of 3 at step 0; a rate of 10 a second over 1 s; a
  particle dying exactly at its life's end; gravity bends the path; an
  angle range that wraps past zero stays inside its fan.
- Property: same inputs ⇒ same particles; particles never appear before
  their birth; the count never passes the cap; particle `i`'s numbers
  come only from `mix_at(seed, i)`.
- Snapshot / integration: the example's sparks at three steps; a
  determinism fixture holding the hash of the particles at ten steps.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4308"
title: "Particles with state: collision with tiles and shapes, attractors and fields, and sub-emitters on a particle's death or hit"
type: feature
milestone: "Engine: animation"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2103", "1122", "2124"]
nick_input: none
completed:
---

# 4308 — Particles with state

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): the rest of the 2D effects is in this release, built on the new renderer.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Particle Systems, Niagara-style VFX (the behaviours), Debris (particles
that land), Impact Effects.

2103 makes each particle a function of its seed and the time, which
cannot collide. Its Out leaves attractors and sub-emitters to a
follow-up, and names none.

Amended 2026-12-22 (audit): the wind is an either-order clause with 4313,
and the stateful kind gets an ADR that amends ADR-0004 §3.

## Nick input

None.

## Scope

**In:**
- A second emitter kind, `stateful`: particles stepped each tick with
  position and velocity in `Fx`, capped per emitter; 2103's pure kind
  stays the default.
- `collide: Tiles | Shapes` with bounce, friction and die-on-hit,
  through 2124's queries over 1122's `TileCollision`.
- `fields: [Attractor, Vortex, Drag, Turbulence(seed)]`.
- **Either order with 4313:** if 4313 is done, a stateful particle reads
  the wind at its own place on each step, as one more field; if not,
  nothing to do (4313 wires it).
- `on_death` and `on_hit`: a named emitter spawned at the particle's
  place.
- Look-only unless a game puts the emitter in its rules.
- A new ADR amends ADR-0004 §3 ("never stored one by one"): the pure kind
  stays the rule and the default, and a stateful emitter is the
  exception, in the state hash only when a game puts it in its rules.
  `frame-png` at a step plays the steps before it for such an emitter.

**Out (do not do):**
- particles on the GPU (4141);
- a module graph (4309);
- 3D (3152).

**Estimated size:** about 950 lines (code 550, tests 300, docs 100).

## Implementation steps

1. Read 2103, 1122 and 2124 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Add the stateful kind and its step.
3. Add collision, then fields, then sub-emitters.
4. Write the ADR and extend the particles page.

## Acceptance criteria

- [ ] A spark dropped on a floor bounces to under one pixel of motion
  and dies on its lifetime's last step.
- [ ] An attractor pulls a still particle to it; a test reaches the
  speed clamp.
- [ ] A sub-emitter fires once per death, never more.
- [ ] One seed gives the same particles on wasm32.
- [ ] `frame-png` at a step shows a stateful emitter as a run stepped to
  that step does.
- [ ] The ADR that amends ADR-0004 §3 is in `docs/adr/`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the bounce; each field.
- Snapshot / integration: a fountain's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

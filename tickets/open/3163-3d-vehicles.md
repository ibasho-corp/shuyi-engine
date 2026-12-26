---
id: "3163"
title: "3D vehicles: a raycast-wheel car on shuyi-physics with suspension, tyre grip, an engine and gears as data, driven by actions"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3161"]
nick_input: none
completed:
---

# 3163 — 3D vehicles

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Vehicle Physics.

No ticket has a wheel. The racer pack's tickets use their own arcade
movement on a track.

## Nick input

None.

## Scope

**In:**
- `Vehicle { chassis, wheels: [Wheel], engine, gears, brakes }` in a
  `vehicle` module of `shuyi-physics`: each wheel a ray with a spring
  and damper, lateral and longitudinal grip from a simple slip curve, an
  engine torque curve and gear ratios as data.
- Inputs are an axis for steering and one for throttle and brake, from
  actions (rule 8).
- Presets: a car, a truck, a kart. An example in the 3D template's
  folder with a ramp and a slalom.

**Out (do not do):**
- 2D vehicles (4307);
- tracked vehicles, aircraft and boats;
- damage.

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150).

## Implementation steps

1. Read 3161 and 3106 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the wheel and the suspension.
3. Add grip, the engine and gears.
4. Add the presets and the example.
5. Write the docs page.

## Acceptance criteria

- [ ] A car at rest on a flat floor sits at its spring's rest height and
  does not drift in 600 steps.
- [ ] At full throttle it reaches its top gear's speed within 5 percent.
- [ ] The slalom replay's state hash is equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the spring force at rest, compressed and extended; the slip
  curve's bounds.
- Snapshot / integration: the slalom's hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

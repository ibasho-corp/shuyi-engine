---
id: "4307"
title: "2D vehicles on shuyi-physics: a top-down car with grip and drift, and a side-view car with sprung wheels, driven by actions"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4305"]
nick_input: none
completed:
---

# 4307 — 2D vehicles on shuyi-physics

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Vehicle Physics (in 2D).

No ticket has a wheel. The racer pack moves on a track by its own arcade
rules; a physics car is a different thing people ask for by name.

## Nick input

None.

## Scope

**In:**
- `TopDownCar { engine, grip, drift, steer }`: lateral velocity killed
  by grip, less when drifting.
- `SideCar { wheels, suspension, motor }`: wheel bodies on 4305's
  prismatic and revolute joints with a motor.
- Steering and throttle are axes from actions (rule 8). Presets and a
  small example of each.

**Out (do not do):**
- 3D (3163);
- the racer pack's own movement;
- tracks and laps.

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 1128 and 4305 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the top-down car.
3. Write the side-view car.
4. Add the examples and the docs.

## Acceptance criteria

- [ ] A top-down car with full grip never slides sideways; with drift
  on, it does, and recovers.
- [ ] A side-view car crosses a bump and all wheels return to rest
  height.
- [ ] Both replays' hashes are equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lateral impulse at both ends of grip.
- Snapshot / integration: the two replays' hashes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

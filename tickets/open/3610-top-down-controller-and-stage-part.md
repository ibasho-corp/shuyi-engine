---
id: "3610"
title: "The top-down controller and the `stage-top-down` template part: a following camera, twin-stick aim, and the stage-field skill's worked example"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122"]
nick_input: none
completed:
---

# 3610 — The top-down controller and stage part

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. It waits for the release through the tickets in `blocked_by`.

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:50] and [19:26]. 3628 is the start for open ground and comes first. This one is for games with rooms and walls.

- **2787 is no longer a blocker.** A start that moves freely needs no question on time.
- "a mover in a tile room" becomes "a mover that walks or drives through a field of rooms at least two screens wide, with walls". The fallback that cuts to the next room at the screen's edge is struck: without 1120 the camera is 2899's offset.
- `files/tuning.ron` holds speed, friction, turn rate and grip, as 3628's does, and one controller walks or drives.
- The skill's worked example stays 2899's. This ticket moves it onto the controller.
- Aim with the mouse comes from 4912. Aim with the right stick is struck: 1121 adds it.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The smoke test's agent (evals/smoke/91fefa9b.md) started from the blank
template and copied examples/snake by hand. An agent asked for an
action game should get a moving, colliding, scrolling stage from
`shuyi new`.

The sprint's ticket PR cut 1122 to its pure collision kit, with no
camera; its controller, its `stage-top-down` part and the stage-field
example moved here, with 1122's rule on friction (below).

Twin-stick aim through 1121 is an either-order clause, not a blocker,
so the part ships before 1121 if 1121 is late.

## Nick input

`None.`

## Scope

**In:**
- `shuyi_core::controllers::top_down`: 8-way and analog movement,
  acceleration, top speed and friction from RON, slowing with
  `Fixed::mul_toward_zero` and `FxVec2::scale_toward_zero` (ADR-0199),
  never `*`, because `Fx`'s `*` rounds toward negative infinity
  (ADR-0191 §2), for `TopDown`
  only (2184), with a `compile_fail` doc test for another perspective.
- `templates/shuyi-default/stages/top-down/`: a TickSim stage on 2787's
  `time: ticks` answer, a mover in a tile room,
  a `play.ron` scenario and a pilot. Marked hooks where 2185, 2186 and
  4102 plug in.
- **Either order with 1120:** if 1120 is done, the stage's camera
  follows the mover (1120's `Camera`); if not, the stage is one room the
  size of the screen with a cut to the next room at its edge, and 1120
  adds the follow (its clause says so). The sprint's fallback, if 1120
  is late, is this branch.
- The controller adds a 2185 `HitEvent`'s knockback to its velocity
  when 2185 is done (either order; 2185 says the controller does).
- **Either order with 1121:** if 1121 is done, aim from the right
  stick and from the pointer through the camera; if not, aim from
  actions only, and 1121 adds the rest.
- The `top-down` answer in `docs/modules.ron` set to ready, and
  `skills/shuyi-stage-field/example.ron` with its `waits_for` removed.
  **Either order with 2899:** if 2899 is done, the example is there with
  a room moved by hand: move it onto the controller; if not, write it.

**Out (do not do):**
- Combat, shots and the HUD (2185, 2186, 4102). The platformer
  controller (3618). Navmesh (2106).

**Estimated size:** about 1,200 lines (code 500, tests 350, docs 350).

**Split:** past 1,000 lines, split off the skill's worked example into a new ticket; the skill's `waits_for` then names that ticket, and the criterion that removes it moves there.

## Implementation steps

1. Write `crates/core/src/controllers/top_down.rs`, with a property test that friction stops a mover in the same number of steps for +v and -v.
2. Add `templates/shuyi-default/stages/top-down/`, its `template.ron` answer, and `top-down` in `template.ron`'s `short_names` beside `blank` and `grid` (read by `crates/cli/src/template.rs`), so `--template top-down` resolves.
3. Write the skill's example and update `docs/templates.md`'s *Stages*.

## Acceptance criteria

- [ ] `shuyi new <dir> --template top-down` builds, and `shuyi verify` passes its scenario on desktop and the web.
- [ ] The replay hash of the room walk is stable across runs and builds.
- [ ] `check-skills` passes with shuyi-stage-field's `waits_for` gone.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Property tests in shuyi-core; the template's CI; the skills job running `example.ron`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "2795"
title: "A top-down racer example: cars that steer and drift in fixed point, a track as a curve with checkpoints and laps, bot drivers on a racing line, and a ghost of the best lap"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122", "2335", "2122", "2124", "2158"]
nick_input: none
completed:
---

# 2795 — A top-down racer example

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.5): placed in this release by the split Nick agreed to, and **still held**: it starts when D-2026-12-16.3 lets genre work start, or when Nick says yes to it.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found racing among the kinds of game Bevy makes and Shuyi
can't, with no example ticket to show it. Bevy has no racer in its
examples, but its pieces make one: rotation and movement in
`examples/2d/rotation.rs` and `examples/movement/`, and curves in
`crates/bevy_math/src/curve/`. Here the kits that a racer needs are
done or planned:

- fixed-point numbers, a tick sim and its arena (2139, 2137 and 2170,
  done), and movers against walls (1122);
- rotated sprites (2335);
- a curve baked by length and a follower (2122);
- casts and overlaps against walls (2124) and round bodies with contact
  normals (2158).

What no ticket plans is the racer itself: steering with grip and drift,
checkpoints and laps, bots on a racing line, and a ghost from the best
lap's record. As 2738 does for the brick-breaker and the shooter, this
puts the kits together in one small game, so a reader and an agent see
them work as one.

## Nick input

None.

## Scope

**In:**
- **A car step** in integers: throttle, brake and steering from
  actions (never keys; an analog stick through 1121's axes when it has
  them), grip that lets the car slide past a limit, and a bounce off
  walls from 2158's normals.
- **A track as data:** a `.curve.ron` centre line (2122) with a width,
  checkpoints at lengths along it, laps, and a start grid; the walls
  built from it for 2124's casts.
- **Bot drivers** that follow a racing line, an offset curve along the
  track, with a speed per stretch, and that steer round a car ahead.
- **A ghost:** the best lap's tick record (2137) played back beside the
  player as a see-through car, through the same replay path.
- **The example** in the gallery: one track, the player against three
  bots, a lap counter and a finish screen; replay hashes as tests.

**Out (do not do):**
- split screen (2385, parked) and online races (the networking
  tickets);
- a track editor;
- 3D racers (Parked: 3D).

**Estimated size:** about 1,400 lines (code 700, tests 450, docs 250).

**Split:** past 1,000 lines, split off the bots and the ghost into a new
ticket.

## Implementation steps

1. Read 2137's sim, 2139's `Fx`, 2170's arena, 1122's movers, 2122's curves, 2124's queries and
   2158's bodies.
2. Write the car step and its tests.
3. Write the track format, its checks in `shuyi check`, and the walls
   built from it.
4. Write the bots and the ghost.
5. Write the example and its screens.
6. Write the docs page.

## Acceptance criteria

- [ ] A car that crosses the checkpoints in order counts a lap; one that
  skips a checkpoint doesn't.
- [ ] A car turned past its grip limit slides, and the slide is the same
  on native and wasm32.
- [ ] A car driven into a wall bounces off it and never ends a step
  inside it.
- [ ] Three bots finish a race with no input from the player.
- [ ] The ghost of the best lap follows the same path as its record.
- [ ] A recorded race replays to the same hash.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the car step, laps and checkpoints, the bots' line.
- Property: any input sequence gives the same state on native and
  wasm32; no car ends a step inside a wall.
- Snapshot / integration: a race's replay hash; frame-png of the
  example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

---
id: "2186"
title: "Projectiles and emitter patterns as data: shots that stop at walls, aimed, spread, ring, spiral and burst emitters in a `.volley.ron`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2185", "1122"]
nick_input: none
completed:
---

# 2186 — Projectiles and emitter patterns

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo uses it for its foes and its boss (3622 and 3623).

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. It waits for the release through the tickets in `blocked_by`.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

No ticket gives a tick game projectiles outside the RTS chain (2712,
after 2711) and the ARPG chain (2757). Weapons (a rifle, a shotgun's
spread, a sidearm) and a boss's attack patterns are all emitters. 2738's
vertical shooter reuses this (its note says so).

Amended 2026-12-22 (audit): a shot ends on what it hits.

## Nick input

`None.`

## Scope

**In:**
- `crates/core/src/shots.rs`: a `Shot` (position, velocity, steps
  left, a 2185 `Hitbox`), `step_shots(&mut Vec<Shot>, &TileCollision)
  -> Vec<ShotEvent>` moving each shot through 1122's tile collision and
  ending it at a wall or when its steps run out.
- **A shot ends on what it hits.** Each shot is one 2185 strike, so it
  hurts a target once. `Shot` gains `pierce: u16`, the targets it goes
  through before it ends (default 0: it ends on the first). A function
  takes the step's `HitEvent`s and ends each shot that has hit
  `pierce + 1` targets, with a `ShotEvent` naming the last. `step_shots`
  hands `resolve` boxes along the shot's path of the step, all of one
  strike, so a fast shot skips no hurtbox. 2185's `resolve` orders events
  by id, not by distance: when one step's path reaches more targets than
  the shot may take, the worker keeps the nearest along the path, and the
  others are neither hurt nor remembered.
- Emitter patterns from `Angle` and `Fx`: aimed, spread (n over an arc),
  ring (n), spiral (a turn a step), burst (n with a cooldown).
- The `.volley.ron` asset kind in `crates/assets` (ADR-0007: RON is the
  source of truth), hot-reloaded through 2220, with a `shuyi check`
  rule and a golden-table row (`volley: ron`). Its
  `AssetKind::NAME` is `"volley"`: `"emitter"` is the particles' (2103).


**Out (do not do):**
- Homing, physics bodies, lasers and segment casts (2124).
- Particles (2103). Sounds (played by the game from events).

**Estimated size:** about 1,250 lines (code 510, tests 540, docs 200).

**Split:** past 1,000 lines, split off the asset kind and its hot reload into a new ticket.

## Implementation steps

1. Add `crates/core/src/shots.rs` with `Shot` and `step_shots`.
2. Add the patterns, with unit tests of exact angles.
3. Add the volley asset kind in `crates/assets`, its loader, check rule, golden row and fuzz entry (`docs/formats.md`, *Fuzzing*).
4. Write a Learn page section and the stage-field skill's section.

## Acceptance criteria

- [ ] A ring of 8 fires at exactly 45-degree `Angle` steps.
- [ ] A shot never passes a one-tile wall at any speed up to 8 pixels a step (property test).
- [ ] A shot with `pierce: 0` hurts the first of two enemies in line and
      ends; with `pierce: 1` it hurts both.
- [ ] A shot at 8 pixels a step doesn't skip a hurtbox 4 pixels wide.
- [ ] Changing a `.volley.ron` while the game runs changes the next volley (hot-reload test).
- [ ] The golden table has the `volley: ron` row, checked on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit and property tests in shuyi-core and shuyi-assets; a hot-reload test; the golden row.

## Completion notes

*(Filled in by the session that completes the ticket.)*

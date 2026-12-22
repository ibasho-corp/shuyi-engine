---
id: "2186"
title: "Parked: Projectiles and emitter patterns as data: shots that stop at walls, aimed, spread, ring, spiral and burst emitters in a `.volley.ron`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["2185", "1122"]
nick_input: none
completed:
---

# 2186 — Projectiles and emitter patterns

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.6): genre coverage waits until Shuyi Crew and Shuyi Studio are fully ready, so the sprint of 2026-12-15's free movement, its action kit and its 3D slice pause. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

No ticket gives a tick game projectiles outside the RTS chain (2712,
after 2711) and the ARPG chain (2757). Weapons (a rifle, a shotgun's
spread, a sidearm) and a boss's attack patterns are all emitters. 2738's
vertical shooter reuses this (its note says so).

## Nick input

`None.`

## Scope

**In:**
- `crates/core/src/shots.rs`: a `Shot` (position, velocity, steps
  left, a 2185 `Hitbox`), `step_shots(&mut Vec<Shot>, &TileCollision)
  -> Vec<ShotEvent>` moving each shot through 1122's tile collision and
  ending it at a wall or when its steps run out.
- Emitter patterns from `Angle` and `Fx`: aimed, spread (n over an arc),
  ring (n), spiral (a turn a step), burst (n with a cooldown).
- The `.volley.ron` asset kind in `crates/assets` (ADR-0007: RON is the
  source of truth), hot-reloaded through 2220, with a `shuyi check`
  rule and a golden-table row (`volley: ron`). Its
  `AssetKind::NAME` is `"volley"`: `"emitter"` is the particles' (2103).


**Out (do not do):**
- Homing, physics bodies, lasers and segment casts (2124).
- Particles (2103). Sounds (played by the game from events).

**Estimated size:** about 1,100 lines (code 450, tests 450, docs 200).

**Split:** past 1,000 lines, split off the asset kind and its hot reload into a new ticket.

## Implementation steps

1. Add `crates/core/src/shots.rs` with `Shot` and `step_shots`.
2. Add the patterns, with unit tests of exact angles.
3. Add the volley asset kind in `crates/assets`, its loader, check rule, golden row and fuzz entry (`docs/formats.md`, *Fuzzing*).
4. Write a Learn page section and the stage-field skill's section.

## Acceptance criteria

- [ ] A ring of 8 fires at exactly 45-degree `Angle` steps.
- [ ] A shot never passes a one-tile wall at any speed up to 8 pixels a step (property test).
- [ ] Changing a `.volley.ron` while the game runs changes the next volley (hot-reload test).
- [ ] The golden table has the `volley: ron` row, checked on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit and property tests in shuyi-core and shuyi-assets; a hot-reload test; the golden row.

## Completion notes

*(Filled in by the session that completes the ticket.)*

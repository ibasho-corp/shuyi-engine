---
id: "1127"
title: "Side view: a platformer example with levels from Tiled, a camera with rooms, and parallax backgrounds"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["1120", "1122", "1123", "1124", "2115", "2232", "2338", "2360", "2362", "3618"]
nick_input: none
completed:
---

# 1127 — Side view: a platformer example

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game that grows out of this example.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

This covers ADR-0003 §6 (`SideView`) and ADR-0004 §4. Platformers live
or die by how the controller feels:

- gravity;
- variable jump height;
- coyote time (a jump still works a few steps after leaving a ledge);
- a jump buffer (a press just before landing still jumps);
- one-way platforms.

All of it goes in `Fx` on the pixel-stepping movers from 1122, with
every number in data.

**Two jobs, and only one needs the long chain.** The example needs maps,
clips, cameras, typed objects and the tile painter. The controller, the
`SideView` marker and the `stage-side-view` template part need none of
them: only 1122's movers and 2787's `time` question. Kept together, nine open
tickets come before the first platformer stage of `shuyi new`, where two
would do (counted on 2026-12-22 along `blocked_by`: 1120, 1122, 1123,
1124, 2232, 2335, 2360, 2362 and 3807, against 1122 and 2787; the
release, 2005, comes before both). 3610 and 1125 split the top-down half
the same way.

So the controller, the marker and the template part are 3618, and this
ticket keeps the example.

Amended 2026-12-22 (audit): the controller, the marker and the template part are set apart for a ticket that needs only 1122 and 2787.
Amended 2026-12-31: that ticket is written, 3618. This one stays beside
0.3.0's demo (3619 to 3627), which grows out of it: it is small enough to
read whole, and it is the reference of the platformer eval.

## Nick input

None.

## Scope

**In:**
- Parallax: several world layers (1120) with factors under ½, and a
  backdrop that repeats sideways, laid out by 2338's `tiled_sprites`
  (its tiles mapped into world items, the origin moving with the
  layer's camera), not a repeat of its own.
- Example `examples/platformer/`, on 3618's controller and marker, with
  no movement code of its own: an animated player (1123), coins, a
  door to the next level, CC0 art, and two short levels made in Tiled
  (1124) and drawn by 2360's tile-layer items. The player
  start, the coins and the door are the example's own `Thing` enum,
  read with `shuyi_assets::tilemap::things::read` (2232), and its
  tools' `check` calls `things::check_under`. The types in its Tiled
  project are written by `shuyi map-types --tiled`. If
  2232 split `map-types` off and that follow-up isn't done, they
  are written by hand.
- **The camera:** a `camera.ron` (2362's `CameraDef`) with look-ahead
  along the player's velocity and `vertical: OnGround`, plus rooms for
  level 2 from the map's `rooms` object layer (`Rooms::from_map`) with
  a slide between them. The `stage-side-view` part ships the same file.
- Tests:
  - a Harness playthrough of level 1 from a recorded input;
  - a recorded run through level 2's rooms, whose `Camera::dump()`
    lines show the camera in the player's room;
  - replay hashes;
  - snapshots.
- An enemy that walks back and forth, if a level has one, turns at a
  ledge with 2124's `CollisionQuery::cast` of a short segment down ahead
  of its feet, if 2124 is done, and with a mover's copy if not.
- **The debug view (2317).** If 2317 is done, the platformer example
  calls its collision helpers, and draws the controller's ground and
  wall probes as `Note` lines. If it isn't, 2317 does this.
- **The agent eval (from 2524, done).** `examples/platformer` becomes
  the reference of `evals/tasks/platformer.ron`: set
  `reference: Project("examples/platformer")`, empty its `waits_for`,
  make the example's scene data answer its `Scene` checks (`/level`,
  `/coins` and `/won`, which its prompt names), and `cargo xtask
  eval-grade evals/tasks/platformer.ron examples/platformer` passes. `cargo xtask eval-reference platformer` passes and CI's `eval` job grades it (3421's `--all` grades every task with a reference).
  **From 3924 (done):** the `eval` job's legs grade it with
  `--with-template` too: its plain `blank` template must pass `Check` and
  fail every `Scene` check, and `cargo xtask eval-reference platformer
  --with-template` shows it.

**Out (do not do):**
- the controller, the `SideView` marker, the `stage-side-view` part and
  the guide (3618);
- slopes, unless the example needs them;
- enemies with AI beyond walking back and forth;
- moving platforms that carry the player (a moving solid that pushes
  and carries 1122's movers, following a 2122 curve): a ticket of its
  own when a level needs one.

## Implementation steps

1. Add parallax repeat with 2338's `tiled_sprites`.
2. Build the example, its tests, CI and Pages.
3. Give the `stage-side-view` part its `camera.ron`, if it has none.

## Acceptance criteria

- [ ] The example has no movement rules of its own: they are 3618's.
- [ ] The recorded playthrough finishes level 1. The replay is
      deterministic.
- [ ] `cargo xtask eval-reference platformer` passes, with
      `--with-template` too.
- [ ] The web build is on Pages.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the playthrough and replay; the camera stays in the
  player's room through the recorded run of level 2 (checked on
  `Camera::dump()` lines).

## Completion notes

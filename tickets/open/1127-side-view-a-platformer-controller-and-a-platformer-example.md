---
id: "1127"
title: "Side view: a platformer example with levels from Tiled, a camera with rooms, and parallax backgrounds"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["1120", "1122", "1123", "1124", "2115", "2232", "2338", "2360", "2362"]
nick_input: none
completed:
---

# 1127 — Side view: a platformer example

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

So *The kit part* below becomes a ticket of its own, and this ticket
keeps the example.

Amended 2026-12-22 (audit): the controller, the marker and the template part are set apart for a ticket that needs only 1122 and 2787.

## Nick input

None.

## Scope

**The kit part: a ticket of its own, first.** Write it in a ticket-only
PR now, not when this ticket starts: `blocked_by: ["1122", "2787"]`, as
3610 has, tier 2, titled "The platformer controller and the
`stage-side-view` template part". Move this list there whole, and add
its id to this ticket's `blocked_by`:
- `shuyi_core::controllers::platformer`: the rules above, plus
  wall-slide as an option, with the numbers in RON. **Either order with
  3610:** if 3610 is done, the module `controllers` is there; if not,
  make it (3610 adds `top_down` beside it). Coyote time and the jump
  buffer are `shuyi_core::timer::Countdown` values counted in steps
  (2115), and their lengths in the RON may be given in milliseconds and
  turned into steps with `steps_from_ms` at load. **Either order with
  4164:** if 4164 is done, they are its `Grace` and `ActionBuffer`
  instead. If not, 4164 moves them, with the tests here unchanged.
- **Ground, wall and ledge checks. Either order with 2124:** if 2124
  is done, the controller's ground and wall checks call
  `Mover::probe_y` and `probe_x` (a dry run of `move_y` and `move_x` on
  a copy, so a check and a move always agree). If 2124 isn't done, the
  checks move a copy of the mover by one pixel, and 2124 changes them to
  the probes with the tests unchanged.
- The `SideView` perspective marker (ADR-0009 §3). **From 2184
  (done):** a unit struct in `shuyi_core::perspective` implementing
  `Perspective` (`NAME` `side-view`, its catalog id), listed in
  `tools/exhaustive.ron` beside `TopDownGrid`, with its projection as
  its `Perspective2d` impl in `shuyi_ui::frame::perspective`. The
  platformer controller works with `SideView` only, and a `compile_fail`
  doc test shows that it can't be used in a `TopDown` stage.
  **Either order with 1126:** if 1126 is done, the marker uses the
  side-view projection it added. If not, add the variant `SideView` to
  `shuyi_ui::grid::Projection` (`#[non_exhaustive]` today, with
  `TopDown` alone), with its arms in `place` and `tile_at` and their
  tests, and 1126 uses it.
- The part `stage-side-view` of the built-in template, on 2787's `time:
  ticks` answer (**from 2503, done**; `docs/templates.md`, *Stages*): a
  room read from a `.map` file, with the controller, generic over
  `SideView`, and its test; `side-view` in `template.ron`'s
  `short_names`. CI's `perspectives` job then builds its pairs.
  **Either order with 1120 and 2362:** if both are done, the part ships
  a `camera.ron` that follows the player; if not, its rooms are the size
  of the screen with a cut at the edge, as 3610's are, and this ticket
  adds the camera to the part.
- The `side-view` answer in `docs/modules.ron` set to ready, and
  `docs/guides/side-view.md` written in full (ADR-0009 §5). **From 2004
  (done):** it is a planned page now: replace it, with its facts under
  the title (`docs/guides/README.md`, *Each guide*) set to
  `- **Status:** ready`, and move it under *Built* in the README;
  `cargo xtask check-modules` checks it.
- **Either order with 2775 (parked):** if 2775 is done, the `when` of
  its `local-players-split` and `local-players-shared` parts also holds
  on a `stage-side-view` stage, and a test makes a two-player side-view
  game and runs its two-pad Harness test. If not, nothing to do (2775
  does it).
- Its acceptance: `shuyi new <dir> --template side-view` builds and
  `shuyi verify` passes; the controller's tests pass at the exact step
  limits of coyote time and of the jump buffer; a scripted run clears a
  gap with a jump pressed one step before landing; and its replay hash is
  the same across runs and on wasm32.
- **Its hold.** `D-2026-12-16.3` keeps the guides' planned directions
  waiting, side view among them, and `D-2026-12-21.3`, which starts
  real-time work after 0.1.0, doesn't name 1127. `docs/ROADMAP.md`'s
  table of kinds of game does put platformers "after 0.1.0". Ask Nick
  (`ask-nick`) whether side view starts after 0.1.0 as top-down does.
  Without his yes, the new ticket has the `Parked:` form.

The PR that writes it points at it 2124, 2775, 3610, 4164 and 1126
(their clauses), 2704's `blocked_by`, and 2899's Out line on coyote time
and one-way platforms. 2317 and `evals/tasks/platformer.ron` keep naming
this ticket: both need the example.

**In (this ticket, the example):**
- Parallax: several world layers (1120) with factors under ½, and a
  backdrop that repeats sideways, laid out by 2338's `tiled_sprites`
  (its tiles mapped into world items, the origin moving with the
  layer's camera), not a repeat of its own.
- Example `examples/platformer/`, on the kit part's controller and
  marker, with no movement code of its own: an animated player (1123),
  coins, a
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
  the guide (the kit part's ticket);
- slopes, unless the example needs them;
- enemies with AI beyond walking back and forth;
- moving platforms that carry the player (a moving solid that pushes
  and carries 1122's movers, following a 2122 curve): a ticket of its
  own when a level needs one.

## Implementation steps

1. Check that the kit part's ticket is done and in `blocked_by`.
2. Add parallax repeat with 2338's `tiled_sprites`.
3. Build the example, its tests, CI and Pages.
4. Give the `stage-side-view` part its `camera.ron`, if it has none.

## Acceptance criteria

- [ ] The kit part shipped in its own ticket, and the example has no
      movement rules of its own.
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

---
id: "3618"
title: "The platformer controller and the `stage-side-view` template part"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122", "2787"]
nick_input: none
completed:
---

# 3618 — The platformer controller and the `stage-side-view` template part

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game, which this controller moves. That answer is what the hold below waited for.

## Context

Split out of 1127 on 2026-12-31, as its audit of 2026-12-22 asked. 1127's
example needs maps, clips, cameras, typed objects and the tile painter.
The controller, the `SideView` marker and the template part need only
1122's movers and 2787's `time` question. 3610 and 1125 split the
top-down half the same way.

It covers ADR-0003 §6 (`SideView`) and ADR-0004 §4. Platformers live or
die by how the controller feels:

- gravity;
- variable jump height;
- coyote time (a jump still works a few steps after leaving a ledge);
- a jump buffer (a press just before landing still jumps);
- one-way platforms.

All of it goes in `Fx` on 1122's pixel-stepping movers, with every number
in data.

**Its hold.** `D-2026-12-16.3` kept the guides' planned directions
waiting, side view among them. Nick's choice of the 0.3.0 demo starts
this one.

## Nick input

None.

## Scope

**In:**
- `shuyi_core::controllers::platformer`: the rules above, plus wall-slide
  as an option, with the numbers in RON. Coyote time and the jump buffer
  are `shuyi_core::timer::Countdown` values counted in steps (2115), and
  their lengths in the RON may be given in milliseconds and turned into
  steps with `steps_from_ms` at load.
  - **Either order with 3610:** if 3610 is done, the module `controllers`
    is there; if not, make it (3610 adds `top_down` beside it).
  - **Either order with 4164:** if 4164 is done, they are its `Grace` and
    `ActionBuffer` instead; if not, 4164 moves them, with the tests here
    unchanged.
- **Ground, wall and ledge checks. Either order with 2124:** if 2124 is
  done, the ground and wall checks call `Mover::probe_y` and `probe_x` (a
  dry run of `move_y` and `move_x` on a copy, so a check and a move always
  agree); if not, the checks move a copy of the mover by one pixel, and
  2124 changes them to the probes with the tests unchanged.
- **The `SideView` perspective marker** (ADR-0009 §3). **From 2184
  (done):** a unit struct in `shuyi_core::perspective` implementing
  `Perspective` (`NAME` `side-view`, its catalog id), listed in
  `tools/exhaustive.ron` beside `TopDownGrid`, with its projection as its
  `Perspective2d` impl in `shuyi_ui::frame::perspective`. The controller
  works with `SideView` only, and a `compile_fail` doc test shows that it
  can't be used in a `TopDown` stage.
  **Either order with 1126:** if 1126 is done, the marker uses the
  side-view projection it added; if not, add the variant `SideView` to
  `shuyi_ui::grid::Projection` (`#[non_exhaustive]` today, with `TopDown`
  alone), with its arms in `place` and `tile_at` and their tests, and 1126
  uses it.
- **The part `stage-side-view`** of the built-in template, on 2787's
  `time: ticks` answer (**from 2503, done**; `docs/templates.md`,
  *Stages*): a room read from a `.map` file, with the controller, generic
  over `SideView`, and its test; `side-view` in `template.ron`'s
  `short_names`. CI's `perspectives` job then builds its pairs. If 1120
  and 2362 are both done, the part ships a `camera.ron` that follows the
  player. If not, its rooms are the size of the screen with a cut at the
  edge, as 3610's are, and 1127 adds the camera to the part.
- **The catalog and the guide:** the `side-view` answer in
  `docs/modules.ron` set to ready, and `docs/guides/side-view.md` written
  in full (ADR-0009 §5). **From 2004 (done):** it is a planned page now:
  replace it, with its facts under the title (`docs/guides/README.md`,
  *Each guide*) set to `- **Status:** ready`, and move it under *Built* in
  the README; `cargo xtask check-modules` checks it.
- **Either order with 2775 (parked):** if 2775 is done, the `when` of its
  `local-players-split` and `local-players-shared` parts also holds on a
  `stage-side-view` stage, and a test makes a two-player side-view game
  and runs its two-pad Harness test; if not, nothing to do (2775 does it).

**Out (do not do):**
- the example, parallax and level files made in Tiled (1127);
- slopes, and moving platforms that carry the player;
- hits, foes and shots (2185, 2186).

**Estimated size:** about 1,300 lines (code 500, tests 450, docs 350).

**Split:** past 1,000 lines, split off the template part and the guide into a new ticket; the controller and the marker stay.

## Implementation steps

1. The marker and its projection, with the `compile_fail` test.
2. The controller over 1122's `Mover`, each number read from RON.
3. The template part, its room, its Harness test and its replay test.
4. The guide, the catalog's row and the stage-field skill's section.

## Acceptance criteria

- [ ] The controller's tests pass at the exact step limits of coyote time
      and of the jump buffer: the last step that jumps, and the first that
      doesn't.
- [ ] A scripted run clears a gap with a jump pressed one step before
      landing.
- [ ] The run's replay hash is the same across runs and on wasm32.
- [ ] `shuyi new <dir> --template side-view` builds, and `shuyi verify`
      passes in it.
- [ ] `cargo xtask check-modules` passes with the guide marked ready.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each rule at its step limits; one-way platforms from below, above
  and the side.
- Property: a controlled mover never ends inside a solid tile.
- Integration: the template part's Harness and replay tests.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

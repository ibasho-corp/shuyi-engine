---
id: "1119"
title: "Real time: 2137's example sim moves onto fixed point with inertia, and the stage-field skill teaches it"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["game#1131", "2116", "2137", "2139", "2170", "2005"]
nick_input: none
completed:
---

# 1119 — 2137's example sim on fixed point, and the stage-field skill

> **Unparked** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.3): real-time work starts once 0.1.0 is out. It no longer waits for Shuyi Crew and Shuyi Studio. 2005 in `blocked_by` holds it until then.

## Context

ADR-0003 §2–§4. Top-down free movement, side-scrolling and real-time
isometric games need a simulation that steps in time. To keep what
makes this codebase fast to work in (replays, headless tests, bots, and
later rollback networking, ADR-0006), the step is fixed (60 a second),
numbers are integer fixed-point, and a run is its seed plus its inputs.

**Split on 2026-10-30** (`docs/decisions.md`): `shuyi_core::tick`
(`TickSim`, `TickInput`, `TickRecord`, `replay`), `TickDriver` with its
input latch, and the example sim went to 2137, which snake (2739) and
the maze chase (2776) build on. Their grids step in tiles and need
neither of what is left here: positions in fixed point, and an arena of
entities. Free movement, collision (1122) and the platformer (1127) do.
They need 2137, 2139 and 2170, all done, and not this ticket: no ticket
waits for it.

**Split again on 2026-11-23** (the blind-spot audit): the numbers and
the arena went to 2139 (in the first release), which gathers `Fx`, `FxVec2`,
`FxRect`, `Angle`'s `Fx` sine and cosine, square roots, lengths,
`Lerp` for `Fx` and `FxVec2`, and `Arena<T>` into one ticket. 2139
wrote the numbers and split the arena off into 2170 (also in the first
release). What is left here is using them: 2137's example sim on `FxVec2`, and the
`shuyi-stage-field` skill.

It needs the engine's code in this repository (the game's ticket 1131).

**From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
amends ADR-0003 §4: the arena stays the default store of a tick stage,
and `shuyi-ecs` (2107, 2108) is an opt-in module, after the MVP; the
arena (2170) is in the first release (Nick, 2026-12-01). That changes nothing here: kits name no store
(its §4), so nothing built before 2170 is rewritten for the arena, and
the example sim keeps its state in plain structs.

The audit of 2026-12-22 proposes to close this ticket: its one job left
rewrites a test fixture, and no game sees it. The dot
(`shuyi_core::toy::Dot`) is built for the engine's tests, behind the
`toy` feature. What the rewrite would show is there already or has an
owner:

- a speed slowed by friction stops the same way in both directions:
  tested on `FxVec2::scale_toward_zero` in `crates/core/src/fx/tests.rs`;
- how to use it: step 3 of the `shuyi-stage-field` skill;
- a mover with acceleration and friction that a game can use: 3610's
  controller, with a property test that it stops alike both ways.

The PR that closes it is this ticket's own, `[1119] …`, since a
ticket-only PR can't touch the skill. It moves the file to `done/` with
each criterion `(not done: dropped, <why>)`, and in the same PR:

- `skills/shuyi-stage-field/SKILL.md`'s `waits_for` drops 1119;
- the clauses with 1119 go from 1122, 2122, 2123 and 2899, and 1122's
  quote of `waits_for` follows. 1122's dot keeps whole pixels and hands
  them to the mover as `Fx`;
- 1147 names 2137, not 1119, for the rule that events are handed on once;
- the comment in `crates/assets/src/message.rs` ("fixed-point numbers
  come with 1119") and the rows of `docs/ROADMAP.md` stop naming it as
  work to come.

`D-2026-12-21.3` names 1119 among the unparked tickets. Dropping it as
not needed is a technical choice, so the completion notes say it.

Amended 2026-12-22 (audit): proposed for closing, with what the closing PR changes.

## Nick input

None (technical). Scheduling: see above.

## Scope

**In:**
- **From 2139 (done):** `Fx`, `FxVec2`, `FxRect`, `Angle`'s `Fx`
  sine and cosine and `Lerp` for both are in `shuyi_core` (ADR-0191),
  and `Arena<T>` is 2170's (a blocker). This ticket uses them.
- **2137's example sim moves onto `Fx`:** the dot's position and
  velocity become `FxVec2`, with inertia (it slows down when let go
  rather than stopping). Its golden table
  (`crates/core/tests/golden/tick.ron`) is regenerated in this PR, and
  the Completion notes say so (a `Breaking:` line if 2137's table was
  public by then, ADR-0038).
- **From 2172 (done):** the dot's inertia slows its velocity with
  `FxVec2::scale_toward_zero`, not `*` (which floors, so a speed of −1
  raw never stops; ADR-0199), and a unit test checks it stops when let
  go moving left and moving up.
- **The skill pack. From 1134 (done):**
  `skills/shuyi-stage-field/SKILL.md` lists 1119 in its `waits_for`,
  and `check-skills` fails once this ticket is in `done/`: drop 1119
  from that list. If that empties the list, write the skill's worked
  example, `skills/shuyi-stage-field/example.ron`, which CI's `skills`
  job runs on a fresh `shuyi new` game. **Either order with 2899:** if
  2899 is done, that example is there: extend it; if not, nothing to do.
- **From 2877 (done):** the `shuyi-stage-field` skill already teaches
  `Fx`, `FxVec2`, `FxRect`, `Angle` and `Arena` (its *What exists
  today*, and steps 3 and 4; 2137 taught fixed steps, `TickSim`,
  records, `replay` and `TickDriver`): teach only the example sim's
  inertia there.
- **Either order with 1122, 2122 and 2123:** each adds to the same
  example dot (1122 a room, 2122 a second dot on a curve, 2123 a
  hit-stop at the edge). If one of them is done, keep what it added and
  move it onto `FxVec2` with the dot; if not, nothing to do (that ticket
  adds its part to the dot as it finds it).

**Out (do not do):**
- `Fx`, `FxVec2`, `FxRect`, angles, square roots, `Lerp` for `Fx` and
  their golden table `fx.ron` (2139, done); `Arena<T>` (2170);
- `shuyi_core::tick`, `TickDriver` and its latch, the debug view's and
  debug commands' tick parts, and the ECS note: 2137;
- collision (1122);
- world layers (1120);
- networking;
- thousands of units (2705 measures an arena against columns and an
  ECS for the real-time strategy module, ADR-0015 §3);
- an ECS stage (2107, 2108, opt-in, ADR-0189);
- timers: `shuyi_core::timer` (2115).

**Estimated size:** about 400 lines (code 120, tests 100, docs 180).

## Implementation steps

1. Move 2137's example sim onto `FxVec2`, with inertia, and regenerate
   its table.
2. The skill pack, and the book (2802), or a `Book:` line.

## Acceptance criteria

- [ ] The example record's hashes match the regenerated `tick.ron` in
      CI's `test` and `determinism` jobs (x64, ARM64, wasm32).
- [ ] The example dot slows down when let go rather than stopping (a
      unit test).
- [ ] The `shuyi-stage-field` skill no longer waits for 1119, and
      `check-skills` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the example dot's inertia.
- Golden: the example sim's table on `Fx`.

## Completion notes

---
id: "4317"
title: "A steady 60 fps frame runs exactly one fixed step, whatever millisecond the game started on"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/platform/src/tick.rs", "crates/platform/src/app.rs"]
---

# 4317 — A steady 60 fps frame runs one step

## Context

Found by the system audit of 2026-12-21.

A real-time game steps 60 times a second. On a 60 Hz screen each frame
should run one step. Today a run can go 0, 1, 2, 0, 1, 2 for as long as
it lasts, so everything that moves judders.

`Clock::at` (`crates/platform/src/app.rs`) hands `TickClock` the
difference of two whole-millisecond times. A 60 Hz screen gives 16, 17
and 17 ms in turn. `TickClock` (`crates/platform/src/tick.rs:20`) starts
owing no time, so 16 ms is just short of a step (0 steps), 17 more just
passes one (1), and the next 17 passes two (2). Its own test accepts
that: `whole_milliseconds_add_up_to_sixty_steps_a_second` asserts
`s <= 2`.

The audit ran the arithmetic over 100 random starts of 60 seconds, with
0.3 ms of jitter. Nobody measured it on a real screen.

| Screen | Wrong frames today | Starting a quarter step in |
| ------ | ------------------ | -------------------------- |
| 60.0 Hz | 33% on average | 0% |
| 60.003 Hz | 12% | 0% |
| 59.94 Hz | not run | 2.2% |

## Nick input

None.

## Scope

**In:**
- `TickClock` starts, and starts again after `reset`, a quarter of a step
  in, so a steady frame never lands on a step's edge.
- The old test asserts `s == 1`. The tests that count on starting at 0
  say what they now start from.
- A small hysteresis if it brings 59.94 and 60.02 Hz to no wrong frames
  and stays a few lines. Else leave it out and say so.
- **Either order with 2361:** if 2361 is done, its overstep reads a clock
  that starts at a quarter, so its first-frame and after-reset values
  change here; if not, 2361 writes them from a quarter.
- **Either order with 2123:** if 2123 is done, the quarter is of real
  time, before the game's speed is applied, and its tests start from it;
  if not, 2123 does the same when it lands.

**Out (do not do):**
- Drawing between two steps (2361).
- The web's clock source (3068).
- The four-step cap, and the simulation rate.

**Estimated size:** about 120 lines (code 20, tests 100).

## Acceptance criteria

- [ ] 16, 17, 17 ms repeated gives 1 step on every frame, from any start.
- [ ] Total steps stay within one of the time passed times 60.
- [ ] A late frame still runs at most four steps and drops the rest.
- [ ] Recorded sessions play back the same: a record holds its frames'
      steps, and the notes name the test that shows it.
- [ ] The notes have a `Behaviour:` line: a game's first step comes a
      quarter step sooner.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The guard, a property test over the start's phase, whole-millisecond
  times and 0.3 ms of jitter. At 60 Hz every frame runs 1 step. At
  120 Hz every pair runs 1. At 59.94 and 60.02 Hz at most 3% of frames
  differ (or none, with the hysteresis).
- The same through `Clock::at`, once, so the rounding to milliseconds is
  the real one.

## Completion notes

*(Filled in by the session that completes the ticket.)*

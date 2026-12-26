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

**The quarter alone isn't enough.** After a load, a resume or a regained
focus, `Clock::restart` forgets the last frame's time, and the next
frame's becomes the origin, however late it is. Say it is 4.2 ms late and
the ones after it are on the beat. The next frame then brings 12.5 ms,
0.75 of a step, and 0.25 + 0.75 = 1: the step's edge, where the rounding
to milliseconds decides between 0, 1 and 2 steps for the rest of the run.
About 2 ms of the 16.7 a first frame can be late do this, 1 start in 8 if
the lateness were uniform. How late first frames really are was not
measured. So the clock must also hold on to a steady beat.

A trap: `App` builds `Clock::default()`, and `TickClock` derives
`Default`, so a quarter set only in `new` and `reset` never reaches a
game's first run.

Amended 2026-12-22 (audit): the hysteresis is the fix and not an option, since a late first frame puts the clock on a step's edge.

## Nick input

None.

## Scope

**In:**
- `TickClock` starts, and starts again after `reset`, a quarter of a step
  in. `Default` is written by hand through `new`.
- **It holds a steady beat.** When a frame's time is within 2 ms of a
  whole number of steps, 1 to `MAX_STEPS`, it runs that many, as long as
  what is then owed stays within 0.15 of a step outside 0 to 1. Any other
  frame runs the whole steps owed, as today, and none when less than 0 is
  owed. So `owed` is signed. No time is dropped: a step runs a little
  early or late. A real drift (59.94 Hz) then costs one odd frame each
  time it has passed a whole step, about 1 in 1 000.
- The old test asserts `s == 1`. The tests that count on starting at 0
  say what they now start from.
- `TickClock`'s doc says what this doesn't cover: on a screen faster than
  about 68 Hz no frame is near a whole step, so at 120 Hz a late first
  frame can still sit on an edge.
- **Either order with 2361:** if 2361 is done, its overstep reads a clock
  that starts at a quarter and may owe less than 0 or more than a step:
  its first-frame and after-reset values change here, and it is clamped
  to 0 and 999; if not, 2361 writes them so.
- **Either order with 2123:** if 2123 is done, the quarter and the margin
  are parts of its `STEP`, and "near a whole number of steps" is asked of
  the time after the speed is applied (2 steps at `DOUBLE`; at `HALF` a
  60 Hz frame is never near one); if not, 2123 does the same when it
  lands.

**Out (do not do):**
- Drawing between two steps (2361).
- The web's clock source (3068).
- The four-step cap, and the simulation rate.
- A steady beat on screens faster than 68 Hz.

**Estimated size:** about 170 lines (code 45, tests 125).

## Acceptance criteria

- [ ] 16, 17, 17 ms repeated gives 1 step on every frame, from any start.
- [ ] After a first frame late by each whole millisecond from 0 to 16,
      then a steady 60 Hz with 0.3 ms of jitter, every frame after the
      first two runs 1 step. So it is from `Clock::default()` and after
      `restart()`.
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
  120 Hz, with the first frame on the beat, every pair runs 1. At 59.94
  and 60.02 Hz at most 0.2% of frames differ, over at least 10 000.
- The late first frame through `Clock::at`, from `Clock::default()`, so
  the rounding to milliseconds is the real one and a derived `Default`
  fails it.
- Unit: a frame of no time while less than 0 is owed runs no step.

## Completion notes

*(Filled in by the session that completes the ticket.)*

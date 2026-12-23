---
id: "4336"
title: "A tick game's record ends with the step that panicked, and Snake and Trails put theirs in a crash report"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/tick.rs", "examples/snake/src/lib.rs", "examples/trails/src/lib.rs", "docs/crash-reports.md", "skills/shuyi-debug-replay/SKILL.md"]
---

# 4336 — A tick game's record ends with the step that panicked

## Context

Found by the audit of 2026-12-22, by two auditors on their own, by reading
the code. Not run.

**The step that panics is never in the record.** `TickDriver::update`
(`crates/ui/src/tick.rs:315`) calls `sim.step(&tick)` and pushes the input
into the record after it returns. When the rules panic, the record stops
one step short. Its replay plays every good step to the end and shows
nothing wrong.

Turn games guard against this. Hello, Grid's stage sets `pending` before it
applies a command, and its record holds it. ADR-0079 §4 and
`docs/crash-reports.md` (*The game's record*) promise it for turn games
only, and the `shuyi-debug-replay` skill promises it for every record.

**Neither tick example gives a record.** Snake and Trails both build
`TickDriver::new().recording(…)` and have `Stage::record()`
(`examples/snake/src/screens.rs:256`, `examples/trails/src/screens.rs:309`),
but their `game()` never calls `BasicGame::crash_record`. So
`shuyi replay --crash` on one of their reports answers `SH3019`, and a game
copied from Snake has the same gap.

**The last time:** 3094 (done) gave the grid template's game its crash
record. It covered the turn path alone.

- **Either order with 4078** (`replay` stops at a tick game's panicking
  step): if 4078 is done, the test below replays the record through
  `replay --crash` and expects its panic at the last step; if not, it
  catches the panic of a plain replay in the test itself, and 4078 adds
  the case through `replay --crash`. Until 4078 lands, `replay --crash` on
  such a record ends the tool program, where today it plays clean and says
  nothing: say so in the notes.

## Nick input

None.

## Scope

**In:**
- `TickDriver::update` pushes the step's input into the record before
  `sim.step`. While recording, step from the record's last run
  (`record.runs().last()`), so no input is cloned; without a record, step
  from the input itself.
- `steps` still counts only the steps that returned. After a panic a game
  caught itself, the record is one step longer than `steps`. Say it in
  `TickDriver`'s docs, and test that `rewind_to` then forgets that step.
- Snake and Trails give `BasicGame::crash_record` a function that writes
  the open stage's `TickRecord` as RON, and `None` with no stage open, as
  `BasicTools::replay` reads it.
- `docs/crash-reports.md` (*The game's record*, and *Replaying it*, which
  names `replay::turns` alone) and the skill's *From a crash report* say
  what a tick game does. A `Behaviour:` line.

**Out (do not do):**
- `play_tick_try` (`crates/core/src/bots/playtest/ticks.rs:86`) has the
  same order, but its record is a local that a panic loses either way. The
  seed and the command that plays that try alone are 4078's.
- The arcade template's `crash_record` (2787 does it).
- `crash_record_in_release` for the examples. A release build adds no
  record unless a game asks (ADR-0094), and theirs don't.
- The web: a panic aborts there, so a web report has no record.

## Implementation steps

1. Write the failing test in `crates/ui/src/tick/tests.rs`: a simulation
   that panics at step 40, stepped under `catch_unwind` by a recording
   driver, leaves a record of 40 steps.
2. Change `TickDriver::update`.
3. The two examples' hooks, each with a test like the grid template's
   `a_crash_record_holds_the_commands_taken_and_the_pending_one_and_replays`:
   none on the title, and on a stage a text that reads back as the
   stage's record.
4. The docs and the skill.

## Acceptance criteria

- [ ] **Guard:** the test of step 1. Replayed, that record panics at step
      40 with the same message.
- [ ] A frame that is due three steps and panics in the second leaves both
      in the record, and not the third.
- [ ] A run with no panic records the same bytes as before: the examples'
      committed records and goldens don't change.
- [ ] `App::crash_record` on Snake and on Trails with a stage open gives
      text that `ron` reads as a `TickRecord`; on the title it gives
      `None`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the panicking simulation at its first step, at step 40 and in the
  middle of a frame of several steps; a rewind after it.
- Integration: the two examples' records.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "3616"
title: "TimedTurns drives a turn game's time as one advance command a frame, a long one spread over frames"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 3616 — TimedTurns drives a turn game's time as one advance command a frame, a long one spread over frames

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game on the
   turn path, whose time moves on its own. Split off 3613, as its
   **Split:** line said; 3613 built the bounded history.
2. **The job:** a turn game whose time moves by itself needs no
   hand-written glue from frames to commands.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a time-driven turn game writes the same glue
   each time: read the frame's steps (`FrameInput::ticks()`,
   `crates/ui/src/input/frame.rs`) and send the game's advance command,
   while clicks send other commands between. The tick path has
   `TickDriver` (`crates/ui/src/tick.rs`) for its frames; the turn path
   has nothing like it.
   Hours at once are worse. One command for a night away freezes the
   frame that applies it. Wurmvor Idle's `crates/game/src/session/mod.rs`
   sends `CatchUp` commands of `SLICE_STEPS = 36_000` steps (ten
   minutes) until about 8 ms of the frame are used (`WORK_MS`), one a
   frame where there is no clock, and holds the live ticks meanwhile
   (`Session::frame_with`, whose `more` closure is asked before each
   further slice). Its `engine-notes.md` lists "No catch-up runner for
   hours of simulated time".
5. **An example from another genre:** a real-time-with-pause management
   game on the turn path; a long strategy campaign with a turn timer.

## Nick input

None.

## Open questions

- Q1 [technical] What does `TimedTurns` own? | default: no history; the sink and the merged record | settled by agent: Scope, *TimedTurns*
- Q2 [technical] (needs Q1) Is only the record merged? | default: yes, checked by a test assertion | settled by agent: Scope, *TimedTurns*
- Q3 [technical] How does the budget reach `TimedTurns` from the backend? `Ctx::clock_ms` is the frame's clock and stands still inside an update. | default: the backend hands screens a "time left this frame" question, absent in the Harness, tools and replays | settled by agent: ADR-0290, and Scope, *TimedTurns*

## Scope

**In:**

**TimedTurns**, `shuyi_ui::TimedTurns<R>`, beside `TickDriver`:

- built from `fn(steps: u32) -> R::Command`, it applies one advance
  command each frame with `FrameInput::ticks() > 0`;
- consecutive advances merge in its record, through a game-given
  `merge(a, b) -> Option<R::Command>` (`None`: keep both). A merged
  record replays to the same final hash as the unmerged run;
- commands from clicks pass through between advances, in order;
- **a long advance is spent over frames.** The game hands it the steps
  owed (2794's `AwayFor`, say) and a slice size. Each frame it applies
  slices until a time budget is used, and always at least one. With no
  clock (the Harness, tools, a replay) it applies one slice a frame, so
  those runs stay exact. Live ticks wait until the owed steps are
  spent. It reports the steps done and the total, for a progress bar.
  The budget is measured by the backend, never by the rules:
  `Platform::work_slice` gives a length and a clock, `App` hands them to the
  context in a run neither recorded nor hashed (as `load_slice`, ADR-0097
  §4), and a screen passes `Ctx::work_time()` to `TimedTurns::update`
  (ADR-0290);
- it owns no history: it turns frames into commands for the game's
  command sink and keeps the merged record. The live state is applied
  each frame, and a debug assertion checks the merged record's replay
  hash in tests. A game that wants an undo pushes the same commands to
  3613's `BoundedHistory`.

New public types follow ADR-0039.

**Out (do not do):**
- The bounded history: 3613 (done).
- Command sims on the tick path (2706).
- Game speed (2123).
- Rewinding a session (2357): sessions are frame records.
- Turn games' replay through `BasicTools` (3762).

**Estimated size:** about 900 lines (code 350, tests 400, docs 150).

## Implementation steps

1. Read `TickDriver`, `FrameInput::ticks` and Wurmvor Idle's
   `session/mod.rs`. Settle Q3 in this ticket's text.
2. Write `TimedTurns`: the advance each frame, the clicks between, the
   merged record.
3. Add the long advance: the steps owed, the slices, the budget, the
   progress.
4. Add its Harness tests, and a section "A turn game driven by time" in
   the book (chapter 5 is at its cap in `tools/book-budget.ron`: a page
   with room, or words moved).

## Acceptance criteria

- [x] A `TimedTurns` record with merged advances replays to the same final hash as the unmerged run.
- [x] A click's command between two advances is applied between them, in order (Harness test).
- [x] On a fixture whose advances add up, 24 hours owed, cut into slices of any size, ends at the same hash as one advance of 24 hours (property test).
- [x] While steps are owed, no live tick is applied, and done and total are read each frame (Harness test).
- [x] With no clock, one slice is applied a frame; with one, slices stop once the budget is used, and at least one is applied.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: an advance only on a frame with ticks; a merge refused (`None`);
  the budget used up at once, and never.
- Property: merge equivalence of replays; slices of any size.
- Integration: a Harness test of `TimedTurns` with clicks between
  advances, and with steps owed.

## Completion notes

`shuyi_ui::TimedTurns<R>` (`timed_turns.rs`) sends one advance command a
frame with steps due, the player's commands between (`send`), and the steps
owed (`owe`) in slices, with `catching_up`'s done and total for a bar. Each
command goes to a closure of the game's, so the game keeps its state and
its history. `shuyi_ui::work` holds `WorkSlice`, the platform's length and
clock, and `WorkTime`, what a screen asks between two slices
(`Ctx::work_time`). `Platform::work_slice` is provided, none by default;
`shuyi-app` gives 8 ms. ADR-0290.

Deviations:

- Q3 is settled as its default says, with ADR-0097's rule for a load: a run
  recorded or hashed gets no time. `shuyi-app` records every run with debug
  tools on, so a debug build catches up one slice a frame.
- The slice size is set when `TimedTurns` is built (`with_slice`, ten
  minutes unless the game says), not handed over with the steps: two numbers
  side by side are easily swapped.
- The merged record's check is a method a test calls, `check_record(start,
  live)`, which does nothing in a build without debug assertions:
  `TimedTurns` holds no state to replay from by itself.
- Live steps that waited are not lost: they join the first advance after the
  owed steps. `steps_left` counts them, for a save written meanwhile.
- An advance the rules refuse drops the steps owed and waiting, and
  `TimedFrame::refused` says why: a game that ended would try for ever.
- The record is kept only when asked (`recording`), and `take_record` hands
  it over and goes on, for a game played for months.
- The book's chapter 5 stays under its cap: a few sentences beside the new
  section are shorter.

No break. The game's code was searched for `work_slice`, `timed_turns` and
`impl Platform for` (no hit): it writes no backend, and the new method has a
default.

It counts about 1,220 lines: past 1,000, it would split between `work.rs` with
the platform's part and `timed_turns.rs`, which needs it.

Skills: `shuyi-test` names `TimedTurns` beside the time away.

Also here, as it failed this pull request on macOS: a new game's
`scripts/gate.sh` strips colors without `sed -i` or `\x1b`, which macOS's
`sed` refuses. `main` had it from 3445 on, whose two tests in
`crates/cli/tests/it/private_pins.rs` are the guard: they run the script.

`main`'s `shuyi-screen` skill was over its size cap once 4651 landed
(`check-context`), which failed this pull request too: its costly pictures,
half-size frames and profile files moved to the skill's `references/`.

Coordinated: none told, as the course's conductor asked its workers to send
no messages.

Follow-ups: none

# ADR-0290: A turn game's time by one advance command a frame, and long work timed by the backend, never in a recorded run

- **Status:** Accepted
- **Date:** 2026-12-31
- **Related tickets:** 3616 (this), 3613 (the bounded history), 2794 (the
  time away), 3614 (the idle template part)
- **Extends:** ADR-0024 (a provided `Platform` method for the time a frame
  has for long work); ADR-0275 (the hours away spent in slices)
- **Governs:** `crates/ui/src/timed_turns.rs`, `crates/ui/src/work.rs`,
  `crates/platform/src/platform.rs`, `crates/platform/src/app.rs`

## Context

A turn game's state changes only by commands (ADR-0002), and an idle or a
management game's time moves by itself. Each such game wrote the same glue
from the frame's fixed steps to an advance command. A night away is harder:
one command for all of it can freeze its frame, so the hours are cut in
slices and spent until some of the frame is used.

How much is used is a question for a real clock. The rules read none, and
`Ctx::clock_ms` stands still inside an update. The one idle game on the
engine read the system's clock in its screen. A run that does so sends other
commands in other frames each time, so its session record doesn't play back.

A load in steps has the same problem and an answer (ADR-0097): the platform
gives a slice and a clock, and a recorded or hashed run takes none.

## Decision

1. **`shuyi_ui::TimedTurns<R>`** turns a frame's `FrameInput::ticks` into one
   advance command, made by the game's `fn(u32) -> R::Command`. It holds no
   state and no history of the game's: each command goes to a `sink` the game
   passes, which gives back what `TurnRules::apply` gives. The player's
   commands go through `send`, in order.
2. **Its record merges advances in a row**, by the game's `merge`, and only
   those it sent itself. The live state is stepped by each one as it comes.
   Rules whose advances don't add up replay a merged record to another state;
   `check_record` finds that in a game's tests.
3. **Steps owed are cut in slices** (`owe`, `with_slice`; ten minutes unless
   the game says). A frame sends at least one, and more while its `WorkTime`
   has some left. Live steps wait and join the first advance after.
4. **The backend measures.** `Platform::work_slice(&self) ->
   Option<WorkSlice>` is provided, `None` by default: a length and a
   `PerfClock`. `App` hands it to the context each frame, and a screen gets
   the time from `Ctx::work_time()`. `None` means one slice a frame.
   `shuyi-app` gives 8 ms.
5. **A recorded or hashed run gets none**, as for a load: where a slice ends
   depends on the clock, which a playback doesn't repeat. The Harness and the
   tools have none either, so every such run does the same work in the same
   frames.

## Consequences

- A screen may use `Ctx::work_time()` for other long work of its own cut in
  slices, with the same promise.
- `shuyi-app` records every run with debug tools on (ADR-0074), so a debug
  build catches up one slice a frame: a day in ten-minute slices takes 144
  frames, a little over two seconds. The slice, not the budget, is what a
  game tunes there.
- A slice longer than a frame still makes a long frame: it is the game's to
  pick.
- The Playdate's backend gives none until a game there needs it.

## Alternatives considered

- **The record holds how many slices each frame did.** A debug build would
  catch up at full speed, for a new field in every record and a count that
  the game's own loops would have to report. The precedent of a load is
  simpler, and a day is two seconds.
- **`App` runs the slices.** It would need the game's state and commands,
  which it doesn't know.
- **The budget as a time `TimedTurns` reads from the debug clock**
  (`Ctx::perf_now`). A release build has none, and a test that measures
  frames would change what the game does.
- **`TimedTurns` keeps the state, or a `History`.** A game chooses between
  `History`, `BoundedHistory` and none, and all three take a command.

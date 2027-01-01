---
id: "3386"
title: "A running game is told the wall time it did not step: a suspend, and a frame too late to catch up"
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

# 3386 — A running game is told the wall time it did not step

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game on the
   turn path, played on the desktop and the web, whose rules credit
   real time. The request is this engine ticket.
2. **The job:** a game that credits real time gets the time a laptop
   slept, a tab sat hidden or a frame stalled, as one fact it can turn
   into progress, without the engine running thousands of steps.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** the engine drops wall time on purpose today,
   so a sleep never becomes a burst of steps. On `SystemEvent::Resume`,
   `App::on_system_event` calls `self.clock.restart()`
   (`crates/platform/src/app.rs`, the `Resume` arm near line 1230).
   `TickClock::advance` (`crates/platform/src/tick.rs:36`) caps a frame
   at `MAX_STEPS = 4` and drops the rest. The test
   `suspended_ten_minutes_the_game_steps_at_most_once_after_resuming`
   (`crates/platform/src/app/tests.rs:197`) pins that. That is right for
   an action game. A game that credits real time can't get the time
   back: the core reads no clock (ADR-0002), so only the backend can
   measure it. 2794 hands the rules the time away at a save's load;
   nothing covers the time missed while the program runs.
5. **An example from another genre:** a farming game whose crops grow
   while the laptop sleeps; a management game's day clock; a mobile-style
   energy timer.

ADR-0003 (two kinds of simulation) and ADR-0024 §4 (App runs a frame,
time in milliseconds) are the rules this extends: steps stay capped,
and the missed time is a fact handed to the game.

**The frame clock doesn't count a sleep on Linux or macOS.**
`pacing::seconds()` (`crates/app/src/pacing.rs:340`) reads an `Instant`
on native. By std's documentation that is `CLOCK_MONOTONIC` on Linux and
`CLOCK_UPTIME_RAW` on macOS, which both stop while the machine sleeps:
an hour asleep reads as about nothing. On Windows, and with the web's
`Date.now()`, the sleep arrives as one late frame. No desktop or web
backend sends `Suspend` or `Resume` today (only `crates/playdate` does),
and tests that fake the time would pass all the same.

**Two more places drop time.** `App` restarts its clock on a `Resume`
even with no `Suspend` before it, and on `FocusGained` when the game was
paused for want of focus (`app.rs`, the `FocusGained` arm). A hidden tab
of a game that pauses in the background loses its time there.

**A covered screen would miss it.** `ScreenStack::update` updates only
the top screen (`crates/ui/src/screen.rs:431`). A laptop that sleeps with
a pause menu open would give its `Away` to the menu, and the screen below,
which credits the time, would never hear of it. Wurmvor Idle pushes a
pause menu and a credits screen over its world (the audit of 2026-12-22).

Amended 2026-12-22 (audit): a sleep is measured against the system's time, a bare `Resume` and a pause without focus are reported too, and a covered screen is given what arrived while it was covered.

## Nick input

None.

## Open questions

- Q1 [fact] Is 3067's clock there? | default: yes, done | settled by doc: `tickets/done/3067-*`
- Q2 [technical] Is `advance` public, so a new method is needed? | default: yes, add one beside it | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) Does the frame after `Resume` also report `LateFrame`? | default: no | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] What web gap counts as `LateFrame`? | default: any frame past `MAX_STEPS` steps | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] How is `Away` written in a record? | default: an additive optional field | settled by agent: Scope, *Settled by the cold read*
- Q6 [technical] What are the `away` step's unit and the refusal's code? | default: whole seconds; the next free `SH` code | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `shuyi-platform`: an `Away` fact (`#[non_exhaustive]`, ADR-0039:
  `ms: u64` and `cause: AwayCause`; `AwayCause` is `#[non_exhaustive]`
  with `Suspended`, `Unfocused` and `LateFrame`), measured by `App` from
  the frame clock (3067's pacer clock) plus the time slept:
  - `Suspended`: from `Suspend` to `Resume`; from the last frame to a
    `Resume` with no `Suspend` before it; and any time slept;
  - `Unfocused`: from the last frame that stepped to the `FocusGained`
    that ends a pause without focus;
  - `LateFrame`: the part of a late frame that `TickClock` drops past
    `MAX_STEPS`, summed until the next frame that steps fully.
- **The time slept** is a provided method of `Platform` (none by
  default) that `App` asks once a frame. The macroquad backend answers,
  on native, the change in `SystemTime` less the change in `Instant`
  since the last frame, when that is over 2 s, and never less than
  nothing. A small correction of the system's clock is therefore no
  sleep.
- Each stretch of time is counted once. When two causes end on one
  frame, `ms` is their sum and the cause is the first of the three in the
  order above.
- It reaches the top screen once, as `FrameInput::away() ->
  Option<Away>` (`crates/ui/src/input/frame.rs`), never as extra steps.
  `App`'s own behaviour is unchanged: it still restarts the clock and
  still caps steps.
- **A covered screen gets it later.** `ScreenStack` keeps, for each
  covered screen, the `Away` delivered while it was covered, in integers.
  On that screen's first update after it is on top again,
  `FrameInput::away()` gives it: `ms` summed, the cause the first of the
  three in the order above, as for one frame. Each covered screen gets its
  own total, once, nested covers included. It is worked out from the
  recorded `Away` facts and the stack, so a session record needs no more
  for it.
- **From 3043 (done):** a hidden web tab sends `Suspend` and `Resume`,
  which feed `Suspended`. A test shows a hidden tab gives one `Away` with
  that cause and no `LateFrame`, in each order of the focus events beside
  them.
- **Either order with 3068:** if 3068 is done, the web's frame clock is
  `performance.now()`, which may not count a sleep, so the backend
  answers the time slept there too, from the change in `Date.now()`; if
  not, the web needs nothing more, since its frame clock is `Date.now()`
  (3068 adds the web's time slept when it lands).
- **Either order with 3012:** if 3012 is done, its `Resume` with no
  `Suspend` gives one `Away`, tested on the backend's own gap rule; if
  not, nothing to do (`App` already reports a bare `Resume` when 3012
  lands).
- **From 2794 (done):** `AwayFor` at a load is in the book's *The time
  away* (`site/content/learn/book/saves-and-settings.md`, ADR-0275). The
  docs page "Time the game missed" covers both facts (`AwayFor` at load,
  `Away` while running), and the two link each other.
- **Either order with 2798:** if 2798 is done, its example adds `Away` to
  its gains; if not, nothing to do (2798 uses `Away` when it lands).
- Session records: the `Away` value is written in the frame's record
  (`crates/app/src/sessions*`), so a replay hands the game the same
  fact. A replay never reads the clock.
- Tests and tools: `Harness::away(Duration)` fakes it. A scripted step
  `away` (JSON `{ "away": N }`, seconds) is accepted by run, scene,
  verify, step and capture plans, and refused by the live link with a
  code.
- An ADR extending ADR-0003 and ADR-0024 §4.

- **Settled by the cold read:**
  - 3067 is done: `App` reads the pacer's clock, and this measures from it, plus the time slept.
  - `TickClock::advance` is public: add a method beside it that also returns the dropped remainder, and keep `advance` as it is (ADR-0038).
  - The `Resume` arm restarts the clock, so the first frame after it reports no `LateFrame`: the suspended time is reported once, as `Suspended`.
  - A web frame whose elapsed time passes `MAX_STEPS` steps after `FocusGained` counts as `LateFrame`, with no other threshold.
  - `Away` is an optional field of a frame's record, additive, read as absent from older records.
  - The plans' `away` takes whole seconds; the live link refuses it with the next free `SH` code, in `crates/cli/src/contract/codes.rs` with its page in `crates/cli/errors/`.

**Out (do not do):**
- Any change to how many steps a frame runs.
- Checks against clock cheating (a player's clock is their own): a clock
  set forward while the game runs looks like a sleep.
- A new `Suspend` or `Resume` from the desktop backend.
- Game speed (2123).
- A minimized desktop window's `Suspend` (3327, parked).
- Telling a covered screen the awake time whose steps ran on the screen
  above. It has `covered`, `uncovered` and `ctx`'s clock for that, and
  `Away` stays time that was not stepped.
- Letting a screen keep running under an overlay (2367 does it, parked).

**Estimated size:** about 1,600 lines (code 650, tests 750, docs 200).

**Split:** past 1,000 lines, split off the contract's `away` step (the
plans and the live link's refusal) into a new ticket.

## Implementation steps

1. Read `App::frame`, `App::on_system_event`, the clock, and
   `TickClock::advance` and its tests.
2. Add the method beside `TickClock::advance` that also returns the
   dropped remainder.
3. Add `Away` and `AwayCause`, and accumulate them in `App`, the
   `Resume` and `FocusGained` arms included. Add `Platform`'s time slept,
   and the macroquad backend's answer as a pure function of two pairs of
   clock readings, so a test can fake both clocks.
4. Expose `FrameInput::away`, write it in the session record, and
   replay it. Keep it for covered screens in
   `crates/ui/src/screen.rs`.
5. Add `Harness::away`, the plans' `away` step and the live link's
   refusal.
6. Write the ADR and the docs page "Time the game missed".

## Acceptance criteria

- [x] A Harness game suspended for 600 s gets exactly one `Away { ms: 600_000, cause: Suspended }` on the first frame after `Resume`, and that frame runs at most `MAX_STEPS` steps.
- [x] A single 2.5 s frame gives one `LateFrame` equal, to the millisecond, to 2.5 s less the time of the four steps run.
- [x] With two fake clocks, the frame clock standing still while the system's moves 600 s, the next frame gets one `Away { ms: 600_000, cause: Suspended }`; a system clock that moves 1 s, or back, gives none.
- [x] A `Resume` with no `Suspend`, 600 s after the last frame, gives one `Away` of 600 s with cause `Suspended`.
- [x] A game that pauses without focus gets one `Away` with cause `Unfocused` at `FocusGained`, for the time it was paused.
- [x] One real sleep of a few minutes on Linux or macOS gives the game its time (tried by hand, the system and the numbers in the completion notes; if no such machine is at hand, the notes say so).
- [x] A suspend of 600 s under an overlay reaches the screen below on its
      first update after it is uncovered, and is counted once.
- [x] With two screens pushed over one, an `Away` during each cover adds up
      to one total for the bottom screen, and the middle screen gets only
      what arrived while it was covered.
- [x] A session replay hands the game the same `Away` values and ends on the same hash.
- [ ] ~~`shuyi run --plan` with `{ "away": 3600 }` gives the game one `Away`; the live link refuses the step with its code.~~ (not done: moved to 4903)
- [ ] ~~A scenario in `play.ron` with an `away` step of an hour passes `shuyi verify`, and the game gets one `Away` there, so a game needs no debug switch of its own to test time away (the same game, now Tarrowby Idle, https://github.com/ibasho-corp/tarrowby-idle, keeps one for it, `docs/architecture.md`).~~ (not done: moved to 4903)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the remainder arithmetic at `MAX_STEPS` and one step past it.
- Property: for any frame times, sleeps, suspends and pauses, steps × the
  step's length, plus the reported missed time, plus the part of a step
  still owed (or dropped by a restart), equals the wall time. Compared in
  `TickClock`'s own units; `ms` is rounded once, when it is handed over.
- Integration: the Harness suspend test; a session replay; the plans'
  `away` step and the live link's refusal.

## Completion notes

Done on 2026-12-31. `App` adds up every stretch no step ran for, in the
tick clock's own units, and tells the screen on top once
(`FrameInput::away`), and a covered screen when it is on top again
([ADR-0308](../../docs/adr/0308-the-time-a-running-game-missed.md), which
has each platform's clock and what it counts while the machine sleeps).

**Deviations:**

- `Away` and `AwayCause` are in `shuyi-core`, beside `AwayFor`: `shuyi-ui`
  hands them to screens and can't see `shuyi-platform`, which re-exports them.
- A session record holds the time slept (`slept`, an optional field), not the
  `Away`. The playback's `App` works out the same `Away` from it, the frames'
  times and the system's events, with no clock.
- Late frames in a row are one `Away`, told at the next frame that isn't
  late, or after 60 in a row: a machine that is always late would never hear.
- A frame held by a suspend or a pause adds nothing to the tick clock. Its
  whole time is missed, and the part of a step owed before it is kept.
- A date set forward by over 2 s looks like a sleep, as **Out** says. A game's
  limit (`Away::limited_to`) holds it, and years overflow nothing.
- The plans' `away` step is 4903, split off at the **Split:** line.

**What only a real sleep would show** (no Linux or macOS machine was at
hand, and this one was not put to sleep): that the frame clock stops in a
sleep there, which the systems' pages say, and that a window's first frame
after it carries the time. By hand, on Linux or macOS: in a scratch game's
first screen, log `input.away()` whenever it is `Some`; run it in its window;
note the time and put the computer to sleep for five minutes; wake it. One
line should say `Suspended` and about 300,000 ms. On Windows the same gives
one line that says `LateFrame`.

No break: every public item is new, and `Platform::time_slept` has a default.
The game's code was searched for `TickClock`, `SystemEvent::Resume`,
`FrameInput::new`, `.resumed()` and `wall_time` (`gh search code`): it uses
`FrameInput::new`, whose signature is unchanged, and `.resumed()`, which this
leaves alone.

Behaviour: shuyi-platform: a frame's time spent suspended or paused without focus no longer adds to the part of a step owed, so the first frame after it may run its next step up to one step later or earlier.

Coordinated: none told, as the conductor said to send no messages; #1246 (4160) and #1269 (4634) touch `game.rs` and `backend.rs` too, and the later to land resolves a small conflict.

Size: 1,570 counted lines, finished and tested as one: the count, what tells it and the covered screens can't land apart, and the `away` step is split off.

Follow-ups: 4903

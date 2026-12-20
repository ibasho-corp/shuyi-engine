---
id: "3386"
title: "A running game is told the wall time it did not step: a suspend, and a frame too late to catch up"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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

## Nick input

None.

## Open questions

- Q1 [fact] Is 3067's clock there? | default: yes, done | settled by doc: `tickets/done/3067-*`
- Q2 [technical] Is `advance` public, so a new method is needed? | default: yes, add one beside it | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] (needs Q1) Does the frame after `Resume` also report `LateFrame`? | default: no | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] What web gap counts as `LateFrame` while 3043 is open? | default: any frame past `MAX_STEPS` steps | settled by agent: Scope, *Settled by the cold read*
- Q5 [fact] How is `Away` written in a record? | default: an additive optional field | settled by agent: Scope, *Settled by the cold read*
- Q6 [technical] What are the `away` step's unit and the refusal's code? | default: whole seconds; the next free `SH` code | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `shuyi-platform`: an `Away` fact (`#[non_exhaustive]`, ADR-0039:
  `ms: u64` and `cause: AwayCause`; `AwayCause` is `#[non_exhaustive]`
  with `Suspended` and `LateFrame`), measured by `App` from the
  backend's monotonic clock (3067's pacer clock):
  - from `Suspend` to `Resume`;
  - the part of a late frame that `TickClock` drops past `MAX_STEPS`,
    summed until the next frame that steps fully.
- It reaches the top screen once, as `FrameInput::away() ->
  Option<Away>` (`crates/ui/src/input/frame.rs`), never as extra steps.
  `App`'s own behaviour is unchanged: it still restarts the clock and
  still caps steps.
- **Either order with 3043:** if 3043 is done, its web `Suspend`/`Resume`
  pair (a hidden tab) feeds `Suspended`; if not, a frame gap seen after
  `FocusGained` on the web counts as `LateFrame`, and nothing more is
  needed when 3043 lands (its pair then reaches the `Suspended` arm on
  its own).
- **Either order with 2794:** if 2794 is done, the docs page "Time the
  game missed" covers both facts (`AwayFor` at load, `Away` while
  running) and 2794's example adds `Away` to its gains; if not,
  nothing to do (2794 links this page and uses `Away` when it lands).
- Session records: the `Away` value is written in the frame's record
  (`crates/app/src/sessions*`), so a replay hands the game the same
  fact. A replay never reads the clock.
- Tests and tools: `Harness::away(Duration)` fakes it. A scripted step
  `away` (JSON `{ "away": N }`, seconds) is accepted by run, scene,
  verify, step and capture plans, and refused by the live link with a
  code.
- An ADR extending ADR-0003 and ADR-0024 §4.

- **Settled by the cold read:**
  - 3067 is done: `App` reads the pacer's monotonic clock, and this measures from it.
  - `TickClock::advance` is public: add a method beside it that also returns the dropped remainder, and keep `advance` as it is (ADR-0038).
  - The `Resume` arm restarts the clock, so the first frame after it reports no `LateFrame`: the suspended time is reported once, as `Suspended`.
  - With 3043 open, a web frame whose elapsed time passes `MAX_STEPS` steps after `FocusGained` counts as `LateFrame`, with no other threshold.
  - `Away` is an optional field of a frame's record, additive, read as absent from older records.
  - The plans' `away` takes whole seconds; the live link refuses it with the next free `SH` code, in `crates/cli/src/contract/codes.rs` with its page in `crates/cli/errors/`.

**Out (do not do):**
- Any change to how many steps a frame runs.
- Checks against clock cheating (a player's clock is their own).
- Game speed (2123).
- A minimized desktop window's `Suspend` (3327, parked).

**Estimated size:** about 1,300 lines (code 550, tests 550, docs 200).

**Split:** past 1,000 lines, split off the contract's `away` step (the
plans and the live link's refusal) into a new ticket.

## Implementation steps

1. Read `App::frame`, `App::on_system_event`, the clock, and
   `TickClock::advance` and its tests.
2. Make `TickClock::advance` return the dropped remainder beside the
   steps (a new method if the signature is public, ADR-0038).
3. Add `Away` and `AwayCause`, and accumulate them in `App`.
4. Expose `FrameInput::away`, write it in the session record, and
   replay it.
5. Add `Harness::away`, the plans' `away` step and the live link's
   refusal.
6. Write the ADR and the docs page "Time the game missed".

## Acceptance criteria

- [ ] A Harness game suspended for 600 s gets exactly one `Away { ms: 600_000, cause: Suspended }` on the first frame after `Resume`, and that frame runs at most `MAX_STEPS` steps.
- [ ] A single 2.5 s frame gives one `LateFrame` equal, to the millisecond, to 2.5 s less the time of the four steps run.
- [ ] A session replay hands the game the same `Away` values and ends on the same hash.
- [ ] `shuyi run --plan` with `{ "away": 3600 }` gives the game one `Away`; the live link refuses the step with its code.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the remainder arithmetic at `MAX_STEPS` and one step past it.
- Property: for any frame times, steps × the step's length plus the
  reported missed time equals the wall time.
- Integration: the Harness suspend test; a session replay; the plans'
  `away` step and the live link's refusal.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

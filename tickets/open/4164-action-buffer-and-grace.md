---
id: "4164"
title: "Parked: An action buffer and a grace period for any tick game: a press a little early still counts, and so does one a little late"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: blocked
blocked_by: []
nick_input: none
completed:
---

# 4164 — An action buffer and a grace period

> **Parked** (the audit of 2026-12-21, under Nick's D-2026-12-16.3 and D-2026-12-16.6, `docs/decisions.md`): it was split off 2434, whose animation states (2104) the second parked. New genre and direction work waits until Shuyi Crew and Shuyi Studio are fully ready, and this is for action games. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

## Context

Split off 2434 by the audit of 2026-12-21. 2434 needs
animation states (2104). This half needs only the tick simulation, which is done
(2137, `crates/core/src/tick.rs`), so once unparked it can start first.

A game feels right when a press made a few steps too early still works,
and so does one made a few steps too late. Two tickets each plan it for
one kind of game: 1127 counts coyote time and a jump buffer for the
platformer with `shuyi_core::timer::Countdown`, and 2793 buffers a
fighter's motion inputs. A top-down action game or a brawler gets
neither, so its author writes one.

## Nick input

None.

## Scope

**In:**
- `ActionBuffer<A>` in `shuyi_core`, beside the tick simulation: a press
  is kept for a window counted in steps. The first state that accepts it
  takes it, and it is gone. A press that nobody takes is dropped at the end
  of its window. A new press of the same action starts the window again.
- `Grace`: a condition that stays true for a number of steps after it
  stops holding, such as "on the ground". Using it ends it.
- Both are plain data in the simulation's state. They clone, compare,
  hash, save and load, and hold no floats. They build on `Countdown`.
- Lengths may be written in milliseconds and turned into steps with
  `steps_from_ms`, as 1127 does.
- The example simulation in `crates/core/src/toy.rs`, or a small test
  simulation, uses both.
- **Either order with 1127:** if 1127 is done, its jump buffer and coyote
  time move onto these with its tests unchanged. If not, 1127 uses these.
- **Either order with 2793:** if 2793 is done, its input buffer keeps the
  move it recognised in an `ActionBuffer`. If not, 2793 does. Its motion
  patterns stay its own either way.
- **Either order with 2123 (parked):** if 2123 is done, a test shows that
  the buffer keeps counting through a `Freeze`, and a game can hold it
  still by not stepping it. If not, 2123 adds that test.

**Out (do not do):**
- Cancel windows on animation states, and the debug view of them: 2434.
- Motion patterns such as a quarter circle: 2793.
- Buffering in turn games, where every press is a command.

**Estimated size:** about 350 lines (code 120, tests 160, docs 70).

## Implementation steps

1. Read `timer.rs`, `tick.rs` and the clauses above.
2. The two types with their doc tests.
3. The use in a simulation, with a replay test.
4. The `shuyi-input` skill and the book's page on tick games.

## Acceptance criteria

- [ ] A press 3 steps before landing, with a window of 4, jumps on the
      landing step. With a window of 2 it does not.
- [ ] A press is taken once, even when two states would accept it.
- [ ] A jump 2 steps after leaving a ledge works with a grace of 3, and
      not with a grace of 1. A second jump in the same grace does not.
- [ ] A simulation holding both replays to the same hash, and a save in
      the middle of a window loads with the same steps left.
- [ ] `shuyi-core` still builds without `std` (CI's `no-std` job).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each window at its exact first and last step, and a window of 0.
- Property: for any presses and window, a press is taken at most once and
  never after its window.
- Integration: the simulation's replay.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*

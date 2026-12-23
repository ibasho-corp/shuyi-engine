---
id: "2658"
title: "A room's client that falls behind plays the steps it already holds, and is let go only when its game really differs"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2658 — A room's client that falls behind plays the steps it already holds

## Context

From the audit of 2026-12-22 (three findings on one piece of code). Read
from the code, not run.

A room's channel is ordered and loses nothing, so after a stall the client
gets every step it missed. It then throws them away.
`RoomClient::on_frame` keeps the first `FAR_BEHIND` (60) and drops the rest
(`crates/net/src/room/client.rs:201-206`). `advance` empties the 60 too and
asks for a catch-up (`client.rs:226`, `323-334`). The room sends the whole
round again, and the client plays it from step 0.

- **It costs more than playing what came.** For a stall late in a round, at
  step 2,000 of trails, the catch-up is 2,000 steps to simulate and about
  24 KB (12 bytes a step, ADR-0155), against about 61 steps that had
  arrived: about 33 times. At step 300 it is about 5 times.
- **It gets honest players dropped.** Each such resync counts toward
  `CATCH_UPS`. The fifth in a round lets the player go
  (`crates/net/src/room/host.rs:375`) and counts them as `desynced`,
  though their game never differed.
- **The bound is in steps, not time:** 4 seconds at trails' 15 steps a
  second, 1 second in a room of 60. Trails rarely meets it, since a client
  that is itself silent for 5 seconds is let go anyway. Rooms of 30 to 60
  steps are where it bites.

2623 (done) chose the resync because the client crawled out of a backlog
at 2 steps a tick. It didn't weigh playing the held steps at once.

**A trap beside it.** The fourth resync of a round comes as
`Advance::Desynced(bytes)`, whose bytes must be sent like `Resync`'s. The
README's own loop (`crates/net/README.md:223-235`) matches `Resync` and
lets `_ => {}` take the other. A game that copies it never asks, and its
client waits for ever. `Advance` is `#[non_exhaustive]`, so the compiler
says nothing. Every test loop that sends the bytes has to match both.

## Nick input

None.

## Scope

**In:**
- **`advance` catches up at once.** With more than `HASH_EVERY` (15) steps
  waiting, it applies them until 2 wait, checks each hash on the way, and
  returns `Stepped(n)`. `events()` then holds the last 2 steps' alone, as a
  catch-up gives none. With 15 or fewer it drains two a tick, as now.
- **A full queue plays its oldest step.** Past `FAR_BEHIND` steps,
  `on_frame` applies the oldest one, without its events, and keeps the new
  one. No step is dropped and the memory stays bounded.
- **A resync means one thing:** a hash that differs, or a step missing. A
  mismatch found inside `on_frame` is remembered, and the next `advance`
  asks.
- **One variant:** `Advance::Resync { bytes, last }`; `last` says that the
  room lets the client go at its next resync in this round.
  `Advance::Desynced` goes. A game that ignores `last` still asks.
- The README's loop, and the same loop as a compiled example on
  `RoomClient::advance`.

**Out (do not do):**
- A buffer that adapts to the link's jitter: 1147 measures it.
- The room's bounds, `CATCH_UPS` and `HASH_EVERY`.
- A client type that sends all of this itself (2653).

## Implementation steps

1. Change the tests that hold today's rule, and see them fail:
   `the_queue_holds_far_behind_steps_and_one_more_asks_for_a_catch_up` and
   `three_resyncs_for_falling_behind_…` in `room/client/tests.rs`, and
   `a_client_whose_link_stalls_ten_seconds_…` in `crates/net/tests/rooms.rs`.
2. `Hold::FarBehind` becomes `Hold::Differs`: frames are dropped and the
   next `advance` resyncs. It is set by a failed `apply_step` in
   `on_frame`.
3. The jump in `advance`. Rounds may end and start among the waiting
   frames: `apply_news` already takes them in order between two steps.
4. The one variant, and its users: the loops in `crates/net/tests/rooms.rs`
   and `director.rs`, `crates/server/tests/it/play.rs` and
   `examples/trails/tests/server.rs`.
5. The docs of `room.rs`, `FAR_BEHIND` (now the queue's bound alone),
   `CATCH_UPS` and `RoomClient`.

The risk is one long call: at most the steps that wait, 60. A catch-up
plays more than that today.

## Acceptance criteria

- [ ] A client whose link stalls for ten seconds of steps resyncs 0 times,
      equals the room at its next check, and never holds more than
      `FAR_BEHIND` steps.
- [ ] Six stalls of 70 steps in one round of `Dots` (600 steps) leave the
      player in its seat, and `Refusals::desynced` at 0. Today the fifth
      loses it.
- [ ] A client whose sim differs is still found while it catches up, both
      in `advance` and in `on_frame`, and is let go at its fifth resync as
      before.
- [ ] The sounds of a jump: `events()` after it holds the last 2 steps'
      events, each once.
- [ ] The compiled example is the README's loop, and a test that runs it
      against a sim that differs is let go, not left waiting.
- [ ] The completion notes have a `Breaking:` line with its `migration`
      block (`Advance::Desynced`), a `Behaviour:` line (`Stepped` above 2)
      and a `Guard:` line naming the six stalls and the example.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi-net`, `shuyi-server` and `trails` pass locally.

## Tests required

- Unit: the jump over a round's end, the full queue, a mismatch in each of
  the two places.
- Integration: the stalls over a `MemoryNetwork` with `with_stall`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

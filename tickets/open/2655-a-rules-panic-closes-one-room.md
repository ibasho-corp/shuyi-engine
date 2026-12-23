---
id: "2655"
title: "A panic in one room's rules closes that room and names its seed, and the server's other rooms play on"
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

# 2655 — A panic in one room's rules closes that room, and the others play on

## Context

From the audit of 2026-12-22, which three auditors found apart. Read from
the code, not run.

`Director::step` steps every open room in one loop
(`crates/net/src/director.rs:450-453`). `Room::step` runs the game's own
code: `bot_input`, `Sim::step`, `hash`, `round_winner` and `new_round`,
fed with inputs that strangers choose. `shuyi-server` awaits that loop
inside `runtime.block_on`, on one thread (`crates/server/src/lib.rs:215`,
`serve.rs:211`). Neither crate catches a panic there.

So one index out of range in the rules, reached in one room, unwinds out
of `Server::run` and ends the process. With 10 rooms of 8, up to 80
players are cut with no `Closing` frame, and the log names neither the
room nor the seed. 2618's `Restart=always` brings back an empty server,
and whoever knows the inputs can do it again.

A panic in one connection's task is already contained (each is a
`tokio::spawn`). The rules are the part that isn't. The tools treat a
rules panic as an answer (`replay`, `verify`, and 4078 for the rest).

The players of the broken room don't crash with it: the panic comes before
the step's frames are written, so no client gets the step that panicked.

## Nick input

None.

## Scope

**In:**
- **`Director` catches a panic of the game's code** with
  `std::panic::catch_unwind(AssertUnwindSafe(..))`, in the three places
  that run it: a room's `step`, `Room::new` in `open`, and `Room::join`
  (`seat_alive`) in `seat`. It is sound because a room that panicked is
  thrown away and never read again. `shuyi-net` stays pure: no I/O, no
  clock.
- **The room closes, and its players are seated again** by the policy that
  seats a `Play`, in another room or a new one; each gets the new room's
  `Frame::Joined`, or `Refusal::Busy` and stays welcomed. Their score is
  lost. A client whose room fails a second time is sent `Frame::Closing`
  and dropped, so a game that always panics doesn't loop.
- **The warm rooms are refilled,** one a second at most.
- **`RoomFault`**, `#[non_exhaustive]`: the room's id, round, step and
  seed, the round's inputs, and the panic's message. `Director::take_faults()`
  hands them out; it keeps the last 8.
- **`DirectorStats::rooms_failed`**, and `director.rooms_failed` in
  `/stats` and its table.
- **`shuyi-server` logs one line a fault:** the room, round, step, seed and
  message. No address and no player's input, as the crate's log rule says.

**Out (do not do):**
- Writing the inputs to a file: it needs the server's `state_dir`, which
  2640 adds. The completion notes file that ticket.
- The one world of 2631 and 2636: it has no other room to save, so it must
  stop and restart (2636 says how).
- A panic in the headless tools (4078).
- `Room::new` in `Director::new`: a game that can't open its first room
  still ends the start, loudly.
- A game built with `panic = "abort"`: it still dies. The crate docs say so.

## Implementation steps

1. In `room/host.rs`, make `play` push the step's inputs to `log` before
   `sim.step`, and step from the log's last entry. Today the push comes
   after (`host.rs:561`, `576`), so the record of a panicking round lacks
   the step that matters.
2. In `Director::step`, on a panic, cut `out.frames` back to its length
   before that room. **Keep `out.drop` as it is:** `drop_silent` and
   `let_go` run first, have already taken those peers out of the room, and
   the loop's own code still has to remove their clients and count
   `desynced`.
3. Take the room out of the map, build its `RoomFault`, then seat its
   remaining clients after the loop.
4. Guard `open` (a panic there reads as no room: `Busy`) and `seat` (the
   room that panicked closes as in step 3, and the player is seated
   elsewhere).
5. `rooms_failed` in the stats, the log line in `hub::step`, and the docs:
   the director's module docs, the server's crate docs.

## Acceptance criteria

- [ ] A test game panics on one action. Two rooms are open and one player
      plays it. The other room's frames, step by step, equal those of a run
      without the panic.
- [ ] The broken room's player gets a `Frame::Joined` of another room and
      follows it; when that room panics too, it gets `Closing` and is
      dropped.
- [ ] A peer dropped for its silence in the same step as the panic is in
      `out.drop`, and the director has forgotten it.
- [ ] A new sim from the fault's seed and round, stepped with its inputs,
      panics at the last one.
- [ ] A game whose `bot_input` panics in every round opens at most one room
      a second, and the server still answers `/healthz` with 200.
- [ ] Over sockets, `/stats` shows `director.rooms_failed` 1, and the log
      line holds no address.
- [ ] The completion notes have a `Behaviour:` line and a `Guard:` line
      naming the two-room test (`AGENTS.md` rule 14).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit (`crates/net/src/director/tests.rs`): one case for each place that
  can panic (`step`, `bot_input`, `round_winner`, `new_round` at a round's
  start and at a room's opening, `seat_alive`).
- Integration (`crates/server/tests/it/play.rs`): the two rooms over
  sockets.

## Completion notes

*(Filled in by the session that completes the ticket.)*

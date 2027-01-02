---
id: "2653"
title: "A game joins a server's room with one client type from shuyi-net: connect, find a room, ride, watch, wait when busy"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
touches: ["crates/net/src", "crates/ui/src"]
---

# 2653 — A quick-play client in shuyi-net

## Context

Split out of 2790 by the system audit of 2026-12-21.

`shuyi-net` has both ends of a room. `Director` (`crates/net/src/director.rs`)
seats players on the server, and `RoomClient`
(`crates/net/src/room/client.rs:112`) follows one room. Nothing does what
is between them on the player's side: say hello, ask to play, wait and
ask again when every room is full, keep the link alive, tell why it
ended. `RoomClient`'s doc leaves `Welcome` and `Refused` to the game
("the game's to read, with `Frame::decode`").

2790 planned that as a struct inside the Trails example, and 1145 later
plans a `QuickPlay` backend for the same job. Each online game would
write it again. Lockstep already has its one session type in this crate.

**A screen has no step at the room's rate.** `RoomClient::advance` and
`alive` count calls at `RoomGame::STEPS_PER_SECOND`, 15 in Trails
(`examples/trails/src/room.rs:103`), and `input` takes a `SeatInput`.
`FrameInput::ticks` counts 60 a second, and the only code in
`crates/ui/src` that makes a `SeatInput` of a frame is
`TickDriver::update`, which needs a `TickSim` and keeps its `Latch`
private. `RoomClient`'s doc (`room/client.rs:67-68`) and the crate's
README say to call `advance` once a step of the game's own tick. Done at
60 calls a second against 15 steps, the buffer fills to 2, both steps
play in two ticks, and it runs dry: riders jump two cells about every
133 ms (read from the code, not run). Trails divides the rate by hand
offline (`Offline`, `examples/trails/src/rules.rs:598-666`).

Amended 2026-12-22 (audit): the engine gives a screen its seat's input at
the room's rate, and the client says it is stepped at that rate.

## Nick input

None.

## Scope

**In:**
- **`shuyi_ui::tick::InputSteps<A>`,** a seat's input at any whole rate,
  without a sim:
  - `new(steps_per_second)`, `update(&FrameInput<A>) -> Vec<SeatInput>`,
    one for each step due, and `clear()`;
  - it counts the frame's ticks in integers (add the rate for each tick,
    a step is due each time the sum reaches 60), so a rate that doesn't
    divide 60 works;
  - it is built on `TickDriver`'s `Latch`, shared, not copied. Presses
    and releases on ticks with no step due are kept for the next one, and
    a resumed frame clears them, as in `TickDriver`. A screen calls
    `clear` from `Screen::covered`.
- **One client type, generic over `RoomGame`,** with no socket and no
  clock of its own. The caller hands it a `Transport` and the seat's input
  once a step of the room, `STEPS_PER_SECOND` times a second: once for
  each `SeatInput` that `InputSteps` gives. `shuyi-net` still takes a plain
  `SeatInput` and doesn't depend on `shuyi-ui`. The type holds the
  `RoomClient`, and sends `Hello`, `Play`, `Input` when it changes,
  `Alive`, the resync and `Leave` itself.
- `RoomClient`'s doc and `crates/net/README.md` say `advance` is called at
  the room's rate, not once a step of the game's tick.
- **Its state, for a screen to draw:** connecting, finding a room, riding
  (which seat), watching until the next round, busy (with the wait left),
  refused (with why), lost (with why). Busy asks again by itself when the
  wait is over. Refused doesn't.
- **What a screen reads:** the sim, the last update's events, the seats,
  the wins, and who won the last round. `Frame::RoundOver` names the
  winner, and `RoomClient` keeps only the wins (`room/client.rs:362`),
  so today each game would compare wins to find it.
- Every wait is counted in steps, so a test needs no time.
- **Either order with 1145:** if 1145 is done, its `QuickPlay` backend
  drops its own hello, retry and wait for this type; if not, 1145 wraps it.
- **Either order with 2656:** if 2656 is done, the state becomes lost at
  `Advance::Silent` too, not only when the transport closes, and also when
  a `Hello` or a `Play` has had no answer for as long (`PAUSE_STEPS` plus
  5 seconds of steps); if not, nothing to do (2656 adds it to this type).
- Public types follow ADR-0039.
- A doc example takes the crate's test game `Dots` online over
  `MemoryNetwork` in about 30 lines.

**Out (do not do):**
- Screens, text and the server's address (2790).
- Names, friends and rankings, and the lobby (1145).
- Predicting the player's own move (1147).
- A change to the wire or to the director.
- Trails' offline rate: `Offline` stays as it is.
- The `shuyi-net` skill and its worked example (2855 does it, and is
  blocked by this ticket).

**Estimated size:** about 650 lines (code 280, tests 290, docs 80).

## Implementation steps

1. Read 2790's Context: what 2615 and 2621 left to the client, and the
   five silent seconds after which the server lets a waiting client go.
2. Write `InputSteps` in `crates/ui/src/tick.rs` with its property tests.
3. Write the client's state changes as a test over `MemoryNetwork`, then
   the type.
4. The doc examples, the crates' module docs, `RoomClient`'s doc and the
   README.

## Acceptance criteria

- [x] However the ticks fall into frames, N ticks at rate R give
      `N * R / 60` inputs, rounded down, and each press and release of an
      action, given ticks enough after it, reaches one input, in order
      (property test, rates 7, 15 and 60 among them).
- [x] After `clear`, or in a resumed frame, a press no step had never
      comes out (unit test).
- [x] Stepped at the room's rate over a `MemoryNetwork` with no faults,
      the client applies one step on every call after its buffer fills.
- [x] A `Director<Dots>` and three of these clients over a
      `MemoryNetwork` with seeded loss and delay play in one room, and
      each client's hash equals the server's at every checked step.
- [x] With every room full, the client says how long it waits, stays
      welcome while it waits, and is seated once a room frees up.
- [x] A client of another build is refused with that reason and sends
      nothing more.
- [x] When the transport closes, the state is lost and the last sim is
      still there to draw.
- [x] When 2656 is done: when the server's way stalls and the transport
      never closes, the state is lost within `PAUSE_STEPS` plus 5 seconds
      of steps.
      (done by 2656, which adds the silence to this type)
- [x] `last_winner` is right for a win, a draw and a round that ran out of
      steps.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `InputSteps`, its count and its presses and releases.
- Integration over `MemoryNetwork`: each state reached and left, with
  faults seeded, and the same seed giving the same run twice.
- Unit: the wait counted in steps, and an input sent only when it changes.

## Completion notes

**What was done.**

- `shuyi_ui::tick::InputSteps`: a seat's input at any whole rate, counted
  in integers over `TickDriver`'s own `Latch` (both call its new `frame`
  and `seat`). A property test holds its count and the order of each
  action's presses and releases, at 7, 15, 60 and any rate between.
- `shuyi_net::room::RoomSession<G>`, the one client type, with
  `SessionState`, `Lost` and `SessionWarning`. It takes a `Transport` and a
  `SeatInput` once a step of the room, and sends every message itself.
- `RoomClient::last_winner()`, which the session hands on: a `RoundEnd`,
  `Won(seat)` or `Draw` (out of steps included). None when a catch-up
  skipped the round's end, as the client can't know.
- `RoomClient`'s doc and the README say `advance` is called at the room's
  rate. The README's *How to start* shows the session.

**Deviations.**

- A state more than the Scope lists, `Left`, after `leave()`: a screen
  tells it from a lost link. A session over stays over; playing again is a
  new link and a new session.
- `Lost` has two reasons besides the closed link: the server said it is
  closing, and it sent bytes that are no message.
- `warning()` gives what `Advance::Desynced` and `Advance::Failed` say, as
  the session hides `advance`.
- A watcher's input isn't sent: the room drops it, and a set held since
  then would never have reached the seat the next round gives.
- A message refused with `SendError::Full` waits and goes later, in order.
- The criterion on 2656 was left to 2656, which added the silence
  to this type and ticked it. Its text, 1145's, 2790's and 2855's now name the type.

Found, not changed: in a pause after a one-step round, `RoomClient` holds
that step and the round's end until the next round's first step. That is
its buffer's rule (2 steps before it starts), and 2658 is about the steps
a late client holds.

Size: 1,577 counted lines, 973 of them tests: finished and tested at
1,447, and the rest are the tests CI's mutation run on this pull request
asked for, which can't land apart from the code they hold.

Follow-ups: none

Coordinated: no peers told (the conductor's instruction)

Book: none, 2854 writes the book's chapter on online play once trails
plays online; no chapter teaches rooms today.

Skills: none, 2855 rewrites the `shuyi-net` skill for rooms and quick
play, and waits for this ticket; no schema, template, format or problem
code changed.

---
id: "2653"
title: "A game joins a server's room with one client type from shuyi-net: connect, find a room, ride, watch, wait when busy"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/net/src"]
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

## Nick input

None.

## Scope

**In:**
- **One type, generic over `RoomGame`,** with no socket and no clock of
  its own. The caller hands it a `Transport` and the seat's input once a
  step. It holds the `RoomClient`, and sends `Hello`, `Play`, `Input` when
  it changes, `Alive`, the resync and `Leave` itself.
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
- **Either order with 2855:** if 2855 is done, the `shuyi-net` skill and
  its worked example join a room with this type; if not, 2855 teaches it.
- Public types follow ADR-0039.
- A doc example takes the crate's test game `Dots` online over
  `MemoryNetwork` in about 30 lines.

**Out (do not do):**
- Screens, text and the server's address (2790).
- Names, friends and rankings, and the lobby (1145).
- Predicting the player's own move (1147).
- A change to the wire or to the director.

**Estimated size:** about 400 lines (code 180, tests 170, docs 50).

## Implementation steps

1. Read 2790's Context: what 2615 and 2621 left to the client, and the
   five silent seconds after which the server lets a waiting client go.
2. Write the state changes as a test over `MemoryNetwork`, then the type.
3. The doc example, then the crate's module docs.

## Acceptance criteria

- [ ] A `Director<Dots>` and three of these clients over a
      `MemoryNetwork` with seeded loss and delay play in one room, and
      each client's hash equals the server's at every checked step.
- [ ] With every room full, the client says how long it waits, stays
      welcome while it waits, and is seated once a room frees up.
- [ ] A client of another build is refused with that reason and sends
      nothing more.
- [ ] When the transport closes, the state is lost and the last sim is
      still there to draw.
- [ ] `last_winner` is right for a win, a draw and a round that ran out of
      steps.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration over `MemoryNetwork`: each state reached and left, with
  faults seeded, and the same seed giving the same run twice.
- Unit: the wait counted in steps, and an input sent only when it changes.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "2657"
title: "A room plays every key its player holds or presses: one held before the seat came, and one pressed right after another was let go"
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

# 2657 — A room plays every key its player holds or presses

## Context

From the audit of 2026-12-22; two auditors found the first apart. Read from
the code, not run. Two holes in how a player's input reaches a room's sim.

**1. A key held before the seat came is never sent.** `RoomClient::input`
(`crates/net/src/room/client.rs:293-301`) sends when something was pressed
or released, or when the held set differs from the last one it sent. It
doesn't ask whether the room listened:

- a watcher holds RIGHT. The client sends it, and `Room::receive` ignores a
  watcher's input (`crates/net/src/room/host.rs:327`). The next round seats
  the watcher with an empty latch (`sit`, `host.rs:413`). The held set
  hasn't changed since, so the client sends nothing, and the character
  stands still until the player lets go and presses again;
- a player leaves and plays again on the same `RoomClient`, which the
  README allows: the room's latch is fresh, the client's memory isn't;
- the director passes over an `Input` from a client in no room
  (`crates/net/src/director.rs:539`), and the client counts it as sent.

**2. A release takes the place of a press.** `Latch` (`host.rs:80-86`)
keeps two edges between two steps and drops the third, and a release counts
as one. A tap is two messages, since `SeatInput` puts a release in a later
step than its press. Tap UP then tap RIGHT between two steps of the room:
press UP, release UP, press RIGHT, and RIGHT is dropped, although `Room`'s
doc promises that "two quick presses between two steps are both played". A
dropped release is lost too: a rule that fires on release never fires.
2614's notes record the rule (a third press or release is dropped); this
ticket changes it, because releases use up the places meant for presses.
It is easiest to hit where a client reads input at 60 a second for a room
of 15, as trails does (2790, done).

Trails reads presses alone, so only the second hole shows there. The first
breaks any room game that reads `is_held`: walking, thrust, charging a
shot. 2649's planned property wouldn't find either: room and client still
agree with each other.

## Nick input

None.

## Scope

**In:**
- **The client sends what it holds as soon as it has a seat.** What it
  remembers as sent becomes unknown at every `Frame::Joined`, and at a
  `Roster` that gives it a seat it didn't have. With an unknown memory,
  `input` sends the held set once, even an empty one.
- **With no seat, `input` returns `None` and remembers nothing.** `alive`
  keeps the link. So a watcher who holds a key sends no message each step,
  which would cut it as a flood at 60 steps a second.
- **`Latch` queues presses alone, two at most, and works out the
  releases.** It keeps `down`, what the sim last saw as down (the step's
  held and pressed). A step's `released` is each action of `down` that is
  no longer held, or that is pressed again in this step. The `released`
  list a client sends no longer counts.
- The docs of `Room`, `QUEUED` and `RoomClient::input`.

**Out (do not do):**
- The wire: the messages and their bytes stay as they are.
- `QUEUED`: two presses a step stay the bound.
- The bots' inputs, which don't go through a latch.

## Implementation steps

1. Write the failing tests first (below).
2. `client.rs`: `held: Option<Vec<ActionId>>`, `None` for unknown. Set it
   to `None` in `on_frame`'s `Joined` arm and in `apply`'s `Roster` arm
   when the seat changes. A catch-up after a resync may clear it too: the
   room's latch is unchanged, and one more message of the held set is
   harmless.
3. `host.rs`: `Latch { held, down, presses, quiet }`. `start_round` clears
   `presses` and `down`: a new sim never saw the key go down, so it gets no
   release for it.
4. Hold the derived `released` to the 255 ids that its byte form carries,
   as `keep` holds the other lists. Without that, the client could be sent
   another list than the room stepped with.
5. Two unit tests call `input` on a client with no seat and expect bytes
   (`client/tests.rs:272`, `299`): make them join a room first. The third
   step of `two_quick_presses_between_two_steps_are_played_on_two_steps`
   (`host/tests.rs:407`) now has RIGHT released.

## Acceptance criteria

- [ ] A watcher holds UP through a round's start; within three steps of
      its seat, the room steps that seat with UP held.
- [ ] The same after `leave` and a new `Play` that gives back the same seat
      number.
- [ ] A watcher that holds a key for 5 seconds of 60 steps sends no
      `Input`.
- [ ] [press UP], [release UP], [press RIGHT], [release RIGHT] between two
      steps: the next step has UP pressed; the one after, RIGHT pressed and
      UP released; the third, RIGHT released.
- [ ] A property over random presses, releases and steps, two presses at
      most between two steps: each press is stepped once, in order; each is
      followed by exactly one release; and no step releases an action that
      wasn't down.
- [ ] A key held from one round into the next is held in the new round's
      first step, with no release between.
- [ ] The completion notes have a `Behaviour:` line (the steps' `released`
      lists change, and `input` is silent with no seat) and a `Guard:` line
      naming the property and the watcher's test (`AGENTS.md` rule 14).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the clippy and tests of `shuyi-net` and `trails` pass locally.

## Tests required

- Unit: the latch's sequences in `room/host/tests.rs`; the client's memory
  in `room/client/tests.rs`.
- Property: as above, in `room/host/tests.rs`.
- Integration (`crates/net/tests/rooms.rs`): the watcher and the return,
  room and client over a `MemoryNetwork`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

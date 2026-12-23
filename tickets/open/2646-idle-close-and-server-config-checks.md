---
id: "2646"
title: "Quick play never locks players out: rooms with players stay open, room ids don't run out, a long build stamp is welcomed, and a config that admits nobody is refused"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2646 — Quick play never locks players out: rooms with players stay open, room ids don't run out, a long build stamp is welcomed, and a config that admits nobody is refused

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (find all implicit invariants, prove them or find counterexamples).

Four ways the director (`crates/net/src/director.rs`) or its server
strands or refuses players:

- **`idle_close_s: 0` closes occupied rooms.** `Director::close_idle`
  (lines 636–649) removes each room past the warm ones with `open.idle >=
  limit`, where `limit = steps(idle_close_s)`. An occupied room has
  `idle` reset to 0, so with `idle_close_s: 0` every non-warm room
  closes, players in it or not. A client in `Stage::In(_)` is then
  skipped (line 619, `continue`): nobody tells the stranded players or
  drops them. **The counterexample:** `DirectorConfig::new()
  .with_idle_close_s(0).with_rooms_warm(0)`, one client joins a room, one
  step later the room is gone and the client still thinks it is in it
  (the finder's scratch run).
- **Room ids run out.** `RoomId` is a `u16` (line 97). `Director::open`
  (lines 477–479) does `RoomId(u16::try_from(self.next_room).ok()?)`, and
  `next_room`, a `u32`, only grows. After 65,536 rooms each `Play` that
  needs a new room is answered `Busy`, with zero rooms open and nothing
  logged. At one new room a minute that is 45 days (2^16 minutes); a
  `u32` lasts about 8,000 years (2^32 minutes). No message carries a
  room's id (`room/wire.rs`), so widening it changes no byte on the wire.
  Reusing ids is no fix: the module's docs promise that a log line names
  one room, and `a_room_id_is_never_reused` and the churn test
  (`seen.len() > 6` ids with 3 rooms) both prove it. The game doesn't use
  `RoomId` (`gh search code --repo ibasho-corp/visions-of-shuyi RoomId`:
  no hits).
- **A build stamp's text over 255 bytes is refused by its own server.**
  `put_text` (`crates/net/src/room/wire.rs:533`) cuts each text of a
  `Made` at a character's edge within 255 bytes. The director compares
  the client's cut stamp with its own uncut `self.made` (line 514) and
  answers `OtherBuild`. Real game words are far shorter.
- **Configs that refuse everyone, with no error.**
  - `msgs_per_second: 0` makes the first message, the `Hello`, a flood
    (`client.msgs > budget`, line 500). At 1 the `Play` is one when it
    falls in the `Hello`'s second, and at 2 the first input after it is.
  - `hello_timeout_s: 0`: `drop_silent` (lines 610–630) raises `quiet` to
    1 and compares it with a limit of 0, so a client whose `Hello` isn't
    there by its first step is dropped.
  - `rooms_max: 0`: every `Play` is answered `Busy`.
  - `max_conns`, `per_ip` and `max_msg_bytes` at 0 are read as 1 by
    their accessors (`crates/server/src/config.rs:140-154`), silently:
    one connection for the whole server, or every message refused. A
    `max_msg_bytes` below the largest message the server's own build
    sends (its `Hello`, or an `Input` sized from `G::ACTIONS`) also
    refuses players.

Two smaller faults of the same kind:

- `Admission::take` (`crates/server/src/limits.rs:32-36`) inserts an
  entry with `or_insert(0)` before the `per_ip` check. Through
  `ServerConfig` `per_ip` is at least 1, so a refused address always had
  an entry already; the insert should still not depend on that.
- The server's `PeerId` counter (`conn.rs:135`, an `AtomicU32`) wraps
  after 2^32 links and could then hand out an id still open in
  `Links::open` (`hub.rs:80`).

Nick's deployed RON (2618) uses the defaults, so only the room ids affect
it, and only after months.

The churn test (`crates/net/tests/director.rs`) is the slowest of
`shuyi-net`'s tests: 18.3 s on Ubuntu, 20.7 s on macOS and 10.0 s on
Windows (one test thread, CI's logs of 2026-12-22). It checks the
director after each of 100,000 operations, but the director changes only
in `Churn::step`, 32% of them; the other checks read the same state again.

Amended 2026-12-22 (audit): takes in 2647 (ids widened to `u32`, not
reused) and 2651 (the director cuts its own stamp), refuses two more
settings that lock players out, and bounds the churn test's operations.

## Nick input

None.

## Scope

**In:**
- `close_idle` closes only an empty room: `open.idle > 0 && open.idle >=
  limit.max(1)`.
- **`RoomId(pub u32)`**: `open` takes `RoomId(self.next_room)` and moves
  on with `checked_add`. Ids are still never reused. A break of a public
  field's type: a `Breaking:` line.
- **`Director::new` cuts its own stamp** by the rule `put_text` uses, one
  helper for both, so it compares like with like. No error path and no
  API change. Two builds whose texts differ only past byte 255, with one
  engine version and content hash, then pass the handshake; the rooms'
  hash checks still find a client whose sim differs.
- **`ServerConfig::check()`**, run by `from_ron` and `run`, refusing 0
  for `rooms_max`, `hello_timeout_s`, `max_conns`, `per_ip` and
  `max_msg_bytes`, and a `msgs_per_second` below 3 (the `Hello`, the
  `Play` and one input: the floor below which nobody can play, not a
  setting to use); the error names the field. `run`, which knows `G`,
  also refuses a `max_msg_bytes` below the largest client message.
  `idle_close_s: 0` is accepted and documented as "close when empty". The
  getters' `.max(1)` clamps stay.
- `Admission::take` leaves no entry for an address it refuses.
- The server's `PeerId` counter skips an id still in `Links::open`.
- **The director churn test** as a proptest over generated
  `DirectorConfig`s, with a bound on its operations, and a new check:
  `Busy` is answered only while every room that may be open is.
- **Either order with 2648:** if 2648 is done, its fuzz driver gets the
  `Busy` check too (its copy of the events' loop); if not, nothing to do
  (2648 adds it to its driver).
- **Either order with 2652:** if 2652 is done, `from_ron` calls `check()`
  on what `ron::from_str::<Self>` gives; if not, on what the mirror
  structs give, and 2652 keeps the call.

**Out (do not do):**
- 2640's TLS and cost guard and 2641's probes past `max_conns`: they
  touch the same limits but not these defects.
- Changing any default.
- Widening `PeerId` (a public type the game's net code may name) or the
  wire's text length.
- `churn_keeps_the_seats_straight` (`crates/net/src/room/host/tests.rs`):
  another test, and a short one.

## Implementation steps

1. In `director.rs`, change `close_idle`'s filter as above, and document
   `idle_close_s: 0`.
2. `RoomId(pub u32)` and `open`; drop "past `u16::MAX`, no room opens
   again" from `next_room`'s doc. Three test lines follow:
   `director/tests.rs:64` and `:345`, and `tests/director.rs:207`.
3. In `room/wire.rs`, a `pub(crate)` helper that cuts one text, used by
   `put_text`, and one that cuts a `Made`'s two texts with it, used by
   `Director::new`.
4. In `crates/server/src/config.rs`, `pub fn check(&self) -> Result<(),
   ServerError>`, called in `from_ron` and `run`. In `run`, the largest
   client message: the encoded `Hello` of the server's own `Made`, and an
   `Input` with every action of `G::ACTIONS` pressed, held and released.
5. In `limits.rs`, look the count up first and insert only when the
   address is admitted. In `conn.rs`, take the next `PeerId` and skip it
   while a link holds it (the hub owns `Links`: ask it, or keep a set of
   live ids beside the counter).
6. In `crates/net/tests/director.rs`:
   - `check()` runs only after a `Churn::step`;
   - `Server::tick` reads `stats().refused.busy` around each `on_event`,
     and when it rose asserts `rooms().count() == rooms_max`. It must be
     read then: a room may close later in the same tick;
   - the fixed case keeps seed 2615 and its config, with 20,000
     operations and a `STRETCH` of 2,000 (five busy stretches, five
     quiet). It keeps every assertion that each rule was reached; if one
     fails, raise the operations, never drop the assertion;
   - the proptest runs 32 cases of at most 500 operations over
     `rooms_max` 1 to 4, `rooms_warm` 0 to `rooms_max`, `idle_close_s` 0
     to 3, `hello_timeout_s` 0 to 3 and `msgs_per_second` 1 to 40, with a
     stretch of 250, so a case has a busy half and a quiet one. More
     rooms than 4 wouldn't fill: a case connects about 50 clients, and a
     room seats 8. Check once that some cases answer `Busy` and some
     close a room, and say so in the notes.

   At most 36,000 operations in place of 100,000: by proportion about
   6.6 s on Ubuntu, 7.4 s on macOS and 3.6 s on Windows, before what the
   skipped checks save (an estimate; the notes give the measured times).

## Acceptance criteria

- [ ] With `idle_close_s: 0` and no warm rooms, an occupied room stays
      open and closes one step after it empties (fixed test from the
      counterexample).
- [ ] A director whose `next_room` is set to 65,535 opens two more rooms,
      ids 65,535 and 65,536, and answers no `Busy`;
      `a_room_id_is_never_reused` still passes.
- [ ] A director and a client of one build with a 300-byte game word:
      the client is welcomed.
- [ ] Each refused field gives an error naming it, one unit test each:
      `rooms_max`, `hello_timeout_s`, `max_conns`, `per_ip` and
      `max_msg_bytes` at 0, `msgs_per_second` at 2, and in `run` a
      `max_msg_bytes` one below the largest message. `msgs_per_second` at
      3, the default config and the RON in `config.rs`'s doc pass.
- [ ] A limits test: a refused address leaves `by_addr` empty.
- [ ] A server test: with the counter set near `u32::MAX` and an id held
      open, the next peer skips it.
- [ ] The `DirectorConfig` proptest runs the churn's `check()` after each
      step and the `Busy` check at each answer, edges included (the
      guard, `AGENTS.md` rule 14); the notes give the test's time before
      and after.
- [ ] The completion notes have a `Breaking:` line with its `migration`
      block for `RoomId`, `Behaviour:` lines for the new config refusals,
      for `Play` after 65,536 rooms and for a long stamp, and a `Guard:`
      line naming the two proptests and the room-id test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit: the stranded-player case; the room past id 65,535; the 300-byte
  game word; one refusal per field; the limits map; the wrapped `PeerId`.
- Property: the churn proptest over `DirectorConfig` (generator above;
  property: `check()` holds after every step, and `Busy` is answered only
  with every room open; fixed inputs: seed 2615 with today's config, and
  `idle_close_s: 0`, `rooms_warm: 0`).
- Property: a director welcomes a client with its own stamp, for texts of
  0 to 600 bytes (arbitrary `String`s, multi-byte characters near the 255
  edge included; fixed inputs: 255 ASCII bytes, and 254 bytes followed by
  a 2-byte character).

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "2623"
title: "A room bounds its catch-ups per peer, and a client that keeps diverging or falls far behind says so and resyncs"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-11-29
---

# 2623 — Bounded catch-ups, a client that says it diverged

## Context

2614 built tick rooms (`crates/net/src/room/host.rs`), 2621 the client
that follows them (`crates/net/src/room/client.rs`), and 2620 the seeded
faults of the memory network (`crates/net/src/faults.rs`,
`crates/net/src/memory.rs`). A retro of PRs #489–#680 (2026-11-28) found
four holes, checked at `origin/main` on 2026-11-28. None is deployed
yet: no socket backend exists until 2616 and 2617.

- **A catch-up costs a round's history, and nothing bounds them.**
  `Room::receive` (`host.rs`, lines 282–286) queues the peer in `owed`
  on every `ClientMsg::Resync`, and `send_news` (lines 409–419) sends it
  a `Frame::Joined` holding `steps: self.log.clone()`, the whole round's
  log so far. A client may send `Resync` every step: one small message a
  step costs the server a whole round's history a step. An honest client
  whose sim isn't deterministic (a float, a `HashMap` order) fails the
  hash check every `HASH_EVERY` (15, `room.rs` line 57) steps, resyncs,
  and does so forever, and nobody is told. 2618's bandwidth estimate
  counts a full catch-up only on a join or a resync, so it holds only if
  resyncs are rare.
- **The client's queue has no bound.** `RoomClient::queue` (`client.rs`,
  line 87) is a `VecDeque<Frame>` that `on_frame` (line 161) pushes to
  without limit, and `advance` (line 170 on, `take` at line 187) applies
  at most 2 steps a tick while more than `BUFFER` (2) wait. A client that
  was stalled for 10 seconds at 30 steps a second is 300 steps behind and
  needs about 300 ticks to catch up, holding every frame meanwhile; a
  catch-up would reach the room's step at once.
- **A diverging client has no way to say so.** `Advance` (lines 22–35,
  `#[non_exhaustive]`) has `Stepped`, `Waiting`, `Resync` and `Closed`;
  a game can't tell one resync from the tenth.
- **The fault network spares the frames.** `Faults` loses, duplicates
  and reorders only `Unreliable` messages; a `Reliable` message is only
  delayed (`memory.rs`, lines 58–76), and only an endpoint can
  disconnect (the `Shared::disconnect` a `MemoryEndpoint` calls, line
  420). The room's frames take the reliable channel, so `tests/rooms.rs`' `bad_network`
  (lines 164–175: "they spare the reliable channel, which the frames
  take") is a network that only delays them, and the three tests named
  `…_on_a_bad_network` and those using it test delays, not loss, stalls
  or cut links.

`grep -rnw` over `tickets/open` for `Faults`, `RoomClient`, `Advance`
and `MemoryNetwork`: 2529 (parked) maps its `NetConditions` onto
`Faults`' fields and may add the new ones when it starts; 1147 (parked)
builds rollback on `RoomClient`; 2789 follows 300 steps through
`RoomClient`; 2617 re-exports `MemoryNetwork`. Each reads an added
field or variant (both types are `#[non_exhaustive]`) and none changes.
2616 runs these rooms over sockets and is blocked by this ticket: a
server should not face the internet with an unbounded catch-up.

## Nick input

None.

## Scope

**In:**
- **The room bounds catch-ups per peer** (`host.rs`, `room.rs`):
  - a peer gets at most one catch-up per `HASH_EVERY` steps: a `Resync`
    sooner is kept until then, not answered at once (one in `owed` per
    peer, as now);
  - at most `CATCH_UPS` (a `pub const` beside `HASH_EVERY`, 4) a round
    beyond its join's; past it the room lets the peer go: it leaves, its
    seat becomes a bot, and it is in `Outbox::drop`, as `drop_silent`
    does. The room can't tell why a peer asks, so it counts every
    catch-up; a client let go may join again (`Hello`, `Play`) and
    starts its count afresh;
  - `RoomStats` (`#[non_exhaustive]`) gains `catch_ups: u32` (sent this
    round) and the director's `Refusals` (`#[non_exhaustive]`) gains
    `desynced: u64`, the peers let go for it, so a server's stats show
    them (2616's `/stats` lists `DirectorStats`).
- **The client bounds its queue and says when it diverges**
  (`client.rs`):
  - past `FAR_BEHIND` steps waiting (a `pub const`, `HASH_EVERY * 4`,
    60), the client empties its queue, stops and returns
    `Advance::Resync`, as after a mismatch, instead of crawling at 2 a
    tick; frames past that bound are dropped, so the queue holds at most
    `FAR_BEHIND` steps and their frames;
  - a new `Advance::Desynced(Vec<u8>)`: the resync bytes, returned in
    place of `Advance::Resync` when this is the client's
    `CATCH_UPS`-th resync in the round of either kind, a mismatch or
    falling `FAR_BEHIND` (the client counts what the room counts, its
    join's catch-up left out, so mixed resyncs can't reach the room's
    bound before the warning), so the game can tell its player. The doc
    says the room will let it go at the next in the same round (the
    room counts a resync in the round it is in when the resync arrives,
    so one that reaches it after a new round starts counts there), and
    that a client whose
    resyncs were all for falling behind is too slow for the room, not a
    different build.
- **Network-side faults** (`faults.rs`, `memory.rs`), split off to 2639
  at the size valve below, additive on the `#[non_exhaustive]` `Faults`
  with `with_`/getter pairs:
  - `with_cut(per_mille)`: each link may be cut at each step, both ends
    told as a disconnect at the next step, and what was in flight thrown
    away; `connect` links them again;
  - `with_stall(per_mille, steps)`: a link may stall for `steps` steps,
    holding every delivery on it, `Reliable` included, then delivering
    them in order;
  - draws for them are made only when they are on, so every existing
    seed gives the same deliveries as today; the struct's and
    `MemoryNetwork`'s docs list the draws.
- **The room tests say what they test** (`crates/net/tests/rooms.rs`;
  split off to 2639): `bad_network` becomes `delaying_network` with its doc unchanged, and
  the tests using it are renamed `…_on_a_delaying_network`. New tests
  run on a network with stalls and cuts (below).
- Docs in their homes (the `document` skill): the crate docs of
  `room` (the catch-up bounds), `Advance`'s and `Faults`' docs, and the
  networking chapter of the book if it names resyncs; a `Behaviour:`
  line in the completion notes for the room letting a peer go after
  `CATCH_UPS` and the client resyncing when far behind. No break:
  `Advance`, `Faults`, `RoomStats` and `Refusals` are all
  `#[non_exhaustive]`.

**The first release (2005) and `shuyi-net`:** 2005 doesn't wait for this
ticket, but `shuyi-net` publishes in it only if this ticket is done
(`docs/decisions.md`, 2026-11-28). **Either order with 2005:** if 2005
is done first, `shuyi-net` wasn't published, and this ticket's PR says
the crate may now publish with the next release; if not, nothing more:
2005 publishes `shuyi-net` with the rest.

**Out (do not do):**
- Sockets, the server and its byte budget: 2616. The native client:
  2617.
- Sending a catch-up smaller than the log (a snapshot of the sim):
  rollback and snapshots are 1147's (parked).
- A desync report naming the first differing step: 2529 (parked).
- Turn games' lockstep: 1140 (parked).

**Estimated size:** about 1,200 lines (code 450, tests 600, docs 150).

**Split:** past 1,000 lines, split off the network-side faults
(`with_cut`, `with_stall`, their tests and the test renames) into a new
ticket written then with the `write-ticket` skill, blocked by nothing,
and add it to 2616's `blocked_by`.

## Implementation steps

1. `room.rs`: `CATCH_UPS` and `FAR_BEHIND`, documented.
2. `host.rs`: each seat's and watcher's catch-up count and the step of
   its last; `receive` and `send_news` keep the bounds; letting a peer
   go past them; `RoomStats::catch_ups`.
3. `director.rs`: `Refusals::desynced`, counted from the rooms' drops
   for it.
4. `client.rs`: the queue's bound, the resync when far behind, the
   resync count (both kinds) and `Advance::Desynced`.
5. `faults.rs` and `memory.rs`: cuts and stalls, drawn only when on.
6. `tests/rooms.rs`: the renames and the new tests; unit tests beside
   each change.
7. The docs and the `Behaviour:` lines.

## Acceptance criteria

- [x] A client that sends `Resync` every step for 300 steps gets at most
      one catch-up per `HASH_EVERY` steps, and after `CATCH_UPS` of them
      is let go: it is in `Outbox::drop`, its seat is a bot, and
      `Refusals::desynced` is 1.
- [x] The bytes the room sends to that client over those 300 steps are
      at most `CATCH_UPS + 1` catch-ups plus its steps (measured from the
      encoded frames).
- [x] An honest client of a sim that differs from the room's (a test
      `RoomGame` whose client sim adds 1 to its hash at step 20) returns
      `Advance::Resync` at its first mismatches and
      `Advance::Desynced` at its `CATCH_UPS`-th, and the room then lets
      it go.
- [x] A client that resyncs three times for falling `FAR_BEHIND` and
      then has one mismatch returns `Advance::Desynced` at that
      mismatch, before the room lets it go (test).
- [x] A client whose link stalls for 10 seconds of steps resyncs once
      it is `FAR_BEHIND` steps behind, is equal to the room at its next
      hash check after the catch-up, and its queue never holds more than
      `FAR_BEHIND` steps (the stall made by a player that reads nothing
      for 150 steps; its `with_stall` form moved to 2639).
- [ ] ~~Three clients on a network with stalls and cuts (`with_stall` and `with_cut` on, seeded) over ten rounds: each client cut is a bot's seat at the next step, and every client still linked keeps the room's hash at each check after its catch-up.~~ (not done: split off to 2639 at the size valve)
- [ ] ~~With cuts and stalls off, `MemoryNetwork`'s deliveries for the seeds of the existing tests in `crates/net/tests/faults.rs` are the same as before (those tests pass unchanged).~~ (not done: split off to 2639 at the size valve)
- [ ] ~~No test in `crates/net/tests/rooms.rs` is named for a "bad" network that only delays.~~ (not done: split off to 2639 at the size valve)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the room's catch-up spacing and count, its reset at a new round;
  the client's queue bound, its far-behind resync, its resync count
  and `Desynced`; `Faults`' new setters and their clamps.
- Property: for any seed with cuts and stalls off, deliveries equal
  today's; for any seed with them on, `Reliable` messages on a link
  that isn't cut arrive in order, none lost.
- Integration (`tests/rooms.rs`): the criteria above.

## Completion notes

**What was done.**

- `room.rs`: `CATCH_UPS` (4) and `FAR_BEHIND` (`HASH_EVERY * 4`, 60)
  beside `HASH_EVERY`, and the crate docs of `room` on the bounds.
- `host.rs`: each peer's catch-ups, from its join to its leave: the
  resyncs it asked this round and the room's step its last catch-up was
  sent at. A `Resync` is answered once `HASH_EVERY` of the room's steps
  (rounds and pauses alike) have run since the last (the join's
  included); one sooner stays owed, one asked while another is owed is
  the same. A resync counts in the round it arrives in; past
  `CATCH_UPS` the next lets the peer go at the next step (it leaves, its
  seat is the bot's, it is in `Outbox::drop`). A round's start clears
  every count. `RoomStats::catch_ups` counts the catch-ups sent this
  round, joins' and resyncs' alike.
- `director.rs`: `Refusals::desynced`, from each room's count of the
  peers it let go for it.
- `client.rs`: the queue holds at most `FAR_BEHIND` steps: a step past
  them is dropped with every frame after it, and the next `advance`
  resyncs as after a mismatch. The client counts its resyncs of both
  kinds in each round (reset by a round's start or a catch-up of
  another round), and its `CATCH_UPS`-th on returns the new
  `Advance::Desynced(Vec<u8>)` in place of `Advance::Resync`. Its two
  hold-backs (stopped for a catch-up, far behind) are one private enum,
  so the struct keeps to clippy's three bools.
- Tests: unit tests of the room's spacing, count, let-go and reset at a
  new round (a watcher's too), the director's count, and the client's
  queue bound, far-behind resync, mixed count, `Desynced` and reset;
  in `tests/rooms.rs`, a client that resyncs every step for 300 steps
  through a director (bytes measured from the encoded frames), an
  honest client whose sim differs (`Skewed`, its client sim adding 1 to
  the hash from step 20 on), and a player that hears nothing for 10
  seconds.

**Deviations.**

- **Split at the valve.** The whole ticket came to 1,478 counted lines,
  past the 1,000 of its **Split:** line, so the network-side faults
  (`with_cut`, `with_stall`, their unit and property tests, the test
  renames and the ten-round test on stalls and cuts) went to 2639, added
  to 2616's `blocked_by`. Its code is written, on the local branch
  `t2639-link-faults`, stacked on this one. 2639 is blocked by 2623, not
  by nothing as the valve said: its `with_stall` test of the 10-second
  stall needs this ticket's `FAR_BEHIND`.
- **The 10-second stall without `with_stall`.** Its criterion is met
  here with a player that reads nothing for 150 steps while the room and
  its own messages go on, then everything at once, which is what a
  stall of the server's direction delivers.
- **Two existing tests changed for the spacing:** `host/tests.rs`'
  joiner test answered a resync at the next step after the join's
  catch-up, and now at `HASH_EVERY` steps after it;
  `client/tests.rs`' out-of-order test waits for its catch-up likewise.
  `a_catch_up_never_holds_more_than_a_rounds_steps` asks every 150
  steps, not 50, so its peer stays in the room past `CATCH_UPS`.
- The room counts its own steps for the spacing (`ticks`, rounds and
  pauses alike), not a round's steps, so a round's start doesn't open
  a gap.

Behaviour: shuyi-net: a room answers a peer's `Resync` once `HASH_EVERY` of its steps have run since that peer's last catch-up (its join's included), not at the next step; past `CATCH_UPS` (4) resyncs in a round, the next lets the peer go: it leaves, its seat is the bot's, it is in `Outbox::drop`, and a director counts it in `Refusals::desynced`.
Behaviour: shuyi-net: a `RoomClient` holds at most `FAR_BEHIND` (60) steps waiting; past them it drops its queue and returns `Advance::Resync` instead of catching up two steps a tick, and its `CATCH_UPS`-th resync of a round, of either kind, returns `Advance::Desynced` in place of `Advance::Resync`: a game sends its bytes as a resync's, and one that matches only `Advance::Resync` leaves its client waiting there.

No break: `Advance`, `RoomStats` and `Refusals` are `#[non_exhaustive]`,
and the new items are additions. The game uses no `shuyi-net` code:
`gh search code --repo Zafnok/visions-of-shuyi 'shuyi_net'` finds
nothing, and `RoomClient` only in its `docs/engine/pins.md`.

Book: none, the book has no chapter on online play: `shuyi-net` isn't in it.
Skills: none, no schema, template, format or problem code changed, and the pack's `shuyi-net` skill covers turn lockstep, which names no resync.

**2005 and `shuyi-net`:** 2005 isn't done, so it publishes `shuyi-net`
with the rest; its clauses that waited on this ticket now say so.
`docs/decisions.md` (2026-11-28) still says 2005 doesn't wait for
2623: it is Nick's record of the decision, left as he gave it (the
ticket lint's one warning).

Follow-ups: 2639

---
id: "2654"
title: "Leaving and playing again can't make a server send a whole round's history every step"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-27
---

# 2654 — Leaving and playing again can't make a server send a whole round's history every step

## Context

From the audit of 2026-12-22. Read from the code, not run.

A catch-up (`Frame::Joined`) holds every step of the round so far. 2623
(done) bounded how many a peer gets, because "a server should not face the
internet with an unbounded catch-up". It bounded one road to them, the
`Resync` message. The other road, joining, stayed open:

- `Room::join` owes the peer a catch-up at once (`Owed::Join`,
  `crates/net/src/room/host.rs:293`), and `catch_up_due` answers `true`
  for it whatever came before (`host.rs:539`).
- `Room::leave` calls `forget`, which deletes the peer's record of
  catch-ups (`host.rs:304-312`, `399-402`). So a join also gives back the
  four resyncs of the round.
- `Director::message` takes `Leave` and then `Play` from one client in one
  step (`crates/net/src/director.rs:523-529`).

A client that sends `Leave` and `Play` each step gets the round's whole
history each step. That is 2 messages a step, 30 a second at trails' 15
steps, and the flood check is `msgs > budget` with a budget of 30
(`director.rs:500`): it never fires. No counter of `/stats` moves. The
other players get a `Roster` frame each step too.

**What it costs,** by arithmetic from ADR-0155 (a full 2,700-step round of
trails is about 32 KB): up to 32 KB x 15 = 480 KB/s for one link at a
round's end, about half of that on average over a round that runs its full
length. A normal player costs 1,680 B/s. One address may hold 4 links.
2640 plans a budget of 1 TB a month: one address at 4 x 240 KB/s spends
that in about 12 days.

A second road is slower and has the same end: a client that closes its
socket and opens another is a new `PeerId` with nothing on record. `per_ip`
(`crates/server/src/limits.rs`) caps how many sockets an address holds at
once, not how often it opens one.

Nothing is deployed yet (2618 is open). `D-2026-11-28.50` lets
`shuyi-net` into 0.1 if "its rooms bound what a peer can make them send";
2005 says 2623 did that. It did not, until this is fixed.

## Nick input

None.

## Scope

**In:**
- **An allowance of catch-ups on the director's `Client`,** which outlives
  `Leave` and `Play`. It holds at most 4, starts full, and gains one each
  10 seconds of steps. Every `Frame::Joined` a room sends the client spends
  one, a join's and a resync's alike; resyncs may take it below zero, down
  to what `CATCH_UPS` allows.
- **A `Play` with less than one left is refused** with
  `Refusal::Busy { retry_after_s }`, the seconds until the next one. The
  link stays open and the client asks again, as when every room is full.
  The check is in `message`'s `Play` arm, not in `seat`.
- **Its own count:** `Refusals::too_often` (`#[non_exhaustive]`, so
  additive), and `director.refused.too_often` in `/stats` and its table in
  `crates/server/src/lib.rs`.
- **The same for new links from one address,** in `shuyi-server`: an
  address may open `2 * per_ip` `/play` links at once, and gains `per_ip`
  more each 40 seconds (with the default 4, one each 10 seconds). Past it,
  `429`, as past `per_ip`. Derived from `per_ip`, so there is no new
  setting, and a load test that raises `per_ip` raises this.
- **Not for 0.1.0:** Nick, 2026-12-23 (`D-2026-12-23.2`).
- **From 4724 (done):** the hole is named (`D-2026-12-23.3`) in the crate
  docs and the `README.md` of `crates/net` and `crates/server` and in
  `skills/shuyi-net/SKILL.md` ("the open internet"): take it out of all
  five.
- **From 2005 (done):** 0.1.0 shipped with the hole named, in its GitHub
  Release's text too. So the notes say from which release a server may face
  the internet.

**Out (do not do):**
- The month's budget of bytes and `Director::set_open` (2640).
- Cutting a player by queued bytes instead of queued frames.
- A smaller catch-up (a snapshot of the sim): 1147.
- `CATCH_UPS`, `HASH_EVERY` and the room's own rules for `Resync`.

## Implementation steps

1. Write the failing test first, in `crates/net/tests/director.rs`: a full
   room of `Dots`, one client that sends `Leave` and `Play` on each of 300
   steps, the others `Alive`. Start a second after its `Hello`, so that the
   flood check stays quiet. Count its `Frame::Joined`s and their encoded
   bytes. By the code, it gets about 300 today.
2. In `director.rs`, give `Client` its allowance, in steps, so that no
   float and no clock comes in. `drop_silent` already visits every client
   once a step: refill it there.
3. In `Director::step`, after each `room.step(out)`, spend one for each
   `Frame::Joined` among the frames that room added.
4. Refuse in the `Play` arm, and count it.
5. In `limits.rs`, keep the allowance in a map by `group(addr)` beside
   `by_addr`. Take the time as an argument, so the tests need no wait. Drop
   an entry once it is full again (80 seconds after an address's last link
   at most), so the map can't grow for ever. Spend it in `conn::route`'s `Route::Play` arm, after the
   `per_ip` check, so a socket refused there spends nothing.
6. Docs: the module docs of `director.rs`, the line "A peer that joins
   again starts its count afresh" (`host.rs:147`), `room.rs:15-23`, and
   *The limits* in the server's crate docs, which says how long an address
   is kept in memory.

## Acceptance criteria

- [x] In step 1's test, the client gets at most 6 catch-ups in 300 steps
      (4, and one each 10 seconds of the 20), and the bytes it is sent stay
      under 7 of the largest catch-up plus its steps.
- [x] A client that plays, asks four resyncs a second apart, leaves and
      starts over for 1,200 steps gets at most 16 catch-ups (4, one each
      10 seconds of the 80, and a debt of 4).
- [x] `leaving_frees_the_seat_and_the_player_may_play_again` passes
      unchanged: one leave and one play again seats the player at once.
- [x] A client refused this way is told a `retry_after_s` after which its
      next `Play` is seated.
- [x] Over real sockets (`crates/server/tests/it/limits.rs`), the ninth
      `/play` link that one address opens and closes in a row is answered
      429, and a link from another address is taken (two addresses through
      the trusted proxy's header, as `proxy.rs` does).
- [x] The completion notes have a `Behaviour:` line (2623's stated rule
      changes) and a `Guard:` line naming both tests (`AGENTS.md` rule 14).
- [x] If a published release already has this code, the
      `security-release` skill was read first and followed.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and `shuyi-net`'s and `shuyi-server`'s clippy and tests pass locally.

## Tests required

- Unit: the allowance's refill and its floor; the address map's refill and
  that a full entry leaves the map.
- Integration: the three scripts above, at the director and over sockets.

## Completion notes

Done as the Scope says. A client's allowance is kept as what it is short of
full, in steps. The server's is kept per address as the time it is full
again. `Director`'s stats count the refusals in `too_often`, not `busy`.
Nick, 2026-12-27 (`D-2026-12-27.1`): this ships in 0.1.1.

- **Without the fix** the new tests fail: 300 catch-ups in 300 steps, 67 in
  the resync script, and the ninth link comes in.
- **A game made on 0.1.0.** `examples/trails` is unchanged since the
  `v0.1.0` tag. Built against this branch's `shuyi-net` and `shuyi-server`,
  its tests pass, and a `RoomClient` over a real socket joined, left, played
  again and left, with no resync (a temporary test, not kept).
- **The bound.** A new link has a full allowance, so one address can make a
  server send about 4 catch-ups each 10 seconds, and 1 more for each link it
  holds: by arithmetic from ADR-0155 about 16 KB/s for trails, not measured.
  Many addresses at once are the month's budget's to bound (2640).
- **Left as it is.** `Play` and `Leave` in one step send no catch-up and
  spend nothing, and the room's others are sent a roster: at most 15 a
  second from one link, by reading about what one more player costs, not
  measured. No ticket: it is bounded by the messages a second.
- **`security-release`, read first.** By ADR-0244 §1 a release of that kind
  is for memory unsafety, a crash or a hang, a sandbox escape or a file that
  should not have shipped. A client costing bandwidth is none of those, so
  this is an ordinary bug: no advisory, private fork or yank, and no
  `Security:` line. The hole was already public, in 0.1.0's release text.

Follow-ups: none
Guard: `leaving_and_playing_each_step_gets_a_bounded_number_of_catch_ups`, `resyncing_and_starting_over_owes_the_catch_ups_it_took` (`crates/net/tests/director.rs`) and `the_ninth_link_one_address_opens_in_a_row_is_refused` (`crates/server/tests/it/limits.rs`)
Behaviour: shuyi-net: a `Play` from a client with no catch-up left in its allowance is answered `Refusal::Busy` with the wait, where it was seated; 0.1.1 is the first release from which a server may face the open internet
Behaviour: shuyi-server: an address's player's links past `2 * per_ip` at once, and `per_ip` more each 40 seconds, are answered 429; `/stats` has `director.refused.too_often`
Book: none, the book has no chapter on servers or rooms yet
Guides: none, no new direction, module or move

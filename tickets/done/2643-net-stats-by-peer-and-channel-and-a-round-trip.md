---
id: "2643"
title: "NetStats by peer and by channel, a round trip, and the net channel showing them a second"
type: feature
milestone: "Engine: networking"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: ["1140"]
nick_input: none
completed: 2026-12-13
---

# 2643 — NetStats by peer and by channel, and a round trip

## Context

1140 asked the debug view's `net` channel (ADR-0085 §10,
`shuyi_net::lockstep::debug`) to show each peer's round trip, loss and
bytes a second per channel. 2613's `NetStats` counts the whole transport
only (bytes and messages each way, lost, sent twice), with no peer, no
channel and no round trip, and `shuyi-net` has no clock. So 1140's channel
shows those totals (ADR-0215 §6), and this ticket adds the rest.

## Nick input

None (technical).

## Scope

**In:**
- `NetStats` counts by peer and by channel as well as in all, kept by
  `MemoryNetwork` and by the backends' transports (`shuyi::net::connect`'s
  WebSocket, `shuyi-server`'s); the totals stay as they are.
- A round trip per peer: measured by the backend where it has a clock (a
  WebSocket ping), and in steps by `MemoryNetwork`, each in its unit, said
  by the type.
- The `net` channel: each peer's round trip, loss and bytes a second per
  channel, a second taken from the frames the screen is handed (the
  helper takes what the screen knows of the time; `shuyi-net` keeps no
  clock).
- Its tests: the counts under `Faults`, and the channel's lines.

**Out (do not do):**
- Anything of lockstep's protocol (1140's).

## Implementation steps

1. Read 1140's `lockstep::debug` and ADR-0215 §6.
2. Grow `NetStats` (it is `#[non_exhaustive]`): by peer, by channel, a
   round trip; keep them in `MemoryNetwork` and the backends.
3. Show them in the `net` channel.

## Acceptance criteria

- [x] `NetStats` gives each peer's counts by channel, and a round trip.
- [x] The `net` channel shows each peer's round trip, loss and bytes a
      second per channel.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the counts by peer and channel under seeded `Faults`.
- Integration: the `net` channel's lines over two peers.

## Completion notes

- `NetStats` (moved to `crates/net/src/stats.rs`) keeps its totals and
  adds each peer's `PeerStats`: a `Counts` per channel (bytes and
  messages each way, lost, sent twice) and the last `RoundTrip`. The
  `record_*` methods now name the peer and the channel, and
  `record_round_trip` keeps a peer's last. `RoundTrip` says its unit:
  `Steps` on `MemoryNetwork`, `Millis` from a WebSocket ping.
- `MemoryNetwork`'s round trip is the last delivery's delay each way,
  added, in steps, kept on both ends once a message has gone each way.
- The server's connection task numbers its pings (every 5 seconds, as
  before) and times the pong of the last. It hands the milliseconds to the
  director's task as `Inbound::RoundTrip`, and `Links` keeps them for an
  open peer. The desktop client's thread pings every
  `WsOptions::ping_every` (2 seconds by default) and times the pong the
  same way. `WsStats::round_trip` reads it, and `shuyi::net::connect`'s
  transport reports it as the server's round trip. A web page's
  WebSocket can't send a ping, so the web client never has a round trip.
- `NetStats::forget` drops a gone peer's own counts and keeps them in
  the totals: the server's `Links` forgets a player when its link ends,
  so a long-running server keeps only its live players' rows. Each ping
  is timed once. The desktop client sends no new ping while one has gone
  unanswered for fewer than four intervals, so pings don't pile up
  behind a link that writes nothing.
- `NetRates` gives the bytes a second over a window of at least a second,
  sampled with the time the caller hands in (`ctx.clock_ms()` in a
  screen's `update`), so `shuyi-net` keeps no clock. `net_lines` and
  `net_gizmos` take it beside `&NetStats`, and add three lines for each
  peer whose hello passed: `peer 1 round trip 4 steps, lost 0`, then
  `peer 1 reliable out 120, in 80 bytes a second` and the same for
  `unreliable`.
- Deviation: the server's ping interval stays 5 seconds and isn't
  configurable. The timing of its pong is covered by `Links`' unit test
  (the sample from the connection task), not by a socket test, which
  would wait 5 seconds for a ping.
- Tests: `stats/tests.rs` covers the counts, round trip and rates.
  `memory/tests.rs` checks the counts by peer and channel under seeded
  faults, adding up to the totals and the same for the same seed, and a
  round trip in steps. `tests/net_channel.rs` runs the `net` channel's
  lines over two peers. `lockstep/tests.rs` checks three lines a peer,
  with `none` before a round trip. `crates/app/tests/net.rs` checks a
  ping's round trip against a real socket. `hub/tests.rs` covers the
  server's counts by peer and its round trip.
- Searched the game for `NetStats`, `WsStats` and `net_gizmos`
  (`gh search code --repo ibasho-corp/visions-of-shuyi`): no hits.

Follow-ups: none

Size: 1,516 counted lines, finished and tested before the split was due: the clean split (the backends' round trips in `shuyi-app`, `shuyi-server` and `shuyi`, after `NetStats`, `NetRates` and the channel) was passed while the code was being written, and the last 100 lines are the review's fixes.

Book: `site/content/learn/book/frame-and-skins.md`'s debug-view section names the `net` channel and how a screen samples `NetRates`.

Skills: none, no schema, template, format or problem code changed.

Breaking: shuyi-net, shuyi: `NetStats`: no longer `Copy`, and its `record_sent`, `record_received`, `record_dropped` and `record_duplicated` take the peer and the channel; a transport counts with them, a reader clones or borrows the stats.

```migration
since: 0.1.0
what: A transport's NetStats counts by peer and channel, and is no longer Copy.
old: "NetStats::record_sent(bytes: usize)"
new: "NetStats::record_sent(peer: PeerId, channel: Channel, bytes: usize)"
before: |
  self.stats.record_sent(bytes.len());
  self.stats.record_received(bytes.len());
  fn stats(&self) -> NetStats { self.stats }
after: |
  self.stats.record_sent(peer, channel, bytes.len());
  self.stats.record_received(peer, Channel::Reliable, bytes.len());
  fn stats(&self) -> NetStats { self.stats.clone() }
find: ["record_sent(bytes.len())", "record_received(bytes.len())"]
```

Breaking: shuyi-net, shuyi: `lockstep::debug::net_lines`, `net_gizmos`: take `&NetStats` and a `&NetRates` the screen samples each frame.

```migration
since: 0.1.0
what: The net debug channel takes the stats by reference and the rates a screen samples with its clock.
old: "net_gizmos(exchange, stats: NetStats, cell_h, out)"
new: "net_gizmos(exchange, stats: &NetStats, rates: &NetRates, cell_h, out)"
before: |
  net_gizmos(self.session.exchange(), self.link.stats(), cell_h, out);
after: |
  // in update: self.rates.sample(ctx.clock_ms(), &self.link.stats());
  net_gizmos(self.session.exchange(), &self.link.stats(), &self.rates, cell_h, out);
find: ["self.link.stats(), cell_h"]
```

Behaviour: shuyi-server: each ping to a player carries its number, 8 bytes, where it was empty.
Behaviour: shuyi-app, shuyi: the desktop WebSocket client pings the server every 2 seconds once the link is open (`WsOptions::with_ping_every`).
Behaviour: shuyi-net: the `net` debug channel shows three more lines for each peer.

Nick input: none.

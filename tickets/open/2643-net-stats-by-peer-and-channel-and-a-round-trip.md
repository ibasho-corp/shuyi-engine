---
id: "2643"
title: "NetStats by peer and by channel, a round trip, and the net channel showing them a second"
type: feature
milestone: "Engine: networking"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["1140"]
nick_input: none
completed:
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

- [ ] `NetStats` gives each peer's counts by channel, and a round trip.
- [ ] The `net` channel shows each peer's round trip, loss and bytes a
      second per channel.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the counts by peer and channel under seeded `Faults`.
- Integration: the `net` channel's lines over two peers.

## Completion notes

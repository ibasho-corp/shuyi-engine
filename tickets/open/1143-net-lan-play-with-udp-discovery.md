---
id: "1143"
title: "Networking, step 4: LAN play — a UDP transport and finding games on the local network"
type: feature
milestone: "Engine: networking"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1140"]
nick_input: none
completed:
---

# 1143 — LAN play: UDP transport and discovery

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): online play moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

ADR-0006 §1. On a local network, players need no server at all. One
player hosts, and the others find the game by a UDP broadcast and
connect directly. This is native only, because browsers have no UDP.

**Where each part lives.** `tools/layers.ron` keeps `shuyi-net` pure,
"with no I/O, no clock and no threads; the sockets are the backends'",
and `check-layers` can't see a break of that: it reads cargo metadata,
and `std::net` is no dependency. The WebSocket client is the pattern:
`shuyi_app::net::WsClient` holds the socket, knows nothing of
`shuyi-net`, and `crates/shuyi/src/net.rs` adapts it to `Transport`.
2605 builds its encrypted path on this ticket's reliable layer, so that
layer must have no socket in it. The protocol is a design of its own,
hence the model.

Amended 2026-12-22 (audit): the reliable layer and the announcement are pure and take the time as an argument, the socket is in `shuyi-app`, and hostile packets have criteria.

## Nick input

None.

## Scope

**In:**
- **`shuyi_net::reliable`**, a pure state machine per peer: time is an
  argument in milliseconds (a datagram that came, what is due to go
  out), never read. It has:
  - an unreliable channel, which is raw datagrams;
  - a reliable ordered channel, built from sequence numbers, acks and
    resends, with a configurable window;
  - connection timeouts;
  - a message size limit, with splitting for larger reliable messages,
    and a cap on what one peer can make it keep for reassembly.
- **`shuyi_net::lan`**, pure too:
  - the announcement's bytes (protocol number, the build's `Made`, name,
    players) and their reader;
  - the list of games heard, each dropped when it hasn't been heard for
    a few seconds. A game of another build or protocol is listed as such
    and can't be joined (`Made::check`). One shared refusal type for
    every service is 2606's;
  - `LanSession`: the host is the session's authority.
- **`shuyi_app::net::udp`**, native only, behind the `net` feature:
  `std::net::UdpSocket`, the broadcast every second on a fixed port, and
  the clock, with no new dependency and nothing of `shuyi-net`.
- **`crates/shuyi/src/net.rs`** joins them: `UdpTransport` implements
  `Transport` over the socket and the reliable layer, and
  `LanDiscovery` announces and listens.
- **Hostile packets.** Anyone on the network can send to these ports: a
  datagram that isn't well formed is dropped and counted in `stats()`,
  never a panic.
- **The purity's guard. Either order with 4028:** if 4028 is done, its
  shared list bans `std::net`'s `UdpSocket`, `TcpStream` and
  `TcpListener` in the crates with no I/O: check that it does, and add
  them if not. If 4028 isn't done, nothing to do (4028 lists them). No
  `clippy.toml` is written by hand here.

**Out (do not do):**
- NAT traversal and encryption over the internet (2605 builds them on
  this ticket's reliable layer; on a LAN they are not needed);
- encryption on the LAN (documented as unencrypted);
- one refusal type and accepted builds for every service (2606).

## Implementation steps

1. Write the reliable layer, with property tests in virtual time under
   1140's seeded faults: no socket and no sleep.
2. Write the announcement, the list of games and the session.
3. Write the socket in `shuyi-app` and the adapter in `shuyi`.
4. Write the docs.

## Acceptance criteria

- [ ] Under seeded loss, delay, reordering and duplicates, each reliable
      message arrives once and in order (a property test with no socket
      and no sleep).
- [ ] Random bytes into the reliable layer and into the announcement's
      reader never panic, and never make either keep more than its cap
      (a property test).
- [ ] A game of another build is listed and can't be joined.
- [ ] Two `UdpTransport`s on localhost play the toy lockstep game to the
      same hash, and discovery finds the host on loopback, on Windows,
      Linux and macOS CI.
- [ ] `crates/net/src` names no `std::net`, `std::time` or
      `std::thread`.
- [ ] All gates pass.

## Tests required

- Property: reliable delivery under faults; random bytes.
- Unit: the list of games as time passes; each timeout at its exact
  millisecond.
- Integration: localhost match and discovery.

## Completion notes

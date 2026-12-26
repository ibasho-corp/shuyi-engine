---
id: "2720"
title: "Lockstep for command sims: RTS multiplayer in command turns"
type: feature
milestone: "Engine: real-time strategy"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2706", "1140"]
nick_input: none
completed:
---

# 2720 — Lockstep for command sims: RTS multiplayer in command turns

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

This ticket belongs to two parked series: the real-time strategy module
(2705–2720) and networking (1140–1150). It waits for both: Nick unparks
it with the RTS series, and it needs 1140 from the networking one.

[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§2, last bullet, and
[ADR-0006](../../docs/adr/0006-networking-in-layers-transports-sessions-sync-models-services.md)
§2: lockstep with timed commands is how RTS multiplayer has worked since
the 1990s. Each peer runs the same deterministic simulation and sends
only commands, scheduled a few steps ahead:

- peers exchange the commands for a **command turn** of N steps (default
  4);
- commands are scheduled a fixed **delay** ahead (default 2 turns, 8
  steps, about 133 ms at 60 steps a second);
- peers compare **hashes** each turn;
- a desync stops the match and both sides keep the record; a peer that
  drops out reconnects by replaying the record.

2613 built the `Transport` trait and the in-memory network, 2620 its
seeded faults, and 1140 lockstep over `TurnRules`. Its
`LockstepSession<R: TurnRules>` is for turn games, so this ticket adds a
session for `CommandSim` (2706) beside it. **From 1140 (done), reused:**
the transport, `Setup`, `Hello` and `Setup::check`, `Refusal`, the binary
wire form (ADR-0218), and the way a match stops at a desync.

**Its turn exchange is not reused.** `Exchange<C>`
(`crates/net/src/lockstep/exchange.rs`) keeps one order of turns, one
seat each. `play` numbers a turn after the last one confirmed, so with a
command turn as N of its turns each seat would send only after the seats
before it: four peers at 30 ms one way need 120 ms for a command turn of
67 ms, and play at 56 % speed. If they send without waiting, two packets
get one number: `take` compares only their hashes and drops one in
silence, or `play` reports a desync that isn't one, by which came first
(read from the code, 2026-12-22). Each seat needs its own numbers.

`shuyi-net` depends on `shuyi-core`, `serde` and `ron`, never on
`shuyi-rts`. Lockstep is for friends: every peer has the whole state
(ADR-0006 §4).

Amended 2026-12-22 (audit): each seat's packets have their own numbers and
are sent without waiting for the other seats, and the two settings travel
in a message of their own.

## Nick input

None.

## Scope

**In:**
- **`shuyi_net::lockstep::CommandLockstep<S: CommandSim>`**:
  - settings: `steps_per_turn` (default 4) and `delay_turns` (default 2);
  - 1140's handshake (the peers' `Made` stamps from 2111, and the
    seed), then the two settings, which must match. `Hello` keeps its
    fields in every `PROTOCOL` (ADR-0215 §1), so the settings go in a
    second message straight after it, and a mismatch is a new `Refusal`
    naming both values. No packet is read before both have passed;
  - its messages are an enum of its own on the same wire form, `Hello`
    first, so 1140's messages and `PROTOCOL` don't change;
  - **sending:** a command issued during turn `t` is scheduled for the
    first step of turn `t + delay_turns`. At the end of turn `t` each peer
    sends one `TurnPacket { turn, player, commands, hash }` for turn
    `t + delay_turns` on the reliable channel, even with no commands, and
    never waits for another seat's packet to send it. The turns before
    `delay_turns` have no packets and no commands;
  - **keeping:** a `BTreeMap<(u32, Seat), TurnPacket>` holds every packet,
    this end's own too. A second packet for a turn and seat must equal
    the first; another one is a desync, never dropped in silence;
  - **stepping:** the steps of turn `t` run only when the packets of
    every seat for turn `t` are there. Before that, the driver steps
    nothing and the screen keeps drawing. The commands of a turn are
    applied in `CommandRecord` order (step, player, sent order);
  - **hashes:** a packet for turn `t` carries the hash after the last
    step of turn `t − delay_turns`. A mismatch is a desync: the session
    stops, both peers keep their `CommandRecord` and hash lists, and the
    error names the first turn whose hashes differ;
  - **reconnect:** a peer that comes back says, seat by seat, the last
    turn it holds a packet for, and each peer sends it the packets it
    lacks. It replays them (as many steps a frame as it can, outside the
    frame budget). One that starts afresh gets its own earlier packets
    back the same way, and sends a new one only for a turn past the last
    any peer holds of its seat, so it never sends two for one turn.
- **The driver:** `CommandDriver` (2706) gets a gate: it asks the
  session whether the next step may run, and `issue` goes through the
  session instead of the local queue. While the session drives the
  steps, a peer's `Ctx::game_speed` (2123) only makes it wait: the gate
  sets the pace. **Either order with 2123:** if it is done, add a test
  that a peer at `GameSpeed::DOUBLE` ends with the same hash list as one
  at `NORMAL`, at the slower peer's pace; if not, nothing to do here
  (2123 adds the test).
- **Tests over `MemoryNetwork`** (2613, faults 2620), with seeded loss, delay,
  reordering and duplicates on the unreliable channel, and delay on the
  reliable one:
  - two and four peers running 2706's `Beacons` with random commands end
    with the same hash list;
  - **either order with 2707:** if 2707 is done, the same with an
    `RtsSim` fixture; if not, add to 2707's scope in this PR: "run an
    `RtsSim` fixture through 2720's lockstep tests";
  - a forced desync is reported at the right turn, and both records are
    kept;
  - a peer that drops for 200 steps and reconnects catches up and ends
    identical;
  - a command issued at turn `t` is applied at turn `t + delay_turns`,
    never earlier;
  - no peer runs a step of a turn before it has every packet for it.
- **`docs/net.md`**: a section on lockstep for command sims, its two
  settings, what the delay costs a player, and that it is for friends. A
  packet has `(delay_turns − 1) × steps_per_turn` steps to cross without
  a wait: 4 steps, about 67 ms, with the defaults.
- **The README of `shuyi-net`** lists the new session.
- **ADR-0015 §2** says 2720 "reuses 1140's transport and session
  unchanged", and ADR-0215 §4 that `Exchange` serves this driver: amend
  both (`write-adr` skill).

**Out (do not do):**
- real sockets, relays and the browser (1141, 1142, 1143);
- sessions and lobbies (1145);
- hidden information and a referee server (1146): lockstep shows every
  peer the whole state;
- rollback (1147);
- the RTS view's network status display (a later ticket if wanted);
- a game speed every peer shares as a session setting (a follow-up if a
  game asks);
- checking that machines of different kinds (x64, ARM64, wasm32) give
  the same hash lists: 2116 does it for the engine's crates, in CI's
  `test` job (x64, ARM64) and its `determinism` job (wasm32), and
  `shuyi-rts` joins the wasm32 run (2707). The tests here run every peer
  in one process.

## Implementation steps

1. Write the message enum: `Hello`, the settings, `TurnPacket`, what a
   peer that comes back holds, and the desync told.
2. Write `CommandLockstep`: handshake, sending, keeping, stepping,
   hashes.
3. Add the gate to `CommandDriver`.
4. Write desync detection, and the catch-up seat by seat.
5. Write the tests over `MemoryNetwork`.
6. Write the docs.

## Acceptance criteria

- [ ] Two and four peers with random commands and random fault seeds end
      with identical hash lists (property test).
- [ ] Two and four peers with the default settings, and every delivery
      delayed by 3 steps (one fewer than a packet has to cross), run 600
      steps with no waiting step after the first `delay_turns` turns
      (integration test). Sent seat after seat, the second seat's packet
      takes 6 steps, and the test fails.
- [ ] A forced desync is reported with the first differing turn, and
      both records are kept (integration test).
- [ ] A peer that drops for 200 steps reconnects and ends identical, with
      its session kept and started afresh (integration tests).
- [ ] Two different packets for one turn and seat stop the match at a
      desync (unit test).
- [ ] A command issued at turn `t` is applied at turn `t + delay_turns`
      (property test).
- [ ] No step of a turn runs before every peer's packet for it arrived
      (property test with the network's delay at its maximum).
- [ ] The handshake refuses peers with different settings, naming both,
      and `Hello`'s bytes are as they were (unit test).
- [ ] If 2123 is done: a peer at `GameSpeed::DOUBLE` and one at `NORMAL`
      end with the same hash list, at the `NORMAL` peer's pace
      (integration test).
- [ ] `shuyi-net` doesn't depend on `shuyi-rts` (`cargo tree`).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `TurnPacket` serde; turn and step arithmetic; the handshake.
- Property: identical runs under faults; the delay; waiting for packets.
- Integration: a run with no waiting step; desync and reconnect.

## Completion notes

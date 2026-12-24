---
name: shuyi-net
description: Use when someone asks for online or networked play of a turn game, or shapes one to go online later. Covers lockstep (`shuyi-net`), what a turn game needs, a `LockstepSession`, desyncs, a peer that comes back, commit-reveal rolls; where tick games' rooms are. Not for local play (shuyi-stage-grid) or a replay that differs (shuyi-debug-replay).
license: MIT OR Apache-2.0
metadata:
  version: "1.0"
  waits_for: "2529 1145"
---

# Online play

Online play is a module of the engine, turned on with `cargo shuyi add
net`. For a turn game it is **lockstep**: every peer runs the same rules
from the same seed and sends only its commands, each with a hash of the
state after it, so every peer plays every command in the same order and
stays the same game. A hash that differs is a desync: the match stops at
the first command whose result differs, and both peers keep their record.

What isn't built yet: a link between two players' machines. Lockstep runs
over any `Transport`; the relay and LAN play that link two machines are
parked, and the engine's WebSocket client reaches a server, not a peer.
Today a game tests its online play on the in-memory network
(`MemoryNetwork`), whose seeded faults delay, stall and cut the link.

A game that steps in time (a `TickSim`) goes online another way, with a
server: `shuyi-net`'s rooms (`Room` and `RoomClient`, in its `room` module,
and the `Director` of many rooms, in the engine's `crates/net/src/room.rs`
and `director.rs`) and the `shuyi-server` crate
(`crates/server`), which serves them over WebSocket. The engine's Trails
example (`examples/trails`) is one: its rules as a `RoomGame` in
`src/room.rs`, its server in `src/bin/trails-server.rs`. Their pages
(`cargo doc`, or the crates' docs) say how; this skill teaches lockstep
alone until its guidance for tick games is written.

Such a server isn't for the open internet yet. A client that leaves and
joins again, or opens links again and again, can make it send a round's
whole history each step. Keep a server off the open internet until the
release that fixes this.

## When to use it

- Someone asks for online, LAN or networked play of a turn game.
- A turn game is being shaped, and will go online later.
- Two players' games came out different, and you need to find where.

## When not to

- Two players on one machine, taking turns: an ordinary turn game
  (`shuyi-stage-grid`).
- A record that replays differently on its own: `shuyi-debug-replay`.
- Strangers, or a ranked game: every peer holds the whole state and the
  seed, so it can see what the others can't. That needs a server that
  holds the seed and the hidden state (a referee, parked). Lockstep is
  for friends.

## What a turn game needs first

1. **The state changes only through commands.** The rules implement
   `TurnRules`: `apply` takes a command, and nothing else moves the
   state. The screen turns the player's actions into commands.
2. **The rules are deterministic.** The rules crate's fence
   (`shuyi-gates`): no floats, no clock, no I/O, `BTreeMap` for maps,
   and the only luck a `SimRng` kept in the state. The same seed and
   the same commands always give the same game.
3. **The state is `Serialize`**, for `shuyi_core::state_hash`, the same
   on every machine when its maps are ordered.
4. **Commands are serde** (`Serialize`, `Deserialize`), `Clone`: they
   cross the network in a binary form of the engine's own, by their type
   alone. So a command holds no float, skips no field
   (`skip_serializing_if`) and is no untagged enum: one that does is
   refused before it is played (`CommandError::Unencodable`).
5. **The game says whose turn it is**: a `fn(&Rules) -> Seat`, each
   player a seat from 0.

## Steps

1. Turn the module on: `cargo shuyi add net`.
2. Give each peer a `Setup`: the build's stamp (the game's `Made`, with
   the shipped bundle's fingerprint), the match's seed, the number of
   seats, and this end's seat (`Setup::new(made, seed).with_seat(Seat(1))`).
3. Build a `LockstepSession` from the rules, as every peer builds them
   from that seed, the setup and the whose-turn function:
   `LockstepSession::new(rules, setup, whose_turn)`.
4. Once a frame, call `session.update(&mut transport)`: it reads each
   peer's handshake and applies the peers' commands in order, and returns
   what they did, to show.
5. When `session.my_turn()`, play the player's command with
   `session.command(&mut transport, command)`: applied here, sent to the
   peers. A refused one changes nothing. `my_turn` waits until the session
   has caught up with its peers (`CommandError::Waiting` meanwhile): until
   every other seat has greeted it, and it has every command they had
   played.
6. Watch `session.stop()`: a refused peer (another build, seed or seats,
   named part by part), a desync, or a broken peer. Show it, and keep the
   record: `session.played()` and `session.hashes()`.
7. Test it with two sessions on a `MemoryNetwork`, with `Faults` (a delay,
   stalls, cuts linked again with `connect`), and check both end with the
   same `hashes()`.

A peer that comes back, on a new link with its session kept or with a new
session built from the same rules, says how far it is in its handshake
and is sent every command since. Nothing more is needed.

## Rolls no one peer chooses

Every peer knows the seed, so a roll drawn from it is known before it is
made. For dice the players shouldn't know in advance, turn on the
module's `commit-reveal` feature (`shuyi-net` with
`features = ["commit-reveal"]`) and keep a `lockstep::reveal::Roll` in the
game's state:

1. each seat draws a `Secret` from its system's random bytes, and plays
   its `Commitment` (`secret.commit(seat)`) as a command;
2. once every seat has committed, each plays its secret as a command;
3. the roll's seed (`Rolled::Seed`) seeds a `SimRng` for that roll, the
   same on every peer.

While a roll is open, the game's whose-turn is `roll.waiting_for()`. A
secret that isn't its commitment's forfeits at once; a seat that never
reveals forfeits when the game says its wait is over (`roll.forfeit()`,
after a time or when the player leaves).

## When it fails

Branch on the stop's kind, never its text:

- `Stop::Refused`: the peer's build, seed or seats differ, or it took this
  end's seat. Its `Refusal` names each part, both sides; a build that
  differs is `Made::check`'s parts.
- `Stop::Desync`: its `turn` is the first command whose result differs
  (0 when the states differed before any), its `command` that command.
  Save both peers' records and replay them; the first step where their
  hashes part is where to look:

  ```bash
  cargo shuyi replay a.ron b.ron --json
  ```

- `Stop::Broken`: the peer sent bytes that aren't a message, or a turn
  out of range: a bug in a build, not a player.
- `SH2103` from `lint`: the rules use what keeps them from being the same
  on every machine (a float, a clock, a `HashMap`): fix it, or lockstep
  desyncs.

The engine's book has no chapter on online play yet; the online module's
README in the engine's repository, and each item's docs, say the rest.

## Worked example

None yet: it comes with several peers in one run and the sessions' API.

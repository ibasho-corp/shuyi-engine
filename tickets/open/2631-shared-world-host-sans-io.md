---
id: "2631"
title: "A shared world in shuyi-net: many players' commands applied in order on a world's steps, a journal of what was applied, and an ADR for the sync model"
type: feature
milestone: "Engine: networking"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2790", "2791", "2618"]
nick_input: none
completed:
---

# 2631 — A shared world in shuyi-net, sans-IO

> **Waits for trails online** (Nick, 2026-12-21, `docs/decisions.md`, D-2026-12-21.7): delve pauses until trails, the small online game, runs on a real server (2618) and is played from its title screen (2790).

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): after trails, the
  next example is *delve*, a first-person online dungeon world for
  dozens of players at a peak (3601–3609). It waits until trails is
  built fully, so this ticket waits for 2790 (trails online) and 2791
  (trails measured): both teach what a server costs before a second one
  is built.
- **Rooms don't fit a world.** `shuyi_net::room` (2614, done) is a
  server that broadcasts every seat's input each step, for at most
  `shuyi_core::tick::MAX_SEATS` (8) seats, and every client runs the
  whole simulation (ADR-0155). A shared world has dozens of players,
  each sees only what is near, hidden things (a chest's contents, a
  monster's numbers) must stay on the server, and players come and go
  for weeks. So the server holds the one copy of the world, applies
  each player's commands, and sends each player only a view.
- ADR-0006 §9 says "MMO is research, not a promise" (1150). Dozens of
  players on one server is not MMO scale: no zones, no shards, no
  interest grid. This ticket writes the ADR that says so, and 1150
  (parked) builds on it if MMO scale is ever wanted.
- What exists, checked on this commit: `shuyi_core::TurnRules`
  (`crates/core/src/turn.rs`: `check`, `apply`, `legal_commands`,
  `outcome`) is for one game with one side to move; `shuyi_net`
  (`crates/net/src/lib.rs`) has `PeerId`, `Channel`, `NetEvent`,
  `Transport`, `MemoryNetwork`, and `room::{Room, Outbox, RoomClient}`.
- **`shuyi-net`'s byte forms** (checked 2026-12-14 on 18d91cffd, by the
  retro of PRs #838–#941). It already writes messages two ways:
  - `room::wire` (2614): fixed bytes written by hand, "never serde's"
    (`crates/net/src/room/wire.rs:1-3`), over `shuyi_core::tick::bytes`
    for a step's inputs;
  - `lockstep::wire` (2644, #932, [ADR-0218](../../docs/adr/0218-lockstep-messages-in-a-binary-form.md)):
    a binary form of the crate's own written over `serde`
    (`crates/net/src/lockstep/wire.rs`, `wire/form.rs`, 902 lines), for
    which `shuyi-net` now depends on `serde` (`crates/net/Cargo.toml`).
  A third form here, for the world's commands, views and journal, is one
  more to fuzz and keep. ADR-0218's *Alternatives considered*
  (`docs/adr/0218-lockstep-messages-in-a-binary-form.md:140-143`) turned
  `postcard` down as "a new outside crate in a pure module". It is new to
  `shuyi-net`, but not to a game's build: `postcard` is a dependency of
  `shuyi-assets`, not optional (`crates/assets/Cargo.toml:121`, the
  pack's form, ADR-0023), so every game already links it. Its other
  reasons (its code monomorphized for each message type, a version a
  game's build pins) still hold, and only a measurement weighs them.
- `grep -rnw` over `tickets/open` for `WorldRules`, `World`,
  `WorldClient`, `PlayerId` and `Journal`: only this ticket's set (2632
  adds the views and `WorldClient`; 2633 the `AccountId` a player joins
  with; 2635 chat beside the world; 2636 hosts it; 2637 writes the
  journal to disk; 3603 implements `WorldRules` for delve). 1150 (parked)
  sketches zones and persistence for MMO scale; it is amended to read
  this ADR.

**Who uses it** (ADR-0033 §17's bar): a dungeon world (delve), a
persistent farming town where neighbours visit, a shared building or
pixel-canvas game, a slow strategy game played over weeks (a move a
day), an online card shop or trading board. None of them fits rooms of
eight that restart.

Amended 2026-12-22 (audit): the world keeps its absent players, saves and
restores itself whole, and journals each join's key, because 2637's crash
recovery needs all three and works in `crates/server` alone.

## Nick input

None.

## Scope

**In:**

- **An ADR** (`write-adr` skill), "A shared world: the server holds the
  world, applies players' commands in its order on fixed steps, and
  sends each player a view". It records:
  - the model above, and why not rooms (2614) or snapshots and rollback
    (1147): hidden state, dozens of players, a world that lives for
    weeks;
  - determinism as the contract still (ADR-0006 §2): the world is a pure
    state machine, and its journal (the commands in the order applied,
    and the steps between them) replays to the same state hash on every
    target;
  - **one byte form for `shuyi-net`'s serde messages, decided first, by
    measurement**, before any of the world's code: `postcard` (MIT OR
    Apache-2.0, already in every game through `shuyi-assets`) against
    ADR-0218's form. Measure as ADR-0218 measured: the `.wasm` bytes
    lockstep adds to Hello, Grid's web build (release, before
    `wasm-opt`) with its messages through each form, and the bytes of
    each lockstep message in each. Keep the form whose build is smaller;
    when the two builds are within 10 KB, the one whose messages are
    smaller. The ADR gives the numbers. The world's commands, views and journal use
    the kept form. If it is ADR-0218's, the world calls it where it is
    (`lockstep::wire`'s form made `pub(crate)`, not moved). If it is
    `postcard`, it joins `shuyi-net` with its line in
    `tools/layers.ron`, and moving lockstep to it is a follow-up ticket
    written in this PR. `room::wire` stays hand-written, its bytes fixed
    whatever a library does, as its doc says; the ADR says so;
  - **ADR-0218's alternatives corrected**: the new ADR has the line
    `- **Amends:** ADR-0218 (postcard is already in every game's build
    through shuyi-assets; the byte form chosen by measurement)`, and its
    own *Context* says what ADR-0218's `postcard` bullet got wrong.
    ADR-0218 itself is not edited: the adr-index bot writes its
    changed-by block from that line after the merge (the `write-adr`
    skill, step 5);
  - the scale it is for (dozens to a few hundred players on one
    process) and what it leaves to 1150 (zones, shards, interest grids).
- **`shuyi_net::world`**, pure (no I/O, no clock, no threads, no
  floats):
  - **`pub trait WorldRules`**, what a game gives:
    - `type Command`, `type Event`, `type Player` (the game's per-player
      state, kept by the world), each with the chosen byte form; the
      rules type itself has it too, so a world can be saved;
    - `const STEPS_PER_SECOND: u32` (delve: 4);
    - `fn arrive(&mut self, id: PlayerId, player: Option<Self::Player>)
      -> Self::Player`: a player joins; `None` is a first visit, which
      makes a new player's state; `Some` brings the state the world
      kept while they were away;
    - `fn depart(&mut self, id: PlayerId) -> Self::Player`: a player
      leaves (or goes silent); the game takes them out of the world and
      hands back what to keep;
    - `fn check(&self, id: PlayerId, command: &Self::Command) ->
      Result<(), Refused>` and `fn apply(&mut self, id: PlayerId,
      command: &Self::Command, rng: &mut SimRng) -> Vec<Addressed<Self::Event>>`:
      a command from one player; `Refused` carries a text key for the
      player;
    - `fn step(&mut self, rng: &mut SimRng) -> Vec<Addressed<Self::Event>>`:
      the world's own time (monsters move, a battle's time to choose
      runs out, a floor reshapes);
    - `fn hash(&self) -> u64`, through `shuyi_core`'s state hash.
  - **`Addressed<E> { to: Audience, event: E }`**, with `Audience::{One(PlayerId),
    Some(Vec<PlayerId>), All}`: the game says who hears an event, so a
    hidden event never leaves the server for the wrong player.
  - **`PlayerId(u32)`**, handed out by the host, never reused within a
    world's life; a returning account (2633) gets its old id back from
    the world's table of keys.
  - **`World<R: WorldRules>`**, the host side, without I/O:
    - `World::new(rules: R, seed: u64)`: the world's own `SimRng` from
      `seed`, passed to `apply` and `step`;
    - `join(&mut self, key: JoinKey) -> PlayerId` and `leave(&mut self,
      id)`. `JoinKey` is opaque bytes the host is given (2636 passes the
      `AccountId` of 2633), so this module knows nothing of accounts.
      The world holds the table from `JoinKey` to `PlayerId` and the
      state `depart` handed back for each player who is away;
    - `forget(&mut self, key: &JoinKey)`: the player departs if they are
      in the world, and their key and kept state are dropped (a deleted
      account); `keys()` lists every key it knows, in the world or away;
    - `save(&self) -> Vec<u8>` and `restore(bytes, config) -> Result<Self,
      …>`: the rules, the `SimRng`, the step number, the key table, the
      next `PlayerId` and the kept players, the rules' bytes in a field
      of their own (2637's `upgrade` reads them alone). Saving is
      between two `advance`s. Bad bytes are an error, never a panic;
    - `command(&mut self, id, bytes: &[u8])`: decoded and queued; a
      bad decode is dropped and counted, never a panic;
    - `advance(&mut self) -> Outbox`: applies the queued commands in the
      order they were queued, checking each first (a refusal goes back
      to its sender only), then calls `step` once. One `advance` is one
      world step; the host calls it `STEPS_PER_SECOND` times a second;
    - **limits**, in `WorldConfig` (`#[non_exhaustive]`, with
      `Default`): at most `commands_per_step` per player (default 4;
      the rest are dropped and counted), and `max_command_bytes`
      (default 512);
    - `stats() -> WorldStats` (players, commands applied, refused,
      dropped, the last step's number).
  - **`Journal`**: every `advance` appends one entry: the step number,
    and the joins, leaves, `forget`s and commands in the order applied,
    each with its `PlayerId`, and a join with its `JoinKey` too: without
    the key a replay couldn't say whose player it rebuilt.
    `World::replay(&mut self, &[Entry])` runs the entries on a world just
    made from its rules and seed, or on one just restored; its hash
    equals the original's at every step. 2637 writes entries to disk;
    here they are values.
  - **`Outbox`**: events addressed to players, already split per
    player. 2632 adds each player's view patch to it; until then, an
    `Outbox` holds events and refusals only.
- **`testing` feature**: `world::testing::Tag`, a tiny world game (a
  grid where players walk, pick up and drop a flag, and see who is in
  their row), for the tests of this module and those built on it (2632,
  2636), as `room::testing::Dots` is for rooms.

**Out (do not do):**
- Views and their patches, `WorldClient` (2632).
- Accounts and sign-in (2633, 2634); chat (2635).
- Sockets, the clock, files (2636, 2637).
- Zones, shards, moving between servers, an interest grid (1150,
  parked).
- Changing `room` or the director: rooms stay as they are.

The new public types: `WorldConfig` and `WorldStats` are
`#[non_exhaustive]` (ADR-0039); `Audience` and `PlayerId` are left
exhaustive, listed in `tools/exhaustive.ron` as `closed` and `plain`.

**Estimated size:** about 1,700 lines (code 750, tests 650, the ADR, the
measurement and docs 300).

**Split:** past 1,000 lines, split off the `Journal`, `replay`, `save`
and `restore` (step 5 and its tests) into a new ticket that 2637 then
also waits for.

## Implementation steps

1. Read `crates/net/src/room.rs` and `room/host.rs` (how `Room` and
   `Outbox` are laid out and tested), ADR-0155 and ADR-0218 (its
   *Consequences* say how it measured).
2. Measure the two byte forms as the Scope says, on a scratch branch for
   `postcard`'s build; write the ADR with the numbers and its `Amends:`
   line for ADR-0218. Then use the kept form (and the `tools/layers.ron` line if
   `postcard` joins `shuyi-net`).
3. `world.rs`: `WorldRules`, `PlayerId`, `Audience`, `Addressed`,
   `Refused`, `WorldConfig`, `WorldStats`.
4. `world/host.rs`: `World`, its key table and kept players, `join`,
   `leave`, `forget`, `command`, `advance`, `Outbox`; the limits.
5. `world/journal.rs`: `Journal`, `Entry`, `World::replay`, `save` and
   `restore`.
6. `world/testing.rs`: `Tag`.
7. Docs: the module's doc comment with a worked example over
   `MemoryNetwork`, `docs/modules.md`'s `shuyi-net` row if its answers
   change, and the crate's README.

## Acceptance criteria

- [ ] The ADR exists, names this ticket, and is linked from ADR-0006's
      §9 as a later note ("a shared world of dozens: ADR-NNNN").
- [ ] The ADR gives both forms' measured `.wasm` bytes and message sizes,
      and the world's messages use the form it keeps; `shuyi-net` writes
      its serde messages in one form, or a follow-up ticket written in
      this PR moves lockstep to it.
- [ ] The new ADR amends ADR-0218 (its `Amends:` line), and its
      *Context* says `postcard` is already in every game's build through
      `shuyi-assets`.
- [ ] A test plays `Tag` with 40 players joining and leaving over 2,000
      steps, and `World::replay` of its journal gives the same hash at
      every step.
- [ ] An event addressed `One(a)` reaches only `a`'s part of the
      `Outbox`; `All` reaches every player present at that step.
- [ ] A refused command reaches only its sender, with its text key, and
      changes no state (the hash is unchanged).
- [ ] A player's fifth command in one step (default limit 4) is dropped
      and counted; a command of 513 bytes is dropped and counted; bad
      bytes are dropped and counted; none panics.
- [ ] A player who leaves and joins again with the same `JoinKey` gets
      the same `PlayerId` and the same state back; after `forget`, the
      key gets a new `PlayerId` and a new player.
- [ ] A world saved at step 1,000, restored, and replayed to step 2,000
      has the original's hash at every step, and the same keys, ids and
      kept players at the end.
- [ ] `cargo xtask check-layers` passes; the module denies float
      arithmetic.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871 writes delve's chapter).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870 teaches worlds).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `world/host/tests.rs` (order of application, refusals, limits,
  join and leave, audiences), `world/journal/tests.rs` (replay equals
  at every step; an entry out of order is an error, not a panic).
- Property (proptest): random joins, leaves, `forget`s and command bytes
  from up to 64 players over 500 steps never panic, and a replay from the
  seed and one from a save at a random step both match; random bytes
  never panic `restore`.
- Determinism: `shuyi-net` has no golden table yet (no `golden` in
  `crates/net` on this commit). Add `crates/net/tests/golden.rs` with
  `Tag`'s hash after 1,000 seeded steps, and a step for it in CI's
  `determinism` job on wasm32 beside the examples' tables.

## Completion notes

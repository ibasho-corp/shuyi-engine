---
id: "2632"
title: "World views: each player's view built by the game, sent as a patch against the last one, and a WorldClient that mirrors it and resyncs"
type: feature
milestone: "Engine: networking"
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2631"]
nick_input: none
completed:
---

# 2632 — World views, patches and the client

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`): delve, a shared
  online dungeon world (3601–3609).
- 2631 builds `shuyi_net::world`: the server holds the world and applies
  commands. Each player must also *see* the world: what is in front of
  them, who stands near, their party, their own sheet. Sending the whole
  world to everyone leaks hidden state and costs bytes; sending a full
  view every step costs bytes too. So the game builds each player's
  view, and the engine sends only what changed since that player's last
  view, as rooms' clients follow frames (2621, done) with a hash and a
  resync.
- **Interest management is the game's view function.** "Only what is
  near" is whatever `view` puts in: the cells ahead, the people in the
  same cell, the party. At dozens of players on one server, building
  every player's view each step is cheap; 3608 measures it. A spatial
  grid of subscriptions is 1150's (parked), for MMO scale.
- What exists: `room::RoomClient` (`crates/net/src/room/client.rs`)
  checks a hash every `room::HASH_EVERY` steps and asks for a resync.
  `grep -rnw` over `tickets/open` for `WorldView`, `ViewPatch`,
  `WorldClient`: only 2631's set.

**Who uses it**: the same games as 2631 (a dungeon world, a farming
town, a shared canvas, a slow strategy game), and any server that shows
each player a part of a bigger state.

## Nick input

None.

## Scope

**In:** in `shuyi_net::world`, pure.

- **`WorldRules::View`** and `fn view(&self, id: PlayerId) -> Self::View`
  join 2631's trait. `View` has 2631's byte form and must be `PartialEq`.
- **Patches, generic over the view:**
  - `pub trait Patchable`: `type Patch`; `fn diff(old: &Self, new: &Self)
    -> Option<Self::Patch>` (`None` when equal); `fn apply(&mut self,
    patch: &Self::Patch) -> Result<(), PatchError>`. The law:
    `old.apply(diff(old, new))` gives `new`, checked by a property test
    the crate exports for games (`world::testing::check_patch_law`).
  - Ready-made patches for the shapes views are made of:
    `Vec<T>` by index (changed, added and removed elements), maps keyed
    by id (`BTreeMap<K, V>`), and "replace whole" for anything small
    (`Whole<T>`). A game's view struct gets `Patchable` by writing a
    `diff` that calls its fields' (a derive macro is **out**, below).
- **The host sends views:** after each `advance`, for each player whose
  view changed, the `Outbox` (2631) gets a `ViewUpdate { step, patch }`,
  and every `HASH_EVERY_WORLD` steps (a const, 20: five seconds at
  delve's 4 a second) a hash of the player's view. A player who just
  joined, or asked to resync, gets the whole view.
- **`WorldClient<R: WorldRules>`**, the client side, pure:
  - `WorldClient::new()`, then `receive(&mut self, bytes) ->
    Vec<ClientEvent<R>>` where `ClientEvent` is `View(&R::View)` changed,
    `Event(R::Event)`, `Refused(text key)`, or `NeedResync`;
  - `view() -> Option<&R::View>`;
  - `send(command: &R::Command) -> Vec<u8>`: the bytes to send;
  - a patch that fails to apply, or a hash that differs, makes the
    client ask for the whole view once and drop patches until it comes.
- **Wire messages** for all of it in `world::wire`, with 2631's byte
  form, and a version byte first.
- **Bytes measured:** `WorldStats` (2631) gains the bytes of views sent
  per step, so 3608 can read them.

**Out (do not do):**
- A derive macro for `Patchable` (a follow-up if delve's view shows it
  is worth it; 3605's completion notes say).
- A spatial grid of subscriptions, zones (1150).
- Sockets (2636), the clients' transports (2617, 1142).
- Prediction on the client: a command's effect shows when the server's
  view says so. At 4 steps a second that is at most 250 ms plus the
  network, fine for a game of steps and turns.

`ViewUpdate`, `ClientEvent` and `PatchError` are `#[non_exhaustive]`;
`Whole<T>` is listed in `tools/exhaustive.ron` as `plain`.

**Estimated size:** about 1,200 lines (code 550, tests 500, docs 150).

**Split:** past 1,000 lines, split off the ready-made patches for maps
(`BTreeMap`) into a new ticket that 3603 then also waits for.

## Implementation steps

1. Read 2631's `world` module, `room/client.rs` and its tests.
2. `world/patch.rs`: `Patchable`, the ready-made patches, the law check.
3. The host side: views built after `advance`, patches, hashes, the
   whole view on join and on asking.
4. `world/client.rs`: `WorldClient`.
5. `world/wire.rs`.
6. Extend `world::testing::Tag` with a view (the player's row) and test
   the whole path over `MemoryNetwork` with faults (2620).

## Acceptance criteria

- [ ] Over `MemoryNetwork` with seeded delay (reliable channel), 30
      `Tag` players' clients hold views equal to the server's `view(id)`
      at every step after the first.
- [ ] A player sees nothing of a row they are not in: a test reads the
      bytes sent to them and finds no other row's players.
- [ ] A view that did not change sends no patch that step (bytes counted
      as 0 in `WorldStats`).
- [ ] A corrupted patch and a wrong hash each lead to one resync, after
      which the client's view equals the server's again.
- [ ] `check_patch_law` passes for `Vec`, `BTreeMap` and `Whole` over
      random values.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `world/patch/tests.rs`, `world/client/tests.rs`.
- Property (proptest): the patch law over random vectors and maps; random
  patch bytes never panic the client.
- Integration: `crates/net/tests/world_views.rs` (30 players over a
  faulty network, the resyncs).

## Completion notes

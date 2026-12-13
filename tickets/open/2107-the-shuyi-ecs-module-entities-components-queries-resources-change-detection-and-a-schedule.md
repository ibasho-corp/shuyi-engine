---
id: "2107"
title: "The shuyi-ecs module: entities, components as plain structs, queries, resources, change detection, commands and a deterministic schedule"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: ["2904", "2003", "2015"]
nick_input: none
completed:
---

# 2107 — The shuyi-ecs module

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): an "ECS system
(perhaps optional)", as on Bevy's homepage. **From 2904 (done):**
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
chose our own ECS, with sparse sets, no dependency but `serde` and no
`unsafe`, over `bevy_ecs` and `hecs` (the numbers are in
[`docs/research/ecs.md`](../../docs/research/ecs.md)). This ticket
builds the ECS the harness measured, `research/ecs/src/own/ecs/` (992
code lines), with the parts below it lacked. **If ADR-0189 differs from
a line below, the ADR wins.**

It is a module (ADR-0009): off by default, a feature of the `shuyi`
crate (2003), listed in the catalog under its concern. The arena of
plain structs stays the default (ADR-0003 §4, as ADR-0189 amends it).

Three stores for many things are planned side by side: the arena
(`Arena<T>`, 2170), this module's `World`, and the real-time strategy
columns (2705). ADR-0189 §7 keeps each store's own types and listing,
with one id encoding (a `u64`: the generation in the high 32 bits, the
slot in the low 32), no shared store trait, kits that name no store
(§4) and tools that read the dump (§5). 2705 measures them at scale.

## Nick input

None.

## Scope

**In:**
- **`crates/ecs/` (`shuyi-ecs`)**, `no_std` with `alloc`, in 3005's
  `thumbv7em-none-eabihf` gate:
  - `World`; `Entity { index: u32, generation: u32 }`, one allocator
    (a slot each with a generation and a live bit, and a stack of free
    slots: the last freed is the first reused, its generation bumped, so
    a stale id is never live again). An `Entity` serializes as one
    `u64`, the generation in the high 32 bits and the slot in the low
    32, the encoding 2170's `Id<T>` and 2705's `UnitId` share
    (ADR-0189 §3, §7);
  - components: one sparse set per type (a sparse `Vec<u32>`, a dense
    `Vec<Entity>`, ticks and the values; removal by swap-remove),
    columns kept in registration order (a `BTreeMap<TypeId, usize>`
    only finds one and is never walked). **A component is any
    `'static` serde type, with no trait and no derive**: there is no
    `#[derive(Component)]` and no macro crate (ADR-0189 §2). A game
    registers each with its name, `world.register::<Pos>("pos")`, and
    the registration keeps the type's save, load, remap and clone
    functions (`research/ecs/src/sketches/registry.rs`);
  - `Query<(&A, &mut B), (With<C>, Without<D>)>`, with `Option<&T>`,
    `Has<T>` and `Entity` in the tuple, iterated with `for_each` (an
    iterator lending `&mut` across two columns needs `unsafe`); `&mut T`
    is a `Mut<T>` that stamps "changed" only on `DerefMut`;
    `get_many_mut` for pairs;
  - **the access check:** a `RefCell` per column (every crate forbids
    `unsafe`, ADR-0002 §9). Two queries of one system that need one
    column, one of them mutably, are refused when the schedule is
    built, with both queries' types in the message, even when their
    filters keep them apart;
  - resources: `Res<T>` and `ResMut<T>`, registered by name, and a
    system's own state (`Local<T>`);
  - change detection: `Added<T>` and `Changed<T>` (an insertion counts
    as a change, as in Bevy; a write of an equal value counts too),
    ticks per system run and a tick of their own for its commands, after
    its run (so a system sees what it queued on its next run, and a
    write between runs is new to every system), with tick wrap-around
    clamped;
  - `Commands`: spawn, despawn, insert, remove and a closure, applied
    in queue order right after the system. A deferred spawn reserves
    its id when its system runs, so the system can name it (2108's
    parallel schedule never runs two systems with `Commands` at once,
    ADR-0189 §3);
  - systems as plain functions of these parameters, with no macro
    crate (the `&mut F` trick with a generic associated type, about 60
    lines in the harness);
  - `Schedule`: systems in the order they were added, with
    `.after(...)` and `.before(...)`, and a check that rejects cycles
    with both systems' names;
  - **deterministic iteration**, ADR-0189 §3's rule quoted in `Query`'s
    docs: a query visits entities in the dense order of the shortest
    column it requires, the first named on a tie, the fetch before the
    filter, or in entity index order when it requires none; a column's
    dense order is a function of the world's spawns, despawns, inserts
    and removes and of nothing else;
  - a text dump (`World::dump()`, RON) and `World::load` from it, for
    tests, agents and saves (scenes use it, 2221). The dump holds the
    allocator (each slot's generation and live bit, and the free
    stack), the resources by name, **the entities by id, each with its
    parts by name** (`/entities/12/pos/x` as a JSON Pointer), and each
    column's dense order as a list of ids, so a loaded world iterates,
    spawns and hashes as the saved one would. It holds the change
    ticks too: the world's tick, each component's `added` and
    `changed`, and each system's last run, which the world keeps by the
    system's name, so a write a reader hasn't seen yet is still new to
    it after a load (ADR-0189 §3; no `mark_seen`). `World::load` checks
    the allocator (each free index below the slots' count, listed once,
    not live, and every dead slot free) and refuses a broken one with
    an error, never a panic or two entities on one id. Components are written
    and read through their serde derives by the name given at
    registration (ADR-0084 §3, never `core::any::type_name`), with no
    reflection;
  - `World::hash()`: `shuyi_core::state_hash` of the dump. Every
    registered component and resource is in it, with no opt-in per
    component; a value that must stay out of the state lives outside
    the world (ADR-0189 §3);
  - `World: Clone`, through a clone function per registered type, for
    the pilots' `S: TickSim + Clone` and `EcsRules`' `check` on a clone
    (2108, ADR-0189 §8);
  - no floats in the module's own code (`AGENTS.md` rule 5); a game's
    components may hold `Fx` (2139, done) or integers. The module itself
    needs no `Fx`. Hold it as 2015
    holds `shuyi-core`: put
    `#![cfg_attr(not(test), deny(clippy::float_arithmetic))]` in
    `crates/ecs/src/lib.rs`.
- **An entry in `tools/layers.ron`** (2015) for `shuyi-ecs`: the
  engine crates it may use, its one outside crate (`serde`),
  `devices: false`, and `floats: false`. `cargo xtask check-layers` fails on a `shuyi-*` crate
  with no entry.
- **Module metadata, as 2003 built it** (ADR-0041 §2), which `cargo
  xtask check-modules` checks:
  - `[package.metadata.shuyi]` in `crates/ecs/Cargo.toml`: `answers =
    [{ concern = "state", answer = "ecs" }]`, a `serves` that isn't
    empty (the directions it is built for, say turn and tick games),
    and no `alternatives` (no other module answers its concern). There
    is no key for conflicts: the check fails on a key it doesn't know;
  - the concern in `docs/modules.ron`, which has no "simulation": a new
    one, `state`, *Game state* (ADR-0189 §1), with `plain` (plain
    structs and the arena, by `default`, `ready`) and `ecs` (by
    `shuyi-ecs`, `planned`, tickets 2107 and 2108). 2108 sets `ecs` to
    `ready` when its example passes CI;
  - its section and row in `docs/modules.md` ("many things with mixed
    parts, as in Bevy"), and the README in ADR-0009 §4's order;
  - the `ecs` feature of the `shuyi` crate, as the comment in
    `crates/shuyi/Cargo.toml` says a module's ticket adds it.

**Out (do not do):**
- relations, observers and events beyond `Commands`, which the Bevy
  coverage audit of 2026-11-28 ticketed: relations and entity extras in
  2153, messages, observers and hooks in 2154, schedule control and
  states in 2155, script systems in 2156, each blocked by this one.
  ADR-0189 §7 answers them for both stores: the event queue and the
  stage's state machine are store-free kits in `shuyi_core` (2166,
  2167) that 2154 and 2155 wrap, and parent and child transforms are
  2157's kit, run by 2168's system;
- a parallel iteration inside a system (`par_iter`): ADR-0189 §3 leaves
  it out until a measured game needs it;
- running a schedule inside a game's stage, the parallel scheduler and
  the example (2108);
- scenes (2221);
- measuring the module at the scale of an RTS army (2705).
  **Either order with 2705:** if 2705 is done, read its report,
  `docs/research/units-at-scale.md`, beside 2904's numbers, and
  nothing else to do; if not, nothing to do (2705 measures this
  module's `World` as a contender when it runs).

## Implementation steps

1. Read ADR-0189, `docs/research/ecs.md` and the harness's ECS,
   `research/ecs/src/own/ecs/`, with its tests (if 2705 has deleted
   the harness, at the commit `docs/research/ecs.md` links).
2. Write the crate's core from it: world, entities, sparse sets,
   registration by name, queries and the access check.
3. Add resources, `Local<T>`, change detection, commands and the
   schedule, with the cycle check and the access check when it is
   built.
4. Add the dump in ADR-0189 §3's layout and load, the hash, `Clone`,
   the module metadata, the float ban and the `tools/layers.ron`
   entry.
5. Run the gates.

**Estimated size:** about 3,000 lines (code 1,700, tests 1,000, docs 300).

**Split:** past 900 lines, split off step 4's dump, load, hash and
`World: Clone` (with their acceptance criteria and property tests) into a
new ticket blocked by this one; the module metadata, the float ban and
the `tools/layers.ron` entry stay here.

## Acceptance criteria

- [ ] A system written as `fn step(mut q: Query<(&mut Pos, &Vel)>)` runs
      from a `Schedule`.
- [ ] `Added` and `Changed` see exactly the entities changed since the
      system's last run (unit tests per case).
- [ ] The same spawns, systems and despawns give the same hash in two
      runs and in the web build (a test in CI's wasm job).
- [ ] `World::dump` then `World::load` gives an equal world (property
      test over random worlds).
- [ ] A cycle in `.after`/`.before` is an error naming both systems.
- [ ] Two clashing queries in one system are refused when the schedule
      is built, and the error names both queries' types.
- [ ] A world loaded from its dump iterates, spawns the next entity
      and hashes as the saved world does (the raw hash, not only the
      entities).
- [ ] A write by a system that runs after its reader, saved before the
      reader's next run, is still `Changed` to that reader after a
      load; a spawn between two runs is `Added` to every system,
      the last one included; a system's own deferred spawn is `Added`
      to it on its next run.
- [ ] `World::load` refuses an allocator with a free index out of
      range, listed twice or live, with an error and no panic.
- [ ] The crate depends on nothing outside the workspace but `serde`.
- [ ] The crate builds for `thumbv7em-none-eabihf`.
- [ ] `cargo xtask check-layers` passes with the new crates' entries.
- [ ] `cargo xtask check-modules` passes with `shuyi-ecs`'s metadata,
      its concern and answer, its catalog row and the `ecs` feature.
- [ ] All gates in the `run-gates` skill pass, mutation testing in CI
      included.

## Tests required

- Unit: each query filter; each command; change ticks and their
  wrap-around; schedule order; the access check; the iteration order
  rule after despawns and respawns.
- Property: dump and load round trip; despawn then spawn never reuses a
  live id; hashes equal across two runs of random command lists.

## Progress

- Steps 2–3: `crates/ecs` written (store, queries, access check, resources, `Local`, ticks, commands, schedule), 37 unit tests and 2 property tests pass, clippy clean. Split at the valve: step 4's dump, load, hash and `Clone` go to 2179. Next: module metadata, `tools/layers.ron`, the `ecs` feature, the catalog.

## Completion notes

*(Filled in by the session that completes the ticket.)*

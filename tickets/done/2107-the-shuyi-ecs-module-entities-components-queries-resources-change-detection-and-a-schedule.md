---
id: "2107"
title: "The shuyi-ecs module: entities, components as plain structs, queries, resources, change detection, commands and a deterministic schedule"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2904", "2003", "2015"]
nick_input: none
completed: 2026-12-12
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
    the registration asks `Serialize + DeserializeOwned + Clone`, which
    2179's dump, load and clone use (a component's remap of the ids it
    names is 2221's `MapIds`);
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
  - the world's text dump and its load, its hash and `World: Clone`:
    split off at the size valve into 2179, which holds their text;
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
    `shuyi-ecs`, `building`, tickets 2107, 2108 and 2179). 2108 sets `ecs` to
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

- [x] A system written as `fn step(mut q: Query<(&mut Pos, &Vel)>)` runs
      from a `Schedule`.
- [x] `Added` and `Changed` see exactly the entities changed since the
      system's last run (unit tests per case).
- [ ] ~~The same spawns, systems and despawns give the same hash in two
      runs and in the web build (a test in CI's wasm job).~~ (not done:
      moved to 2179)
- [ ] ~~`World::dump` then `World::load` gives an equal world (property
      test over random worlds).~~ (not done: moved to 2179)
- [x] A cycle in `.after`/`.before` is an error naming both systems.
- [x] Two clashing queries in one system are refused when the schedule
      is built, and the error names both queries' types.
- [ ] ~~A world loaded from its dump iterates, spawns the next entity
      and hashes as the saved world does (the raw hash, not only the
      entities).~~ (not done: moved to 2179)
- [ ] ~~A write by a system that runs after its reader, saved before the
      reader's next run, is still `Changed` to that reader after a
      load.~~ (not done: moved to 2179)
- [x] A spawn between two runs is `Added` to every system, the last one
      included; a system's own deferred spawn is `Added` to it on its
      next run.
- [ ] ~~`World::load` refuses an allocator with a free index out of
      range, listed twice or live, with an error and no panic.~~ (not
      done: moved to 2179)
- [x] The crate depends on nothing outside the workspace but `serde`.
- [x] The crate builds for `thumbv7em-none-eabihf`.
- [x] `cargo xtask check-layers` passes with the new crates' entries.
- [x] `cargo xtask check-modules` passes with `shuyi-ecs`'s metadata,
      its concern and answer, its catalog row and the `ecs` feature.
- [x] All gates in the `run-gates` skill pass, mutation testing in CI
      included.

## Tests required

- Unit: each query filter; each command; change ticks and their
  wrap-around; schedule order; the access check; the iteration order
  rule after despawns and respawns.
- Property: despawn then spawn never reuses a live id (the dump and
  load round trip and the hashes of two runs moved to 2179).

## Completion notes

Done on 2026-12-12.

**What was built.** `crates/ecs` (`shuyi-ecs`), `no_std` with `alloc`,
no `unsafe`, `serde` its one dependency:

- `Entity` (one `u64`: the generation high, the slot low) and one
  allocator, the last freed slot reused first at its next generation;
- one sparse set per registered type, in registration order, found by a
  `BTreeMap<TypeId, usize>`; `World::register::<T>("name")` and
  `register_resource`, a component being any `Serialize +
  DeserializeOwned + Clone + 'static` type, with no trait and no derive;
- `Query<Q, F>` over `&T`, `&mut T` (a `Mut<T>` stamping only on
  `DerefMut`), `Option<&T>`, `Has<T>`, `Entity` and tuples, filtered by
  `With`, `Without`, `Added`, `Changed` and tuples; `for_each`, `get`,
  `get_many_mut` for pairs, `count`; the iteration order rule in
  `Query`'s doc;
- `Res`, `ResMut`, `Local<T>`, `Commands` (spawn, despawn, insert,
  remove and a closure, applied in queue order after the system);
- change ticks per system run, the commands' own tick after it, each
  system's last run kept in the world by its name, and ticks compared by
  age and clamped every 518,400,000 ticks, so the wrap is safe;
- systems as plain functions (the `&mut F` trick) and closures, with
  `Schedule::builder().add(..).after(..).before(..).build()`, which
  refuses a loop (naming its systems), two parameters of one system that
  clash on a column or a resource (naming both types, paths cut:
  `Query<&mut A, With<B>>`), an unknown name and a duplicate.

Tests: 37 unit tests (each fetch and filter, each command, the order
rule after despawns and respawns, the ticks and their wrap and clamp,
the schedule's order and errors, the access check) and 2 property tests
(`tests/ids.rs`: no spawn reuses a live or a despawned id; a deferred
spawn gets the id it reserved), plus the doc examples. The crate builds
for `thumbv7em-none-eabihf` and its tests pass without `std`.

The module joins the catalog: `docs/modules.ron`'s new concern `state`
(*Game state*: `plain` by default, ready; `ecs` by `shuyi-ecs`,
building), its section and row in `docs/modules.md`, the crate's README
in ADR-0009 §4's order, the `ecs` feature of `shuyi` (`shuyi::ecs`), its
`tools/layers.ron` entry (no engine crate yet; `serde`; no devices, no
floats), the float ban in `lib.rs`, and the crate in the API gate, the
no-std check, the gates' and CI's `no_std` and wasm32 test lines, the
tutorial's locks and the compile budget (230 crates).

**Deviations.**

- **Split at the valve:** the world's dump, its load, its hash and
  `World: Clone` (step 4's first half, with four acceptance criteria and
  two property tests) moved to 2179, written with what this ticket left
  for them. 2108 and 2221, which need them, now wait for 2179 too.
- **Registration keeps no function pointers yet:** the column and the
  resource behind their traits are generic over the type, so 2179 adds
  save, load and clone as trait methods; `register` already asks the
  bounds they need. A component's remap is 2221's (`MapIds` doesn't
  exist yet).
- **A slot at its last generation is retired**, never reused, as
  `shuyi_core::Arena` does, so a stale id is never live again even past
  2<sup>32</sup> despawns of one slot (the ticket said only "its
  generation bumped").
- **A deferred spawn's id is the one a spawn would have had when its
  system started:** a despawn queued earlier in the same run frees no
  slot for it, and the next run's spawns reuse those slots. The harness
  handed the id out when the command was applied.
- **A system that never ran sees everything as new** (its last run is
  none), rather than Bevy's "older than the oldest age".
- **The schedule is built by a builder** (`Schedule::builder()` …
  `.build()?`), `.after` and `.before` ordering the system added last.
  Each system runs in the order added, once the systems it runs after
  have; a loop is an error listing its systems in the order they would
  run.
- **`ecs` is `building`, not `planned`:** its crate is begun and usable,
  its example not yet passing (CodeRabbit's review). So `shuyi new`
  doesn't ask the new concern (one answer is ready or planned, nothing
  to pick between) and takes `plain`; `--state` answers it, and a new
  game's `shuyi.ron` holds `state: "plain"` (the templates' plans golden
  moved with it). When 2108 makes `ecs` ready, the wizard asks it.
- **A deferred spawn's slot is held, not live, until its own command**
  (CodeRabbit's review): a command queued before it never sees or
  despawns it, and no other spawn takes its slot. A command that panics
  leaves the later spawns' slots held: dead and never reused.
- **No engine crate in `shuyi-ecs`'s layers entry:** nothing uses
  `shuyi-core` until 2179's hash; 2179 adds `shuyi-core` and
  `shuyi-assets` with why.
- **The module's skill** (ADR-0009 §4) had no ticket: it joined 2108's
  scope, with the example the skill points at.
- The ticket was older than 7 days; its names were checked against
  `main` (2170's `Id<T>` encoding, `state_hash`, 3005's gate, 2015's
  layers, 2003's metadata) and still held.

Follow-ups: 2179

Size: 3,655 counted lines, not split further: the store, the queries,
the access check, the change ticks, the commands and the schedule are
one API whose parts test each other (a system needs queries and the
schedule's ticks; the access check needs systems), and they were
finished and tested past the split point; the part that could wait,
the dump, moved to 2179.

Behaviour: shuyi-cli: `shuyi new` takes a `--state` flag (the new
*Game state* concern, `plain` by default, not asked while `ecs` is
building) and writes `state: "plain"` into a new game's `shuyi.ron`;
`shuyi modules` lists the *Game state* concern and `shuyi-ecs`.

Book: none, the book's chapter on the ECS is 2108's, with its example;
until then the module is `building` in the catalog.

Skills: none, the module's skill `skills/shuyi-ecs` is 2108's, written
with the example it points at; no other skill names an ECS.

Templates: none, the template format and the composer are as they
were: a test's list of the questions `shuyi new` asks gained `state`.

No break: `shuyi-ecs` is a new crate, and `shuyi` gains a feature
(`gh search code --repo ibasho-corp/visions-of-shuyi` for `shuyi-ecs`
and `modules.ron` finds nothing: the game builds no ECS and runs no
`shuyi new`).

Coordinated: told the 10 sessions `tickets peers` listed before the first
edit. 2171 (#901), 2415 and 2334: each adds to `tools/exhaustive.ron`, in other
crates' blocks than any `shuyi-ecs` one, so whoever lands second merges
`main` and keeps both. 3475: both write `crates/cli/src/contract/flags.rs`
and `docs/contract.md` (2107 one `--state` line each), whoever lands
second keeps both. 3369 (#897) writes `.cargo/mutants.toml`, which 2107
doesn't touch. 1140 (#909): both write `tools/layers.ron`, `docs/modules.ron`,
`docs/modules.md`, `tools/exhaustive.ron` and
`tools/unestimated-tickets.txt`, each its own lines; whoever lands
second keeps both. 3772 (#917): both write `.github/workflows/ci.yml` and
`docs/README.md`, each its own lines. 2643: both add to
`tools/exhaustive.ron`, in other crates' blocks. 3773: both write
`crates/cli/src/contract/flags.rs` and `docs/contract.md`, each its
own lines. 3774: both change `crates/cli/src/template/plans.golden`;
whoever lands second blesses it again after merging `main`.

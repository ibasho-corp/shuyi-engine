# ADR-0189: An opt-in ECS of our own beside the arena: `shuyi-ecs` with sparse sets, kits tied to no store, and tools that read the dump

- **Status:** Accepted
- **Date:** 2026-12-01
- **Related tickets:** 2904 (this), 2107 and 2108 (`shuyi-ecs`), 2221
  (scenes), 2153, 2154, 2155 (relations, messages, states), 2157 (poses
  and parents), 2139 (`Arena<T>`), 1119, 2137 (`TickSim`), 2705 (units
  at scale), 2507 (parked: the editor's tree), the kit tickets 1122,
  1123, 2103, 2106, 2122, 2124, 2231, 2701; the follow-ups 2166
  (`Events<E>`), 2167 (`Phase<S>` and its hooks), 2168 (the ECS's
  transform pass), 2169 (parked: scenes for the arena)
- **Amends:** ADR-0003 §4 (the arena stays the default; an ECS of our
  own is an opt-in module)
- **Governs:** `docs/research/ecs.md`, `docs/modules.ron`,
  `crates/core/src/arena.rs`

## Context

ADR-0003 §4 chose plain structs in `shuyi_core::arena::Arena<T>` over an
ECS, for determinism, state readable as text and compile time. It left
an ECS open behind a measured spike. Nick, 2026-10-20
(`docs/decisions.md`), asked for everything on Bevy's homepage, among it
an "ECS system (perhaps optional)". So the arena stays the default, and
an ECS comes as an opt-in module (ADR-0009). This ADR picks how.

Ticket 2904 measured three candidates against the engine's ten rules on
one workload, beside the arena as the baseline. The workload has units
with five parts; every 10 ticks a churn despawns, toggles a marker and
respawns; each step moves, collides on a grid and counts with `Added`
and `Changed`. The harness is `research/ecs/`. The numbers, the machine
and the commands are in [`docs/research/ecs.md`](../research/ecs.md):

| | arena | `bevy_ecs` 0.20.1 | `hecs` 0.11.2 + our layer | our own |
| --- | --- | --- | --- | --- |
| 1 Determinism: two runs, native = `wasm32`, agrees with the arena | pass | pass (multi-threaded too) | pass | pass |
| 1 Ids and order kept by a save and a load | yes, raw hash equal (the dump is the whole state) | no | here, not in general (its change ticks start over) | yes, raw hash equal |
| 2 Text round trip | pass | pass | pass | pass |
| 3 `no_std` build for `thumbv7em-none-eabihf` (crates) | pass (9) | pass (61) | pass (13) | pass (9) |
| 4 `wasm-bindgen` and `js-sys` in the web tree | no | **yes** (not linked) | no | no |
| 5 A small game's clean build (base 32.39 s) | 32.07 | **36.52** | 32.14 | 31.73 |
| 5 Rebuild ÷ reference (base 0.919) | 0.914 | **1.012** | 0.927 | 0.937 |
| 5 Crates in the game (base 159) | 160 | **216** | 162 | 160 |
| 6 `.wasm` over the base game (3 553 413 bytes) | +1 298 | **+482 985** | +53 242 | +17 715 |
| 7 µs a step, 1 000 units | 21.5 | 24.3 | 42.9 | 43.6 |
| 7 µs a step, 10 000 units | 257–315 | 257–266 | 455–475 | 476–479 |
| 7 Peak private memory, 10 000 units | 2.6 MiB | **14.5 MiB** | 3.5 MiB | 3.7 MiB |
| 8 A kit's struct is a component as it is | – | no (a derive; the orphan rule asks for a newtype) | yes | yes |
| 8 Change detection enforced | – | yes | **no** | yes |
| 9 License; maintenance | – | MIT/Apache; a breaking release every 3–5 months | MIT/Apache; one maintainer, a 20-month gap in 2024–25 | ours |
| 10 Names given at registration, serde dump | – | a registry of ours (148 lines) | `row-serialize`'s key | built in |

`bevy_ecs`'s multi-threaded executor gave the same raw hashes as its
single-threaded one on 24 threads, 20 runs of 20. It was also slower
than the single-threaded one at both sizes: 59–72 µs against 24.3, and
368–381 against 257–266.

Three stores for many things are planned: 2139's `Arena<T>`, this
module's `World` (2107), and the real-time strategy module's columns
(ADR-0015 §3, 2705). Bevy, Godot and Defold each keep one world model.
Unity (GameObjects beside Entities) and Unreal (Actors beside Mass) keep
two, and each tool had to cover both. Unity is now spending 6.4 to 6.6
merging them: one `EntityId`, one hierarchy window. Most of the engine's
tools already name no store: `state_hash` takes any `Serialize`, saves
go through `SaveFormat`, the contract's `scene` answer is the data a game
builds, and the debug view reads `Screen::debug_draw` and
`Screen::debug_readout`.

On 2026-10-20 Nick kept real time (1119) parked until Visions of Shuyi
launches. 2139, which took the arena from 1119 on 2026-11-23, was
parked with it. On 2026-11-28 he moved both to tier 2 (*parity with
the other engines*). On 2026-12-01 (3525, *what 1.0 is for*) he put
2139 in the first release; 1119 stays tier 2. Neither is done. 2107
waits only on this ADR (2003 and 2015 are done) but comes after the
MVP. So the default store, `Arena<T>`, is built first, and the opt-in
ECS after it.

## Decision

### 1. The arena stays the default; `shuyi-ecs` is an opt-in module

- ADR-0003 §4 stays the rule for a tick stage that picks nothing: its
  things are plain structs in 2139's `Arena<T>`. A turn game keeps its
  state as a plain struct behind `TurnRules`.
- **`shuyi-ecs`** (`crates/ecs`, 2107) is a module under ADR-0009: off by
  default, the `ecs` feature of the `shuyi` crate, with its README,
  example (2108), skill and catalog row.
  - Its concern in `docs/modules.ron` is `state`, *Game state*. The
    answers are `plain` (plain structs and the arena, by `default`,
    `ready`) and `ecs` (by `shuyi-ecs`).
  - A stage uses one store. A game may use the arena in one stage and
    the ECS in another (ADR-0009 §2).
- An ECS is for many things that mix their parts, as in Bevy. A stage
  with a few hundred things of a few kinds stays plain, which is
  faster: the arena's step took half our own's at 1 000 units.

### 2. `shuyi-ecs` is our own: sparse sets, no dependency but `serde`, no `unsafe`

2107 builds the ECS the harness measured
(`research/ecs/src/own/ecs/`, 992 code lines), with 2107's missing parts
(about 1 100 lines in all, before 2108's parallel schedule):

- **Entities:** `Entity { index: u32, generation: u32 }` and one
  allocator. A slot of its own with a generation and a live bit, and a
  stack of free slots: the last freed is the first reused, with its
  generation bumped, so a stale id is never live again.
- **Components:** one sparse set per type: a sparse `Vec<u32>` from
  index to place, a dense `Vec<Entity>`, ticks and the values.
  - Removal is a swap-remove.
  - Columns are kept in registration order. A `BTreeMap<TypeId, usize>`
    only finds a column and is never walked.
  - **A component is any `'static` serde type, with no trait of ours
    and no derive.**
    2107's `#[derive(Component)]` and its `crates/ecs/macros/` are not
    built. A game registers each type with its name,
    `world.register::<Pos>("pos")` (ADR-0084 §3). The registration
    keeps the type's save, load and remap functions, as
    `research/ecs/src/sketches/registry.rs` does (53 lines). So
    `World::dump()` needs no list of types, as the measured
    `dump::<C, R>()` did.
- **Queries:** fetches `&T`, `&mut T` (a `Mut<T>` that stamps "changed"
  only on `DerefMut`), `Option<&T>`, `Has<T>`, `Entity`, and tuples.
  Filters are `With`, `Without`, `Added`, `Changed`, and tuples of them.
- **Resources:** `Res<T>` and `ResMut<T>`, registered by name.
- **Change detection:** `added` and `changed` ticks per component. A
  system sees as new what was stamped since its last run. A write of an
  equal value still counts. `Changed` includes an insertion, as Bevy's
  does.
- **`Commands`:** spawn, despawn, insert, remove and a closure. They are
  applied in queue order right after the system. In the harness a
  deferred spawn got its id when applied; 2107 reserves it when the
  system runs, so the system can name the new entity (below).
- **Systems** are plain functions of these parameters, with no macro
  crate: the `&mut F` trick with a generic associated type, about 60
  lines.
- **`Schedule`:** systems run in the order added, with `.before` and
  `.after`.
- **2107 adds:** `Local<T>`; `.before` and `.after` with a cycle check
  that names both systems; `get_many_mut` for pairs; tick wrap-around
  clamping; id reservation for a deferred spawn; and `World: Clone`
  (§8).

Every crate of the engine forbids `unsafe` (ADR-0002 §9), so the access
check is a `RefCell` per column.

- Two queries of one system that need one column, one of them mutably,
  are refused even when their filters make them disjoint.
- 2107 makes that refusal happen when the schedule is built, with both
  queries' types in the message. The harness's ECS only panicked when
  the system ran.
- Queries iterate with `for_each`, since an iterator that lends `&mut`
  across two columns needs `unsafe`.

### 3. Determinism

**The iteration order rule** (from `research/ecs/src/own/ecs/query.rs`,
and 2107's doc of `Query`):

> A query visits entities in the dense order of the shortest column it
> requires (a `&T` or `&mut T` in the fetch; a `With`, `Added` or
> `Changed` in the filter), the first named on a tie, the fetch before
> the filter; when it requires none, in entity index order. A column's
> dense order is its insertion order, a removal moving the last element
> into the hole. So the order is a function of the world's spawns,
> despawns, inserts and removes, in their order, and of nothing else: no
> hash, no address, no `TypeId`.

A system whose result depends on the order it visits things in sorts by
a stable key of the game's (as the harness sorts by `Unit`). The rule
makes the store's own order reproducible, not meaningful.

**The dump and the hash.**

- **Ids.** An `Entity` serializes as one `u64`: the generation in the
  high 32 bits and the slot in the low 32. 2139's `Id<T>` and 2705's
  `UnitId` use the same encoding (§7). "Id order" means slot order.
- **What the dump holds.** `World::dump()` writes the allocator (each
  slot's generation and live bit, and the free stack), the resources by
  name, and **the entities by id, each with its parts by name**:
  `hecs`'s row layout, readable by a person and by a JSON Pointer
  (`/entities/12/pos/x`). It also writes **each column's dense order as
  a list of ids**, so `World::load` rebuilds the same order.
- **Why the column order.** The harness's dump held the allocator and
  the column orders, and its raw hash was equal after a save and a load
  (a test, `tests/determinism.rs`).
  It wrote them one list of values per component, which made it the
  hardest of the four to read: 188 661 bytes for 300 units against
  `hecs`'s 76 557. 2107 keeps what it holds and changes the layout.
- **The hash.** `World::hash()` is `shuyi_core::state_hash` of the dump.
  Every component and resource is registered with a name and is serde,
  so the hash covers the whole world, as a plain struct's does. There
  is no opt-in per component; 2107's `#[derive(Component, Hash)]` goes.
  A value that must stay out of the state lives outside the world (the
  screen's, ADR-0003 §1).
- **Ticks.** Change ticks are state, in the dump and the hash: the
  world's change tick, each component's `added` and `changed` ticks,
  and each system's last run, which the world keeps by the system's
  name. A save between steps is not a moment when nothing is pending:
  a write by a system that runs after its reader is new to that reader
  only on the next run. The harness's ECS left ticks out and called
  `mark_seen` on load, which drops such a write; its workload has none,
  so its test passed, but 2107 doesn't copy it. A system's commands get
  a tick of their own after the system's run, so the system sees what
  it queued on its next run, and a write between runs (a host's spawn)
  is new to every system, the last one included.

**The parallel schedule (2108)** gives the same hash as the serial one
by these rules:

1. When the schedule is built, each system's access is known: the
   columns and resources it reads and writes. **A system with `Commands`
   conflicts with every system that reads or writes a component or a
   resource**, because its spawns, despawns, inserts and removes change
   what they see, and a closure command gets the whole world, resources
   included. Two systems that conflict and aren't ordered (`.before`,
   `.after` or the order added) are a build error naming both. Bevy's
   ambiguity detection doesn't count `Commands`: a probe found no
   conflict between a spawning system and the systems after it, whose
   order the despawns and spawns need. **Two systems with `Commands`
   conflict too**, since each reserves ids from the one allocator.
2. Only systems with no conflict run at the same time. Commands are
   applied at the same points and in the same order as in the serial
   schedule, never in the order threads finish. A deferred spawn
   reserves its id when its system runs (§2); two systems with
   `Commands` never run at once, so ids are reserved in schedule order
   and are the same.
3. Each system that draws luck gets `SimRng::fork(<system name>)`, made
   in schedule order before any system runs (2114).
4. No resource or component holds interior mutability (atomics, a
   `Mutex`, a `Cell`) that two systems can share.
5. The feature is `parallel`, native only, on `std::thread::scope`, with
   no `rayon`. Without `unsafe`, the `RefCell` per column becomes a lock
   per column under it. The web build and the Playdate run the serial
   schedule.
6. There is no parallel iteration inside a system. On the measured
   workload `bevy_ecs`'s multi-threaded executor, whose only parallel
   part was `par_iter_mut` in one system, made the step slower; a later
   ticket adds one if a measured game needs it.

2108's property test (serial and parallel, the same hash over 1 000
random schedules, two systems drawing luck) is the guard. Nothing in
2904 tested these rules: no parallel schedule of our own was built, and
`bevy_ecs`'s multi-threaded executor, which gave the single-threaded raw
hashes 20 times in 20 on 24 threads, ran a schedule chained into one
line, so only `par_iter_mut` inside one system ran in parallel. That
shows `bevy_ecs`'s parallel iteration keeps the hashes, not that two
systems running at once do.

### 4. The kit rule

Kits are plain values and pure functions, tied to no store. They live
in `shuyi_core`, clips in `shuyi_assets::anim`, and a module's kit in its
own crate (2701's bodies in `shuyi-procanim`). These are:

- collision (1122, 2124);
- clips (2231, 1123);
- particles (2103);
- paths (2106);
- curves (2122);
- bodies (2701);
- poses and parents (2157);
- the event queue and the stage's state machine (§7);
- every kit after them.

The rule:

- **None names `Arena`, `Id<T>`, `World` or `Entity`.** A kit that needs
  an id is generic over it (2157's parents take `K: Ord + Copy`), or
  hands out its own: 1122's broad phase gives each box a `BoxId`, and
  its trigger events name boxes by it.
- **A game keeps a kit's state in whichever store it uses.** It is a
  field of an arena struct, or a component of `shuyi-ecs`.
- **A game wraps a kit's functions in its own systems** when it uses
  `shuyi-ecs`. Since a component is any type (§2), a kit's struct is a
  component as it is, with no wrapper. `bevy_ecs` would have asked for
  a newtype around each.

The six kit tickets that carry the rule's line (1122, 1123, 2103, 2106,
2231, 2701) already say this, so none changes.

### 5. What the tools read

- `state_hash`, saves through `SaveFormat`, the contract's `scene`
  answer, `Screen::debug_draw` and `Screen::debug_readout` name no store,
  and stay that way.
- **Saves by id, entity inspection and the editor's tree read the same:**
  a stage's dump and its hash.
  - An arena stage's dump is its serde form.
  - An ECS stage's dump is `World::dump()` (§3).
  - A game's `Headless::with_scene` puts the dump, or a view of it, in
    `Scene.data`.
- A tool shows the state by walking the dump's value tree (`outline` in
  `research/ecs/src/sketches/entities.rs`, 24 lines for every store).
  It never calls a store. The walk shows the structure, not a list of
  entities: an arena's free slot is a `generation` line like any other.
  A list of live entities by id comes from the stage (the `Listed`
  sketch in the same file, 47 lines with the trait), as §7's one-model
  question answers.
- 2507 (the editor's tree and inspector) is parked and not done. Its
  tree already says it reads the dump and never a store; this rule is
  the one it follows.

### 6. Scenes for the arena

The two ways were sketched (`research/ecs/src/sketches/`). The counts
are code lines:

| | ECS side | arena side |
| --- | --- | --- |
| Shared by both: the file, `SceneError`, `Remap`, `MapIds` (`scene_file.rs`) and the registry (`registry.rs`) | 55 + 53 | – |
| **ECS-only** (`scenes_ecs_only.rs`): save, load keeping ids, instance, over `World` | 62 | 0: the arena keeps its serde dump |
| **A small store trait** (`scenes_shared.rs`, `scenes_arena.rs`): `trait SceneStore { ids, write, read, map_ids }`, generic functions and the `World` impl | 82 (+20) | 38 + `Arena::insert_at` 17 = 55; 47 more for each pair of arenas in one world |

Both ways write the same file byte for byte (a test).

**The answer: ECS-only.**

- 2221 writes the file, its errors, `Remap` (the table from the file's
  `u64` ids, old to new) and `MapIds` with nothing of the ECS. They go
  in `shuyi-assets`, behind its own `scene` feature, as a format is
  (ADR-0007; ADR-0173 for its default). A default crate holds them, so
  an arena game can read the same file later, and no default crate
  depends on a module (ADR-0009 §4).
- `SceneRegistry`, `Scene::from_world`, `load_into`, `instance` and
  `MapIds` for `Entity` are in `shuyi-ecs`.
- **No shared store trait.** It would have no second real consumer:
  - 2507 reads the dump (§5);
  - no game on the arena asks for scenes;
  - 2705's columns stay inside their module (ADR-0015 §3).

  The trait costs 15 lines on the ECS side when it comes, and changes
  nothing a game wrote. Scenes for the arena are a parked follow-up,
  2169, blocked by 2139 and 2221. They add the trait, `Arena::insert_at` and
  the pair of arenas, and Nick unparks them when a game on the arena
  asks for scenes.
- **What the sketches found for 2221:**
  - A scene that keeps ids keeps the live ids, not the allocator's free
    slots and generations. So a world loaded from a scene spawns its
    next entity at another id than the world that saved it. **Saves go
    through `World::dump()`**, which holds the allocator. 2221's
    criterion "a world saved to a scene and loaded into an empty world
    is equal (hash)" compares the entities and their components, not
    the allocator.
  - An `Entity` inside a component serializes as the same `u64` as the
    entry's `id` (§3), so a file's references read like its ids.

### 7. What a world needs beyond a store

Each answer below has a sketch with tests in `research/ecs/src/sketches/`.
The counts are code lines. Building each is a follow-up, blocked by the
ticket it builds on: the event queue is 2166, the stage's state machine
2167, the ECS's transform pass 2168 (after 2153 and 2157), and scenes of
an arena world 2169 (parked).

**Parent and child transforms** (`transforms.rs`).

- One kit, 2157's `Parents` and `resolve`. It is store-free and generic
  over the id (53 lines).
- The order is parents before children, by (depth, id), so a child reads
  its parent's pose from this step, even when the parent was spawned
  after the child. A loop is an error (`Cycle(id)`), not a hang. A
  despawned parent counts as none, so the child becomes a root where it
  stands.
- It runs once a step, after the systems that move things and before
  the systems that read where things are (collision, the view).
- **Arena:** a struct keeps `parent` and `local` as fields, and the step
  calls `resolve` (18 lines).
- **`shuyi-ecs`:** one system reads 2153's `ChildOf` and a local pose
  component, writes a world pose component, and runs at that fixed place
  (16 lines). There is no ECS transform hierarchy of its own.
- 2157 keeps its table sorted when it is built, so it doesn't sort each
  step as the sketch does.

**A typed event queue** (`events.rs`).

- One value type, `Events<E>` with a `Reader` cursor, store-free in
  `shuyi_core` (39 lines).
- Events are numbered in the order written. There are two buffers, last
  step's and this step's.
- **Who writes:** any system or step code, through `write`.
- **Who reads:** any system, through `read(&mut Reader)`. A reader that
  runs in a step sees each event once, oldest first. A reader after the
  writer sees the event in the same step; a reader before it, in the
  next. A reader that skips a whole step misses that step's events.
- **When it clears:** at one fixed point, first in each step or command
  (`turn`). Last step's events go, and this step's become last step's.
- **The hash and the save:** the queue and every reader's cursor are
  serde values in the state, so they are hashed and saved. A world read
  back from its text steps on with equal hashes (a test).
- **Arena:** the queue and the cursors are fields of the stage (21
  lines).
- **`shuyi-ecs`:** 2154's `Messages<T>` is a resource over `Events<E>`.
  Its cursors are in the world, keyed by system name, not in a system's
  `Local`, or a save would lose them (23 lines).
- This changes 2154 in two ways:
  - The queue is a double buffer, not one buffer cleared "at the end of
    each command or step". A reader placed before its writer would
    never see an event in one buffer.
  - The clear is first in a step, not last.
- These events stay inside the state. `TickSim::step`'s `Vec<Event>`
  is what the screen plays; one message type may become it (2154's
  option on `EcsRules`, and §8).

**Enter and exit hooks** (`hooks.rs`).

- **A stage's state:** `Phase<S> { now, next }` and `Hooks<W, S>`,
  store-free in `shuyi_core` (45 lines). A system sets `next`. At one
  fixed point, first in the step or at the end of a command, `apply`
  swaps it in. It runs the old state's exit hooks, then the new state's
  enter hooks, in registration order. A hook is `fn(&mut W)`, registered
  at setup and never saved; the state is serde, hashed and saved. It
  serves a turn game's phases and an arena stage alike.
- **An entity's state:** `Watched<S> { now, was }` (22 lines). Systems
  write `now`. One pass after them, in id order, calls
  `hook(world, id, old, new)` for each change.
  - **Arena:** the stage writes its own pass (15 lines).
  - **`shuyi-ecs`:** one system (21 lines). 2154's component hooks and
    `Changed<T>` give the rest.
- 2155's `State`, `NextState`, `OnEnter` and `OnExit` wrap the same
  rule, with schedules as the hooks. Both stores keep one rule: one
  point a step, exit before enter, registration order, then id order.

**One entity model or several** (`entities.rs`).

- **Each store keeps its own types and its own listing:** `Arena<T>`
  and `Id<T>` (2139), `World` and `Entity` (2107), `UnitTable` and
  `UnitId` (2705).
- **They share one id encoding:** a `u64` with the slot in the low 32
  bits and the generation in the high 32 (§3). One id type cost
  nothing in the sketch: all three stores used the same
  `{index, generation}`.
- **The tools read the dump** (§5). A listing over the dump is 24 lines,
  with nothing per store. A listing trait would be 47 lines, 34 of them
  in the stores' impls. `Columns` would have to sort by id, since a
  removal reorders its rows.
- **No shared listing or store trait.** No tool needs one.

**Scenes and prefabs of an arena world.**

- Yes, the same file and the same remap can describe one, with the
  arena side of §6. Several arenas in one world add 47 lines a pair.
- A reference from one arena's thing to another's needs 2139's typed
  `Id<T>`, so the remap knows which arena's table to read.
- Until that follow-up (2169), an arena world's scene is its serde
  dump, and its prefab is a function that builds values.

### 8. The order with 1119 and 2139

2139's `Arena<T>` is in the first release (Nick, 2026-12-01), and
`shuyi-ecs` (2107, 2108) comes after the MVP, so the default store is
built first. If 2107 were taken up before 2139 is done, nothing breaks:

- **It is opt-in.** No game, template or example changes, and no default
  crate depends on it.
- **A turn game keeps its state as a plain struct** behind `TurnRules`
  (`crates/core/src/turn.rs`).
- **A tick game gets no store until 2139.** 2137's example keeps its
  state in fields, as a small tick game can.
- **Kits name no store** (§4), so nothing built before 2139 is rewritten
  for it, and nothing of the arena is rewritten for `shuyi-ecs`.

**What 2108's `EcsTickSim` does over 2137's `TickSim`.** `TickSim` is
`type Event`, `step(&mut self, &TickInput) -> Vec<Event>` and
`hash(&self) -> u64`: deterministic, one call one step, events the only
way out. `EcsTickSim` holds a `World` and a `Schedule`. Each `step`:

1. puts the step's `TickInput` in the world as a resource, replacing the
   last one;
2. runs the step's fixed start, systems the schedule runs before any
   other: each `Events<E>`'s `turn` (2166), then a pending state change
   with its exit and enter hooks (§7, 2167; 2154's messages and 2155's
   states put theirs there when they land);
3. forks each luck-drawing system's `SimRng` by name, in schedule order
   (§3);
4. runs the schedule, its commands applied at fixed points in schedule
   order. The transform pass (§7, 2168) is one of its systems, after the
   systems that move things and before those that read where things
   are;
5. drains the world's outward events into the returned `Vec<Event>`: a
   `Vec<Event>` resource the game names, emptied each step (when 2154
   lands, one message type may be named instead, §7);
6. moves the change ticks on, so the next step's `Added` and `Changed`
   see only that step.

`hash` is `World::hash()` (§3), without the `TickInput`: that is the
record's, not the state's. `TickRecord` and `replay`, `TickDriver`'s
rewind, and the pilots and the playtest then work on an ECS game
unchanged. The pilots' search asks for `S: TickSim + Clone`
(`crates/core/src/bots/tick.rs`), so `World` is `Clone`. 2107 builds it
from a clone function per registered type beside the save and load
functions (§2). A turn game goes through `EcsRules` the same way: a
command goes in as a resource and runs the schedule, and `check` runs it
on a clone.

**The order with 2139.** 2139 isn't done; it is in the first release
and comes before 2107. It reads this ADR before writing the arena, and
takes from it:

- `Id<T>` serializes as the shared `u64` (§3, §7);
- the arena's serde dump holds its slots and free list, so a loaded
  arena hands out the same ids (the harness's arena does: its dump is
  its whole serde form);
- iteration in id order (ADR-0003 §4);
- no trait shared with `World`;
- `insert_at` waits for scenes for the arena (§6).

## Consequences

- A game that wants Bevy's way of working (parts as plain structs,
  systems as plain functions, queries with filters, change detection,
  commands, a schedule) turns on `ecs`. Its kits, saves, replays, bots,
  debug view and contract work as they do on the arena.
- It costs a game about 18 KB of `.wasm` and no build time measured
  above the noise. It adds no crate but itself, compiles no
  `wasm-bindgen`, and builds for the Playdate.
- We write and maintain the ECS: about 1 100 lines for 2107, then
  2108's parallel schedule and 2153–2155's extras. No outside release
  breaks it, and no outside release fixes it either.
- It steps at about half `bevy_ecs`'s single-threaded speed (43.6 against
  24.3 µs at 1 000 units, 476–479 against 257–266 at 10 000). That is
  under 3 % of a frame at 10 000 units. A game at an army's scale uses
  2705's columns.
- Forbidding `unsafe` makes the access check per column. Two queries in
  one system that touch one column, one mutably, are refused even when
  their filters keep them apart; a game splits such a system in two.
- Code written for Bevy doesn't paste in: there is no derive, components
  are registered by name, and queries iterate with `for_each`. The
  book's ECS chapter (2108) and the module's skill say so.
- Every component is saved and hashed, so a world can't hold a value
  that isn't serde.
- Tickets change to match: 2107 (no derive crate, registration, the
  dump's layout, the hash of every component, `World: Clone`, the
  access check when the schedule is built); 2108 (the rules of §3,
  threads without `rayon`, `EcsTickSim`'s steps); 2221 (where the file
  lives, the equality test); 2154 (the double buffer, the clear first);
  2155 (the stage machine); 1119's text. New tickets: `Events<E>` (2166)
  and the stage machine (2167) in `shuyi_core`, the ECS's transform
  system (2168), and scenes for the arena (2169, parked).

## Alternatives considered

- **`bevy_ecs` alone** — it is the fastest (as fast as the arena) and
  the fullest. Its multi-threaded executor kept the hashes, and an
  ecosystem stands behind it. It lost on cost:
  - +483 KB of `.wasm` (+13.6 %) and +57 crates (159 to 216);
  - +13 % on a clean build and +10 % on the rebuild ratio;
  - 14.5 MiB held at 10 000 units against 3.7;
  - `wasm-bindgen` and `js-sys` compiled into every web build, unused
    only while `bevy_tasks` keeps its call behind a cfg;
  - a breaking release every 3 to 5 months;
  - a newtype around every kit value (the orphan rule);
  - no usable type names without its `debug` feature;
  - no public read of its free list, so a loaded world has other ids;
  - loading through its tick internals;
  - ambiguity detection blind to `Commands`;
  - a default schedule that turns multi-threaded when any crate in the
    build asks.

  On this workload its parallel executor was slower than its serial
  one.
- **`hecs` with our own schedule and change detection** — small (+53 KB,
  3 crates), `no_std` itself, and as fast as our own. It lost because we
  would write the same layer our own needs anyway (system parameters,
  resources, change ticks, a schedule; our own's are 518 lines). Over
  `hecs` that layer can't enforce change detection: a write through
  `&mut T` goes unseen unless the system remembers to stamp it. Its
  iteration order is "arbitrary" in its docs, its row dump drops the
  free list, and it has one maintainer.
- **No ECS: the arena for everything** — Nick asked for an optional ECS
  (2026-10-20).
- **`bevy_ecs` with `bevy_reflect`** — ADR-0084: 675 KB, and a second
  serialized form that ignores serde's attributes.
- **A shared store trait over `Arena<T>` and `World` now** — no second
  real consumer (§6, §7). It is 15 lines on the ECS side whenever one
  comes.
- **Tools that list entities through a trait each store implements** —
  47 lines against 24, and each new store (2705's columns) owes an
  impl. The dump already holds everything a tool shows.
- **A transform hierarchy of the ECS's own, beside 2157's** — two
  propagation orders to keep equal. One store-free kit serves both
  stores.
- **2154's single buffer cleared at the end of a step** — a reader
  placed before its writer never sees the event. The double buffer
  costs nothing more in lines.

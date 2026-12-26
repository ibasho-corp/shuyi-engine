# An optional ECS: `bevy_ecs`, `hecs` or our own

Research for ticket 2904, measured **2026-12-01** on Nick's machine at
engine commit `a9844e3c`.
[ADR-0189](../adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
records the decision.

**Our own ECS wins, and the arena stays the default.** Every candidate
passed determinism, the text round trip and the `no_std` build. They
differ in cost:

- `bevy_ecs` steps as fast as the plain arena. It also adds 483 KB to a
  small game's `.wasm` (+13.6 %), 57 crates, 13 % to a clean build and
  10 % to a rebuild. It compiles `wasm-bindgen` and `js-sys` for the web,
  and it holds 14.5 MiB at 10 000 units where the others hold 2.6 to
  3.7 MiB.
- `hecs` with a layer of ours and our own ECS run at the same speed:
  about twice the arena's time at 1 000 units and 1.6 to 1.7 times at
  10 000. That is at most 0.5 ms a step, under 3 % of a frame.
- Our own adds 17.7 KB and no crate but itself, and its build times sit
  inside the base game's noise.
- Of the three, only our own keeps the store's ids and iteration order
  across a save and a load in general. Only our own and `hecs` take a
  kit's plain struct as a component unwrapped.

## The machine and the versions

- Intel Core Ultra 9 275HX (24 cores, 24 threads, 2.7 GHz base),
  63.4 GiB RAM, Windows 11 Pro 10.0.26300. The machine was quiet while
  the timings ran.
- rustc 1.100.0 (`0ef1bc386` 2026-11-09), `x86_64-pc-windows-gnu`, LLVM
  23.1.5; cargo 1.100.0; wasmtime 50.0.0.
- `bevy_ecs` 0.20.1 (released 2026-10-28), with `default-features =
  false` and only `serialize`, so `bevy_reflect` is off as ADR-0084 would
  use it. `std` comes with the harness's `std`; the `parallel` feature
  adds `multi_threaded`.
- `hecs` 0.11.2 (released 2026-10-04), with `default-features = false`
  and `row-serialize`.
- Our own: [`research/ecs/src/own/ecs/`](../../research/ecs/src/own/ecs/).
- The baseline: [`research/ecs/src/arena/`](../../research/ecs/src/arena/),
  a generational `Arena<T>` of plain structs written as a stand-in for
  2139's.

## The harness

[`research/ecs/`](../../research/ecs/) is a crate outside the engine's
workspace. The root `Cargo.toml` lists it under `exclude`, and its own
empty `[workspace]` gives it its own `Cargo.lock`, so no candidate enters
the engine's lock. Its [README](../../research/ecs/README.md) has the
commands.

**It stays until 2705 is done.** 2705 (units at scale) reuses it. 2705's
last commit deletes `research/ecs/`, its `exclude` line and its step in
CI's `determinism` job, and points this page's links at the commit
before.

- `src/scenario.rs` is the workload: plain values and pure functions in
  integers that name no store. A unit has `Pos`, `Vel`, `Unit` (a game id,
  never reused), `Hits` and sometimes the marker `Heavy`. The resources
  are `Params`, `Clock`, `NextUnit` and `Tally`.
- One step is: tick; every 10 ticks a churn (about 1 in 8 units
  despawn, about 1 in 6 survivors toggle `Heavy`, and as many new units
  spawn); move (heavy units only on even ticks, `Vel` written only on a
  bounce); collide on a 16-unit grid, in pairs in a fixed order; count,
  with `Added<Heavy>` and `Changed<Vel>` since the last count.
- `src/lib.rs` has the `Candidate` trait each store implements: `new`,
  `step`, `canonical` (every unit sorted by `Unit`, and the resources),
  `raw_hash` (what the store holds, in its own order with its own ids),
  `to_text` and `from_text`.
- `tests/determinism.rs` runs 300 units for 200 steps (20 churns) from
  seed 2904. Two runs must agree; every candidate's canonical hashes
  must equal the arena's; a world read back from its text at ticks 1, 37
  and 120 must step on 40 steps with canonical dumps equal to the
  original's, and the arena's and our own's with equal raw hashes too;
  and every hash must equal
  [`golden/hashes.ron`](../../research/ecs/golden/hashes.ron), natively
  and on `wasm32-wasip1`.
- `src/bin/bench.rs` times one step at 1 000 and 10 000 units.
- `src/sketches/` holds the sketches of what a world needs beyond a
  store (ADR-0189 §7).

The harness's test runs in CI's `determinism` job on `wasm32-wasip1`
under wasmtime, with `--features hecs,bevy,own`.

## Rule by rule

### 1. Determinism

| | arena | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- | --- |
| Two runs, canonical and raw hashes | equal | equal | equal | equal |
| Canonical hashes equal the arena's, all 201 | (reference) | equal | equal | equal |
| Native equals `wasm32-wasip1` (golden file) | equal | equal | equal | equal |
| Parallel equals single-threaded | – | equal, raw too (20 of 20 runs, 24 threads; natively only, CI's run on `wasm32` has no threads) | – (no scheduler) | – (not built) |
| Ids and order kept by a save and a load | yes, raw hash equal (the dump is the whole state) | **no**: other ids and order, canonical equal | ids and order here, **not in general**; the raw hash differs (its change ticks start over) | yes, raw hash equal |

Every candidate passed on the first run. What each needed, and what
each risks:

- **`bevy_ecs`.** Nothing special for one thread: ids, table order and
  change ticks are a function of the operations. The schedule is
  `.chain()`ed with `ambiguity_detection: LogLevel::Error`.
  - Its docs say query order "is not guaranteed".
  - A probe that removed the `.chain()` found five conflicting pairs,
    but none between the churn's `Commands` and the systems after it,
    whose order the despawns and spawns need. **Ambiguity detection
    doesn't see `Commands`.**
  - Its entity allocator is concurrent (`alloc(&self)`). Two unordered
    systems that spawn would get ids in thread-timing order. That is
    read from the code, not tested.
  - `Schedule::default()` turns multi-threaded whenever any crate in the
    build turns `multi_threaded` on, so a deterministic store sets its
    executor itself.
  - There is no public read of the free list, so a loaded world gets
    other ids and another table order.
  - On `wasm32-wasip1` the `parallel` build passes but runs serially:
    `bevy_tasks`' `multi_threaded` cfg is `not(wasm32)`.
- **`hecs`.** Archetypes are kept in creation order and rows in storage
  order with swap-remove. `TypeId` only keys a lookup map and sorts the
  columns inside an archetype, so it never decides the order.
  - The free list is last in, first out.
  - Its docs call `World::iter`'s order "arbitrary": it holds, but it is
    not a promise.
  - The row dump doesn't hold the free list. It held here only because
    the population is constant, so the free list is empty between
    steps. `World::freelist()` and `set_freelist()` exist; a save must
    add them.
- **Our own.** The order is a rule written in `src/own/ecs/query.rs`:

  > A query visits entities in the dense order of the shortest column
  > it requires (a `&T` or `&mut T` in the fetch; a `With`, `Added` or
  > `Changed` in the filter), the first named on a tie, the fetch before
  > the filter; when it requires none, in entity index order. A column's
  > dense order is its insertion order, a removal moving the last
  > element into the hole.

  - Ids are a slot and a generation, with a stack of free slots.
  - The dump holds the allocator and each column in its dense order, so
    a loaded world holds the same ids in the same order.
  - `TypeId` only finds a column, through a `BTreeMap` that is never
    walked.
  - It has no parallel scheduler: `World` uses `RefCell` and `Cell`, so
    it is `!Sync`.

### 2. State as text

Every candidate writes RON through serde (`crate::to_ron`, the engine's
writer) and reads it back. The round trip passes for all four.

| | arena | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- | --- |
| 300 units at tick 37: bytes, lines | 153 505, 5 443 | 45 198, 1 935 | 76 557, 3 762 | 188 661, 8 352 |
| Layout | the world struct: slots of whole structs, free list | per entity, parts by name, values inline | per entity by id, parts by name | the allocator, then one list per component |
| Ids in the text | a slot's place in the list | none | `u64` bits (`4294967296` is slot 0, generation 1) | `(index, generation)` before each value |
| Allocator kept | yes | no | no (free list left out) | yes |
| What loading needed | nothing | marking loaded parts as old through `bevy_ecs`'s tick internals | the schedule's ticks start over | `mark_seen` on the schedule |

A world of 3 units after 10 steps, cut to one unit each:

```ron
// arena
bodies: (slots: [Live(generation: 0, value: (unit: (0), pos: (x: 20, y: 14),
    vel: (dx: 2, dy: 3), hits: (0), heavy: None, vel_written: 6, heavy_inserted: 1)), …],
    free: [], len: 3)

// bevy_ecs
entities: [{ "heavy": (), "hits": (0), "pos": (x:12,y:50), "unit": (2), "vel": (dx:2,dy:0) }, …]

// hecs
entities: { 4294967298: { unit: (2), pos: (x: 12, y: 50), vel: (dx: 2, dy: 0), hits: (0), heavy: () }, … }

// our own
components: { "unit": [((index: 0, generation: 0), (0)), …],
              "pos":  [((index: 0, generation: 0), (x: 20, y: 14)), …], … }
```

(The writer puts each field on its own line; the samples are joined here
to fit.)

Our own is the hardest for a person to read: one unit's parts sit in
five lists, and each value repeats its id as a struct. `hecs`'s rows read
best. `bevy_ecs`'s rows are the smallest, but they carry no id.
ADR-0189 §3 keeps what our own's dump holds and gives it `hecs`'s row
layout.

Leaving the change ticks out and marking a loaded world as seen (the
last row of the table) holds only for this workload. A write by a
system that runs after its reader is new to that reader on the next
run; saved between the two, it is lost. The workload has no such pair,
so the round trip test passed. ADR-0189 §3 keeps the ticks in the dump
and the hash instead.

### 3. `no_std` with `alloc`

`cargo build --lib --no-default-features --features <candidate> --target
thumbv7em-none-eabihf`, the same check as 3005's gate (it links no
binary):

| | arena | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- | --- |
| Builds | yes | yes | yes | yes |
| Crates in its normal tree, the harness included | 9 | 61 | 13 | 9 |

`bevy_ecs` gets there through `portable-atomic`'s `fallback` (from
`bevy_platform`, `async-task`, `atomic-waker`, `concurrent-queue` and
`heapless`). No `critical-section` feature was needed: thumbv7em has
compare-and-swap. `hecs` is `#![no_std]` with `alloc` itself. Our own
uses `serde` and nothing else.

### 4. The web build without `wasm-bindgen`

`cargo tree --no-default-features --features <candidate> --target
wasm32-unknown-unknown -e normal -i <crate>`:

| | arena | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- | --- |
| `wasm-bindgen` in the tree | no | **yes, 0.2.130** | no | no |
| `js-sys` in the tree | no | **yes, 0.3.107** | no | no |
| The game's `.wasm` imports (rule 6's games) | the base game's 148, all `env` | the same 148 | the same 148 | the same 148 |

`bevy_tasks` 0.20.1 depends on `web-task` for every `wasm32` build, and
`web-task` on `wasm-bindgen` and `js-sys`, whatever features are on. It
calls them only under `bevy_platform`'s `web` cfg, which no `bevy_ecs`
feature turns on. So the linked `.wasm` imports nothing new: each
candidate game's import list equals the base game's
(listed from each `.wasm`'s import section by a short script, then
compared with `diff`). Not run in a browser.
`bevy_ecs` passes at the link, not in the tree: a later `bevy_tasks` that
calls `web-task` without the cfg would bring `__wbindgen` imports.

### 5. Compile time

Five copies of the game `cargo xtask compile-times` builds (`shuyi new
--template grid`), each with its own target folder:

- `base` is unchanged.
- Each candidate's game adds one dependency to its rules crate and
  `crates/rules/src/crowd.rs` (about 55 lines): eight members with
  `Place` and `Speed`, `Heavy` on every third, one system that moves
  every member without `Heavy`, and `crowd(turn)`, which counts those
  right of the middle. The stage's view prints it beside the turn, so
  nothing is dead code.
- The arena's and our own's stores are the harness's, copied as `no_std`
  crates.

Each game was timed as `compile_times.rs` times one. RUSTFLAGS were
unset, and seconds were read from cargo's `Finished … in`. The steps:

- a clean `cargo build`;
- three times, the reference crate's clean build into a fresh
  `--target-dir`, then the game's rebuild after a one-line comment
  appended to `crates/game/src/main.rs`;
- a clean `cargo check`, then three `check`s after a one-line change.

A second script added what `compile_times.rs` doesn't measure: the
rebuild after a comment appended to `crowd.rs` (`lib.rs` for `base`),
median of three.

| game | clean build | rebuild (median) | reference | rebuild ÷ reference | clean check | check rebuild | rebuild after the rules file | crates |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| base | 32.39 | 1.58 | 1.72 | 0.919 | 12.37 | 0.26 | 2.31 | 159 |
| arena | 32.07 | 1.69 | 1.76 | 0.914 | 12.09 | 0.26 | 2.30 | 160 |
| `bevy_ecs` | **36.52** | 1.74 | 1.73 | **1.012** | 12.57 | **0.32** | 2.41 | **216** |
| `hecs` | 32.14 | 1.66 | 1.79 | 0.927 | 12.14 | 0.26 | 2.33 | 162 |
| our own | 31.73 | 1.63 | 1.75 | 0.937 | 12.30 | 0.26 | 2.42 | 160 |

(seconds; the ratio is the median of the three rebuild-over-reference
pairs, as `Times::ratio` takes it, and `tools/compile-budget.ron` holds
its budget on it. "crates" counts every resolve node of `cargo metadata`
but the workspace's own, as `compile_times` does.) The xtask's own run of
the same base game gave a ratio of 0.968 and a rebuild of 1.64 s.

The arena, `hecs` and our own sit inside the base game's noise (our
own's rules rebuilds were 2.22, 2.51 and 2.42 s). `bevy_ecs` moves every
number: +4.1 s (+13 %) on the clean build, +0.09 (+10 %) on the ratio,
the `check` rebuild from 0.26 to 0.32 s. It adds 57 crates (+36 %),
proc-macro crates among them; `mutants` (through `variadics_please` and
`unsynn`) has no license text, as the web build's notices warn. `hecs`
adds 3 crates (`hecs`, `foldhash`, `spin`).

### 6. Size

`CARGO_TARGET_DIR=<game>/target cargo shuyi web --release` in each game
(`lto = "thin"`, `codegen-units = 1`, `strip = true`, from the template):

| game | `.wasm` bytes | over base | gzip -9 bytes | over base |
| --- | --- | --- | --- | --- |
| base | 3 553 413 | | 1 160 498 | |
| arena | 3 554 711 | +1 298 (+0.04 %) | 1 161 165 | +667 |
| `bevy_ecs` | 4 036 398 | **+482 985 (+13.6 %)** | 1 310 966 | **+150 468 (+13.0 %)** |
| `hecs` | 3 606 655 | +53 242 (+1.5 %) | 1 179 909 | +19 411 (+1.7 %) |
| our own | 3 571 128 | +17 715 (+0.5 %) | 1 166 522 | +6 024 (+0.5 %) |

`wasm-opt` 133 crashed on this machine on every game's `.wasm`, the base
game's included, with any pass (exit 139), so `cargo shuyi web` skipped
it and these are the release `.wasm` before `wasm-opt`. The order should
hold after `-Oz`. The use is minimal (one query shape, one system); most
of `bevy_ecs`'s 483 KB is its fixed part (`World`, `Schedule`, the
executor).

### 7. Speed

`cargo run --release --bin bench`, the whole step (tick, churn, move,
collide, count), one world at a time. Two runs: 100 steps a run, 9 runs
after 50 warm-up steps; then 200 steps, 21 runs, 100 warm-up.
Microseconds per step, the median of each run's medians:

| | 1 000 units | × arena | 10 000 units | × arena |
| --- | --- | --- | --- | --- |
| arena | 21.5 | 1.0 | 257–315 | 1.0 |
| `bevy_ecs` | 24.3 | 1.13 | 257–266 | about 0.9–1.0 |
| `bevy_ecs`, multi-threaded | 59–72 | 2.7–3.4 | 368–381 | about 1.3 |
| `hecs` + our layer | 42.9 | 2.0 | 455–475 | about 1.6 |
| our own | 43.6 | 2.0 | 476–479 | about 1.7 |

- A step of 10 000 units takes at most 0.5 ms in every candidate, under
  3 % of a 16.7 ms frame.
- `bevy_ecs`'s multi-threaded executor is **slower** than its
  single-threaded one at both sizes. The workload is one chain, so only
  `par_iter_mut` in move runs in parallel, and move is cheap.
- `hecs`'s and our own's change detection is written by us: extra tick
  components in `hecs`, and ticks per component behind a `RefCell` per
  column in our own.
- The arena's 10 000-unit median moved between the two runs (315
  against 257).
- Per-system times were not taken.

Peak memory, one release binary per candidate, polled every 5 ms through
`Process.PeakPagedMemorySize64` (the whole process, runtime included):

| | 1 000 units | 10 000 units |
| --- | --- | --- |
| arena | 716 KiB | 2 632 KiB |
| `bevy_ecs` | 2 720 KiB | **14 804 KiB** |
| `hecs` + our layer | 1 072 KiB | 3 560 KiB |
| our own | 1 008 KiB | 3 824 KiB |

### 8. The API

| | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- |
| Components as plain structs | a derive on each; a kit's type needs a newtype (the orphan rule), and every access is `.0` | any `Send + Sync + 'static` type, no derive | any `'static` type, no trait, no derive |
| Systems as plain functions | yes | our layer: `fn(&mut World, &mut R, &mut CommandBuffer, Ticks)`, the whole world, no declared access | yes, functions of `Query`, `Res`, `ResMut`, `Commands` (up to 6), no macro crate |
| Queries with filters | `With`, `Without`, `Has`, `Option`, `Added`, `Changed` | `With`, `Without`, `Option`, `Entity`; ours add `Added` and `Written` as components | `With`, `Without`, `Has`, `Option`, `Entity`, `Added`, `Changed` |
| Resources | `Res`, `ResMut` | one plain struct handed to every system | `Res`, `ResMut`, registered by name |
| Change detection | `Added`, `Changed`, enforced by `Mut<T>` | ours; **not enforced**: a write through `&mut T` without `Written::write` goes unseen. `hecs`'s `ChangeTracker` diffs by `PartialEq` and misses a write of an equal value | `Added`, `Changed`, enforced by `Mut<T>` |
| Deferred commands | `Commands`, applied at a sync point | `CommandBuffer`, applied after each system | `Commands`, applied after each system, in queue order |
| Explicit schedule | `.chain()`, `.before`, `.after`, run conditions | ours: an ordered list | an ordered list (`Schedule::add`) |
| Missing | – | the layer is ours to finish | `Local<T>`, `.before`/`.after` with a cycle check, `get_many_mut`, tick wrap-around, id reservation for deferred spawns |

Our own has two limits that come from forbidding `unsafe` (ADR-0002 §9).
Queries iterate with a closure (`for_each`), because an iterator that
lends `&mut` across two columns needs `unsafe`. And the access check is
a `RefCell` per column. So two queries of one system that need one
column, one of them mutably, panic when the system runs, even when their
filters make them disjoint. `bevy_ecs` checks that when the schedule is
built.

The missing items would add about 135 code lines (the own agent's
estimate: `Local<T>` about 20, `.before`/`.after` about 50, the hash
about 10, tick wrap-around about 20, `get_many_mut` about 15, id
reservation about 20). That makes about 1 100 lines for 2107's
single-threaded module, before 2108's parallel schedule.

### 9. License, default features, maintenance

Checked on 2026-12-01 through the crates.io API, `cargo info`, `cargo
tree --format '{p} | {l}'` and GitHub's API.

| | `bevy_ecs` 0.20.1 | `hecs` 0.11.2 | our own |
| --- | --- | --- | --- |
| License | MIT OR Apache-2.0 | MIT OR Apache-2.0 (`hecs-macros` Apache-2.0, not used) | MIT OR Apache-2.0 |
| Licenses in its tree | all on ADR-0002 §8's list (MIT or Apache, MIT, Zlib, Unlicense OR MIT, Unicode-3.0) | the same | `serde` only |
| Default features | `std`, `bevy_reflect`, `async_executor`, `backtrace`: all must go (ADR-0004 §7). Never `debug` (pulls `rand`), `hotpatching` (pulls `subsecond`) or `trace` | `std`: harmless | – |
| MSRV | 1.95.0 | 1.81 | ours |
| Releases | a breaking minor every 3 to 5 months (0.14 2024-07 … 0.20 2026-10-08) | 0.10.5 2024-05, then nothing for 20 months; 0.11.0 2026-01, 0.11.1 2026-07, 0.11.2 2026-10-04 | ours |
| Last commit | 2026-12-01 | 2026-11-11 | – |
| Owners | `cart` and the Bevy org's publish team | one, `Ralith` (500 commits; the next has 41) | us |
| Open issues | 528 labelled `A-ECS` | 19 issues, 15 PRs | – |

`heapless` (through `bevy_tasks`, on targets without atomics) had nine
RustSec advisories published on 2026-11-19, fixed in 0.9.4, which the
harness's lock resolves.

### 10. The description of a game's types (ADR-0084)

Starting from [*How the ECS candidates of 2904
fit*](2907-game-types.md#how-the-ecs-candidates-of-2904-fit):

- **`bevy_ecs`, `bevy_reflect` off: fits, with a registry of ours.**
  The dump's names are given at registration (`component::<Pos>("pos")`)
  and the values go through serde, in 148 code lines with no
  reflection. Without the `debug` feature, `bevy_ecs`'s own component
  names are the placeholder "<Enable the debug feature to see the
  name>"; with it they are `type_name`, which ADR-0084 §3 forbids. Its
  `ComponentId` depends on which type the code touched first, so it can
  never be written. Its own world serialization needs `bevy_reflect`.
- **`hecs`: fits directly.** It has no reflection. `row-serialize` asks
  the game for each component's key, and the registered name is that
  key. A component left out of the serializing context is skipped in
  silence when written; an unknown name is an error when read.
- **Our own: fits directly.** The serde derives are the description and
  each component and resource has the name given at registration
  (`"pos"`, `"next_unit"`). `type_name` appears only in a panic's
  message.
- **Paths.** A JSON Pointer reads a dump by entity as
  `/entities/<id>/pos/x` for `hecs`'s rows and for ADR-0189's layout.
  Our own's measured layout gives `/components/pos/<place>/1/x`, which
  depends on storage order; that is one reason ADR-0189 changes it.

## Line counts

Code lines: no blank lines, no `//` lines, nothing after `#[cfg(test)]`
(`grep -v '^\s*//' | grep -cv '^\s*$'`).

| part | arena | `bevy_ecs` | `hecs` + our layer | our own |
| --- | --- | --- | --- | --- |
| The store | 117 (`store.rs`) | `bevy_ecs` | `hecs` | 279 (`entity.rs`, `column.rs`, `world.rs`) |
| Resources, queries, change detection, commands, schedule | (by hand in the systems) | `bevy_ecs` | 94 (`schedule.rs`) | 518 (`resource.rs`, `query.rs`, `change.rs`, `command.rs`, `schedule.rs`) |
| The dump | (serde derives) | 148 (`text.rs`) | 90 (`text.rs`) | 177 (`dump.rs`) |
| The ECS of our own, total | – | – | – | **992** (1 347 with comments), with `mod.rs` |
| The harness's adapter | 84 | 193 | 107 | 87 |
| The workload's systems | 118 | 164 | 111 | 108 |
| The text glue | 8 | (above) | (above) | 14 |

## What a world needs beyond a store

The sketches are in [`research/ecs/src/sketches/`](../../research/ecs/src/sketches/)
(17 tests). They run on `stand_in.rs`, a copy of the arena (91 lines)
and a minimal `World` (86 lines), since our own ECS wasn't written yet.
ADR-0189 §6 and §7 give the answers. The counts:

| question | shared, store-free | arena side | `shuyi-ecs` side | file |
| --- | --- | --- | --- | --- |
| Scenes, the ECS alone | file and remap 55, registry 53 | 0 (its serde dump) | 62 | `scene_file.rs`, `registry.rs`, `scenes_ecs_only.rs` |
| Scenes over a small store trait | the same 108 | 38 + `insert_at` 17 = 55; 47 more for each pair of arenas | 82 | `scenes_shared.rs`, `scenes_arena.rs` |
| Parent and child transforms | the parents kit, 53 | 18 | 16 | `transforms.rs` |
| A typed event queue | `Events<E>` and `Reader`, 39 | 21 | 23 | `events.rs` |
| State enter and exit hooks | a stage's 45; an entity's 22 | 15 | 21 | `hooks.rs` |
| One entity model: a listing trait | 3 + the tool 13 | 7 (`Columns`: 14) | 10 | `entities.rs` |
| One entity model: the tools read the dump | 24 | 0 | 0 | `entities.rs` |

## Commands

From the worktree's root, Git Bash. `$W` is `$(pwd -W)` on Windows and
`$PWD` on Linux.

```sh
# Rules 1 and 2, every candidate (26 library tests and 6 determinism tests)
cargo test --locked --manifest-path research/ecs/Cargo.toml --features arena,hecs,bevy,own,parallel,sketches
RUSTFLAGS="-D warnings" cargo clippy --locked --manifest-path research/ecs/Cargo.toml --all-targets --features arena,hecs,bevy,own,parallel,sketches

# Rule 1 on wasm32, as CI's determinism job runs it (add parallel: it passes, serially)
CARGO_TARGET_WASM32_WASIP1_RUNNER="wasmtime run --dir=$W::$W --env=CI=true" \
  cargo test --target wasm32-wasip1 --locked --no-fail-fast --manifest-path research/ecs/Cargo.toml --features hecs,bevy,own -- --nocapture

# Rule 3, each of arena, hecs, bevy, own
cargo build --locked --manifest-path research/ecs/Cargo.toml --lib --no-default-features --features own --target thumbv7em-none-eabihf
cargo tree --manifest-path research/ecs/Cargo.toml --no-default-features --features own --target thumbv7em-none-eabihf -e normal --prefix none | sed 's/ (\*)//' | sort -u | wc -l

# Rule 4, each candidate and each of wasm-bindgen, js-sys, web-sys, getrandom
cargo tree --locked --manifest-path research/ecs/Cargo.toml --no-default-features --features bevy --target wasm32-unknown-unknown -e normal -i wasm-bindgen

# Rule 5: the base game the xtask builds, then the same timing over five copies of its game
cargo xtask compile-times --dir <scratch>/games/ct --json --out <scratch>/ct-base.json

# Rule 6, in each game
CARGO_TARGET_DIR=<game>/target cargo shuyi web --release
gzip -9 -k target/wasm32-unknown-unknown/release/timed.wasm

# Rule 7
cargo run --release --locked --manifest-path research/ecs/Cargo.toml --features arena,hecs,bevy,own,parallel --bin bench -- --json bench.json
cargo run -q --release --locked --manifest-path research/ecs/Cargo.toml --features arena,hecs,bevy,own,parallel --bin bench -- --runs 21 --steps 200 --warmup 100 --json bench-long.json
# memory: one binary per candidate, polled from PowerShell
cargo build --release --locked --manifest-path research/ecs/Cargo.toml --no-default-features --features std,own --bin bench

# The sketches
cargo test --manifest-path research/ecs/Cargo.toml --features sketches --lib sketches
```

The text samples of rule 2 came from a scratch binary that depends on
the harness with `features = ["arena", "hecs", "bevy", "own"]`. For each
candidate it ran `C::new(2904, 3)`, ten `step()`s and `to_text()`, then
`C::new(2904, 300)` and 37 `step()`s.

## What was not measured

- A browser run of the candidate games. Rule 4 checked the import lists
  only.
- The sizes after `wasm-opt`, which crashed locally.
- A linked `thumbv7em` binary. Rule 3 builds libraries, as 3005's gate
  does.
- A parallel scheduler of our own. Its rule is ADR-0189 §3; 2108 builds
  and tests it.
- Per-system times.

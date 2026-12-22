---
id: "2705"
title: "Parked: Research: units at scale: an arena of structs, columns, or an ECS at 1 000, 5 000 and 10 000 units"
type: research
milestone: "Engine: real-time strategy"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["2116", "2139", "2170"]
nick_input: none
completed:
---

# 2705 — Research: units at scale, an arena, columns or an ECS

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.3): the genre packs wait until Shuyi Crew and Shuyi Studio are fully ready, and this is part of the real-time strategy pack. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-10-18 (`docs/decisions.md`): "I wanna be able to support high
unit count RTS games".

**From 2904 (done):** it researched an ECS as an opt-in module for any
game, against the same rules, and
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
chose one of our own, `shuyi-ecs` (2107). Reuse its harness in
`research/ecs/` (its `README.md` has the commands) and its numbers in
[`docs/research/ecs.md`](../../docs/research/ecs.md), and measure only
what is new here (columns, and the scale of an army):
- its `Candidate` trait and one module per store behind a feature: the
  arena (2170's `shuyi_core::Arena`, done), `hecs`, `bevy_ecs`
  and the ECS of our own, each with a dump and a hash;
- `tests/determinism.rs` with its golden table, `golden/hashes.ron`,
  already a step of its own in CI's `determinism` job on
  `wasm32-wasip1` (`--manifest-path research/ecs/Cargo.toml`);
- `src/bin/bench.rs`, which times a step at 1 000 and 10 000 units, and
  its no_std, web, size and compile-time commands.

Its workload is not this ticket's (five parts a unit, churn, a grid
collision and counts with `Added` and `Changed`, in integers), so this
ticket adds its own workload beside it, or writes `research/units-at-scale/`
over the same `Candidate` shape, whichever is shorter. At 10 000 units
2904 measured the arena at 257–315 µs a step, `bevy_ecs` at 257–266,
`hecs` with our layer at 455–475 and our own at 476–479.
[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§3 decides that the RTS module keeps its units in a table of columns
(`UnitTable`), not in an `Arena<T>` of structs. Its last bullet says this
ticket measures first.

[ADR-0003](../../docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)
§4 left a spike open: if an example needs thousands of things, compare
`hecs` and `bevy_ecs` against the engine's rules (determinism, WASM size,
compile time, a readable dump). This ticket is that spike, at the scale
of an RTS.

It needs 2139 (`Fx`, `FxVec2`, done), 2170 (`Arena<T>`, done) and 2116 (golden
tables, and the wasm32 runner of CI's `determinism` job). The core's
seeded random numbers and hash are there already (`shuyi_core::rng`,
`shuyi_core::hash`). The answer decides how 2707 is written.

## Nick input

None.

## Scope

**In:**
- **Four contenders**, each running the same workload:
  - **A:** `shuyi_core::arena::Arena<UnitStruct>` from 2170, one struct
    per unit;
  - **B:** a prototype column table as ADR-0015 §3 describes: one `Vec`
    per field, a generational id, an index from id to row, and removal
    by swapping the last row in. Write only what the workload needs;
  - **C:** `hecs`;
  - **D:** `bevy_ecs`, only if it builds for `wasm32-unknown-unknown`
    without `wasm-bindgen` (game ADR-0034). **From 2904 (done):**
    `bevy_ecs` 0.20.1 has `wasm-bindgen` and `js-sys` in its
    `wasm32-unknown-unknown` tree (through `bevy_tasks` and
    `web-task`) but links none of their imports
    (`docs/research/ecs.md`, rule 4). Check the version of the day the
    same way, with `cargo tree --target wasm32-unknown-unknown -i
    wasm-bindgen` and the `.wasm`'s import list. If it links them,
    record why and skip it.
  - Check each crate's license from its `Cargo.toml` and repository on
    the day (both are believed MIT OR Apache-2.0) and run `cargo deny
    check licenses` on the bench crate. Record the versions.
  - **From 2107 (done):** `shuyi-ecs`'s `World` is a fifth contender,
    E (it wraps no crate: ADR-0189 chose an ECS of our own), and if an
    ECS wins, the new ADR says which one 2707 builds on.
- **The workload**, the same for all four, in `Fx` only (no floats):
  - a 256 × 256 tile map, units placed by the core's seeded random
    numbers, half on each of two teams;
  - each step:
    1. **move:** each unit steers straight toward its own goal at its
       speed;
    2. **separation:** a naive uniform grid (a `Vec<Vec<u32>>` of cells
       is fine here; 2708 writes the real one) rebuilt each step; each
       unit sums a push away from neighbours inside a radius;
    3. **target pick:** each unit finds the nearest enemy within its
       range through the grid, ties broken by the unit's serial number;
  - every 10 steps, 1 % of the units are removed and as many spawned, so
    inserts and removals are measured too;
  - every unit has a `serial: u32` given at spawn, so the four contenders
    can be compared on equal terms whatever their ids look like;
  - sizes: 1 000, 5 000 and 10 000 units, 600 steps each.
- **What to measure**, per contender and size:
  1. **Step time, native**, release build: median and p99 over the 600
     steps, on one named machine (CPU, OS, toolchain). Wall time is fine
     here: this is research, not a gate (ADR-0008 §6).
  2. **Instructions per step:**
     - as a `.bench.ron` scenario through `shuyi bench` (3008, done);
     - if a scenario can't drive the workload, a counted proxy:
       counters in the workload for field reads, field writes and
       neighbour checks. The report
       says which method was used.
  3. **WASM size added:** a release `cdylib` per contender for
     `wasm32-unknown-unknown` with the web build's profile, minus an
     empty baseline.
  4. **Compile time:** a clean `cargo build --release` of each
     contender's feature, three runs, the median, with
     `cargo build --timings` saved.
  5. **Peak heap**, through a counting `GlobalAlloc` in the bench binary.
  6. **Determinism:**
     - a hash of every unit, in serial order, after every step;
     - two native runs give the same 1 000-step hash list;
     - native and wasm32 give the same list: the 1 000-step hash list
       is a golden table (2116's `shuyi_assets::golden`), and the bench
       crate joins the wasm32 run of CI's `determinism` job (or runs
       under the same runner locally). The crate is outside the
       workspace, so it joins as a step of its own with
       `--manifest-path research/units-at-scale/Cargo.toml`, and the
       last commit removes that step with the crate;
     - for `hecs` and `bevy_ecs`, write down what it took to make the
       result independent of query and archetype order.
  7. **Readability of a text dump:** a dump of 10 units from each, put in
     the report. Judge: one line per unit, every field shown, in a fixed
     order; and how much code the dump took.
- **The report**, `docs/research/units-at-scale.md`:
  - a table per measure (contenders × sizes);
  - the machine, the versions, the licenses with where and when they
    were checked;
  - the exact commands to reproduce it;
  - the verdict, rule by rule.
- **The outcome**, one of two:
  - **ADR-0015 §3 holds:** the report says so, and 2707 starts as
    written;
  - **an ECS wins on every rule:** write a new ADR (`write-adr` skill)
    that supersedes ADR-0015 §3, and in this PR update 2707's scope and
    the open RTS tickets written on its rows and columns (2708, 2711,
    2712, 2713 and 2717 among them).
- **Where the prototype code lives:** in a throwaway crate,
  `research/units-at-scale/`, listed under `exclude` in the root
  `Cargo.toml`, so this PR adds no `hecs` or `bevy_ecs` to the
  workspace's `Cargo.lock`. The last commit of the PR deletes the
  crate. The report links to the PR's commit before the deletion
  (GitHub keeps a PR's commits). 2707 writes `UnitTable` from scratch,
  with the report's lessons. `UnitId` serializes as one `u64`, the
  generation in the high 32 bits and the index in the low 32, as
  `shuyi-ecs`'s `Entity` and 2170's `Id<T>` do (ADR-0189 §3, §7).
  **From 2904 (done):** it left its harness in `research/ecs/` for this
  ticket. The same last commit deletes it too: the folder, its
  `exclude` line in the root `Cargo.toml`, and its step in CI's
  `determinism` job. It points `docs/research/ecs.md`'s links to
  `research/ecs/` at the commit before, and so for the research row of
  `docs/README.md`, which names `research/ecs/README.md`.
  **Either order with 3915:** if 3915 is done, the harness's step has an
  `if:` on `changes.yml`'s `ecs_research` output: the last commit
  deletes that output (its description, the `detect` and `workflow_call`
  outputs, its arms and its test in `gates.rs`) with the step; if not,
  nothing to do (3915 is closed with no work once the harness is gone).

**Out (do not do):**
- the real `UnitTable` (2707) and the real spatial grid (2708);
- any change to `Arena<T>` or to other tick stages (ADR-0003 §4 stays
  the rule for small stages);
- parallel passes (2717);
- adding `hecs` or `bevy_ecs` to the workspace.

## Implementation steps

1. Write `research/units-at-scale/` with the workload as a generic
   function over a small `Units` trait (spawn, remove, iterate, read and
   write a field), one implementation per contender behind a feature.
2. Check that all contenders reach the same hash after 600 steps at
   1 000 units. Fix the workload until they do; until then the timings
   compare different work.
3. Run the measures, natively and for the web.
4. Write `docs/research/units-at-scale.md`.
5. Write the superseding ADR and update 2707 and the RTS tickets built
   on its rows and columns, only if the verdict says so.
6. Delete the crate in the last commit, and 2904's `research/ecs/` with
   its `exclude` line and its CI step, and point the links to it at the
   commit before.

## Acceptance criteria

- [ ] `docs/research/units-at-scale.md` has a table for each of the seven
      measures, with every contender (or the reason one was skipped), at
      1 000, 5 000 and 10 000 units where the measure depends on size.
- [ ] The report states which instruction-count method was used.
- [ ] All contenders end with the same hash after 600 steps at 1 000
      units, and the report shows it.
- [ ] Each contender's 1 000-step hash list is the same twice natively
      and on wasm32, or the report says why not.
- [ ] The licenses of `hecs` and `bevy_ecs` are recorded with their
      source and date.
- [ ] The verdict is written. If it goes against ADR-0015 §3, the new
      ADR exists, and 2707 and the RTS tickets built on its rows and
      columns are updated.
- [ ] This PR adds no `hecs` or `bevy_ecs` to the workspace
      `Cargo.lock`. At the end of the PR, `research/units-at-scale/`
      is gone, and so is 2904's `research/ecs/` with its `exclude`
      line and its CI step; `docs/research/ecs.md` and
      `docs/README.md` link the commit before.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Equivalence: the four contenders' hashes after 600 steps at 1 000
  units are equal.
- Determinism: native twice, and native against wasm32 through the
  golden table, for each contender.
- No other tests: the code is deleted.

## Completion notes

---
id: "2705"
title: "Parked: Research: units at scale: an arena of structs or columns at 1 000, 5 000 and 10 000 units"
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

# 2705 — Research: units at scale, an arena or columns

> **Parked** (Nick, 2026-12-16, `docs/decisions.md`, D-2026-12-16.3): the genre packs wait until Shuyi Crew and Shuyi Studio are fully ready, and this is part of the real-time strategy pack. Nobody starts it until Nick unparks it. Whoever unparks it sets `status: todo` and drops `Parked:` from the title.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Nick, 2026-10-18 (`docs/decisions.md`): "I wanna be able to support high
unit count RTS games".

[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§3 decides that the RTS module keeps its units in a table of columns
(`UnitTable`), not in an `Arena<T>` of structs. Its last bullet says this
ticket measures first. The answer decides how 2707 is written.

**Whether an ECS wins is answered.** ADR-0015 §3 and
[ADR-0003](../../docs/adr/0003-game-styles-stages-two-kinds-of-simulation-cameras-and-projections.md)
§4 also asked for `hecs` and `bevy_ecs`, and an ECS replaces the columns
only if it wins on every rule. 2904 (done) measured both and an ECS of
our own against the arena
([`docs/research/ecs.md`](../../docs/research/ecs.md)), and none can win
the size rule: they add 53 242, 482 985 and 17 715 bytes to a small
game's `.wasm`, where the arena adds 1 298. `bevy_ecs` also adds 57
crates and holds 14 804 KiB at 10 000 units against 2 632.
[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
made the ECS an opt-in module, `shuyi-ecs` (2107), beside the arena.
2904's workload had no columns and wasn't an army, so its speeds don't
answer arena against columns: that is what is left here.

It needs 2139 (`Fx`, `FxVec2`, done), 2170 (`Arena<T>`, done) and 2116
(golden tables, and the wasm32 runner of CI's `determinism` job). The
core's seeded random numbers and hash are there already
(`shuyi_core::rng`, `shuyi_core::hash`).

2904's harness, `research/ecs/`, has a `Candidate` trait, a determinism
test and `src/bin/bench.rs` to copy from. **Either order with 3915:** if
3915 is done, the harness is gone from the tree: read it at the commit
`docs/research/ecs.md` links; if not, read it in `research/ecs/`, and
leave it there (3915 deletes it).

Amended 2026-12-22 (audit): two contenders and five measures instead of
five and seven, since 2904 settled the ECS question, and the ECS
harness's life no longer hangs on this parked ticket.

## Nick input

None.

## Scope

**In:**
- **Two contenders**, each running the same workload:
  - **A:** `shuyi_core::Arena<UnitStruct>` from 2170, one struct per
    unit;
  - **B:** a prototype column table as ADR-0015 §3 describes: one `Vec`
    per field, a generational id, an index from id to row, and removal
    by swapping the last row in. Write only what the workload needs.
- **The workload**, the same for both, in `Fx` only (no floats):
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
  - every unit has a `serial: u32` given at spawn, so the two can be
    compared on equal terms whatever their ids look like;
  - sizes: 1 000, 5 000 and 10 000 units, 600 steps each.
- **What to measure**, per contender and size:
  1. **Step time, native**, release build: median and p99 over the 600
     steps, on one named machine (CPU, OS, toolchain). Wall time is fine
     here: this is research, not a gate (ADR-0008 §6).
  2. **Instructions per step:** Callgrind over the bench binary on
     Linux, or, if it can't run, counters in the workload for field
     reads, field writes and neighbour checks. The report says which.
     (`shuyi bench` plays a game's tool program, not a bench binary.)
  3. **Peak heap**, through a counting `GlobalAlloc` in the bench binary.
  4. **Determinism:** a hash of every unit, in serial order, after every
     step. Two native runs and a wasm32 run give the same 1 000-step
     list, which is a golden table (2116's `shuyi_assets::golden`),
     checked under the `determinism` job's wasm32 runner, run by hand.
  5. **Readability of a text dump:** a dump of 10 units from each, put in
     the report. Judge: one line per unit, every field shown, in a fixed
     order; and how much code the dump took.
- **The report**, `docs/research/units-at-scale.md`: a table per measure
  (contenders × sizes), the machine and the versions, the exact commands
  to reproduce it, and the verdict, rule by rule.
- **The outcome**, one of two:
  - **ADR-0015 §3 holds:** at 5 000 units, B's median step takes at most
    three quarters of A's. 2707 starts as written;
  - **the columns don't pay for their code:** they save less than that.
    Write a new ADR (`write-adr` skill) that supersedes ADR-0015 §3 with
    an `Arena<Unit>`, and in this PR update 2707's scope and the open RTS
    tickets written on its rows and columns (2708, 2711, 2712, 2713 and
    2717 among them).

  Either way, ADR-0015 stops saying that this ticket times `hecs` and
  `bevy_ecs` (§3's last bullet, and *An ECS* in its alternatives), and
  cites `docs/research/ecs.md` instead.
- **Where the prototype code lives:** in a throwaway crate,
  `research/units-at-scale/`, listed under `exclude` in the root
  `Cargo.toml`. The last commit of the PR deletes the crate. The report
  links to the PR's commit before the deletion (GitHub keeps a PR's
  commits). 2707 writes `UnitTable` from scratch, with the report's
  lessons. `UnitId` serializes as one `u64`, the generation in the high
  32 bits and the index in the low 32, as `shuyi-ecs`'s `Entity` and
  2170's `Id<T>` do (ADR-0189 §3, §7).

**Out (do not do):**
- timing `hecs`, `bevy_ecs` or `shuyi-ecs` again (2904);
- the real `UnitTable` (2707) and the real spatial grid (2708);
- any change to `Arena<T>` or to other tick stages (ADR-0003 §4 stays
  the rule for small stages);
- parallel passes (2717).

## Implementation steps

1. Write `research/units-at-scale/` with the workload as a generic
   function over a small `Units` trait (spawn, remove, iterate, read and
   write a field), one implementation per contender.
2. Check that both reach the same hash after 600 steps at 1 000 units.
   Fix the workload until they do; before that, the timings compare
   different work.
3. Run the measures.
4. Write `docs/research/units-at-scale.md` and amend ADR-0015.
5. Write the superseding ADR and update 2707 and the RTS tickets built
   on its rows and columns, only if the verdict says so.
6. Delete the crate and its `exclude` entry in the last commit.

## Acceptance criteria

- [ ] `docs/research/units-at-scale.md` has a table for each of the five
      measures, with both contenders, at 1 000, 5 000 and 10 000 units
      where the measure depends on size.
- [ ] The report states which instruction-count method was used.
- [ ] Both contenders end with the same hash after 600 steps at 1 000
      units, and the report shows it.
- [ ] Each contender's 1 000-step hash list is the same twice natively
      and on wasm32, or the report says why not.
- [ ] The verdict is written against the three-quarters rule. If it goes
      against ADR-0015 §3, the new ADR exists, and 2707 and the RTS
      tickets built on its rows and columns are updated.
- [ ] ADR-0015 cites `docs/research/ecs.md` for the ECS question.
- [ ] At the end of the PR, `research/units-at-scale/` is gone.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Equivalence: the two contenders' hashes after 600 steps at 1 000
  units are equal.
- Determinism: native twice, and native against wasm32 through the
  golden table, for each contender.
- No other tests: the code is deleted.

## Completion notes

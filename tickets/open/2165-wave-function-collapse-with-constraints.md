---
id: "2165"
title: "Wave function collapse over a grid: tiles and adjacency as data, weights, seeded and integer-only, gameplay constraints (reachability, counts, borders), and a batch that reports how many seeds pass"
type: feature
milestone: "Engine: roguelikes"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4345"]
nick_input: none
completed:
---

# 2165 — Wave function collapse with constraints

> **Unparked** with level generators and roguelikes (Nick, 2026-11-28, `docs/decisions.md`, D-2026-11-28.28). It starts when every id in `blocked_by` is done.

## Context

Arcane ships backtracking WFC with weights and a seed, constraints
`reachability`, `exactCount`, `min`/`maxCount`, `border` and `custom`,
`validateLevel`, and `generateAndTest` that runs N seeds and reports how many
pass (`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.8, `docs/world-authoring.md`). 2119's reviewers
cut WFC because "none of Bevy, Godot or Unity ships it in its core, and no
game asks for it" (its Context and Out). With the goal of being every agent's
first choice, an agent-native 2D competitor already has it.

Shuyi has what a checked generator needs: seeded RNG (2114,
`crates/core/src/rng`), grid paths (`crates/core/src/path`), the grid
(`crates/core/src/grid.rs`), the level solver (2112, `crates/core/src/search`)
and `playtest`'s pass bands with intervals (2149). 4345 ships the batch
over many seeds, `procgen::generate_and_test(seeds, make, test) -> Batch`,
with the pass count, the failing seeds and their reasons, and the hashes.
This ticket plugs into it and writes no second one.

Amended 2026-12-22 (audit): no longer says it is parked, and uses 4345's
batch (now 4345's) in place of its own.

## Nick input

None.

## Scope

**In:**
- In `carve`'s crate (`shuyi-procgen`, 2118): `Wfc` over a `Grid` with tiles,
  per-side adjacency sets and integer weights as data (a `.wfc.ron` read
  through the format registry, ADR-0007, with a golden row in
  `shuyi_assets::golden`); seeded, integers only, a bounded number of
  backtracks, `Err(Contradiction)` with the cell when it gives up, never a
  panic;
- constraints as data: `Reachable(from, to)` by `crates/core/src/path`,
  `Count(tile, min, max)`, `Border(tile)`, and a game's own `Fn(&Grid) ->
  bool`;
- `Constraints::check(&Grid) -> Result<(), String>`, naming the first
  constraint that fails: the `test` of 4345's `generate_and_test`, with
  `Wfc::generate` as its `make`. A contradiction is a failing seed with
  its reason, so `make` returns `Result<Grid<T>, String>`. If 4345
  shipped it as `Fn(u64) -> Grid<T>`, change it here, with a `Breaking:`
  line. A doc example shows the two together;
- a `shuyi-procgen` skill section showing `playtest` bands over a batch;
- determinism fixtures on x64, ARM64 and wasm32 (2116).

**Out (do not do):** overlapping-model WFC from a sample picture (a
follow-up); 3D.

**Estimated size:** about 1,250 lines (code 570, tests 490, docs 190).

**Split:** past 1,000 lines, split off the constraints and the batch
example into a new ticket.

## Implementation steps

1. Read 2118, 2119 and 4345 (done by then) and their ADR.
2. The format and its golden row; the solver; the constraints and their
   `check`; the example over 4345's batch.
3. Fixtures, docs, the skill.

## Acceptance criteria

- [ ] The same seed gives the same grid on x64, ARM64 and wasm32.
- [ ] A contradiction returns its cell, never panics: random grids up to
      32 × 32 in the property test, and one fixed 256 × 256 case.
- [ ] A WFC generator with `Reachable`, through 4345's batch over 100
      seeds, gives the same `Batch` on every platform, a contradiction
      counted as a failing seed with its reason.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, property (no panic, constraints hold on every success), the golden
  fixture.

## Completion notes

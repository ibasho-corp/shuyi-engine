---
id: "2165"
title: "Wave function collapse over a grid: tiles and adjacency as data, weights, seeded and integer-only, gameplay constraints (reachability, counts, borders), and a batch that reports how many seeds pass"
type: feature
milestone: "Engine: roguelikes"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2119"]
nick_input: none
completed:
---

# 2165 — Wave function collapse with constraints

**Parked** with the roguelikes (2118–2121, 2735): it starts when Nick unparks
them (`docs/ROADMAP.md`, *Parked*), or alone if he says yes to it (Q7).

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
and `playtest`'s pass bands with intervals (2149).

## Nick input

None once unparked.

## Scope

**In:**
- In 2119's crate (`shuyi-procgen`, 2118): `Wfc` over a `Grid` with tiles,
  per-side adjacency sets and integer weights as data (a `.wfc.ron` read
  through the format registry, ADR-0007, with a golden row in
  `shuyi_assets::golden`); seeded, integers only, a bounded number of
  backtracks, `Err(Contradiction)` with the cell when it gives up, never a
  panic;
- constraints as data: `Reachable(from, to)` by `crates/core/src/path`,
  `Count(tile, min, max)`, `Border(tile)`, and a game's own `Fn(&Grid) ->
  bool`;
- `generate_and_test(seeds, constraints)` answering pass count and the
  failing seeds, and a `shuyi-procgen` skill section showing `playtest`
  bands over it;
- determinism fixtures on x64, ARM64 and wasm32 (2116).

**Out (do not do):** overlapping-model WFC from a sample picture (a
follow-up); 3D.

**Estimated size:** about 1,400 lines (code 650, tests 550, docs 200).

**Split:** past 1,000 lines, split off the constraints and `generate_and_test`
into a new ticket.

## Implementation steps

1. Read 2118 and 2119 (done by then) and their ADR.
2. The format and its golden row; the solver; the constraints; the batch.
3. Fixtures, docs, the skill.

## Acceptance criteria

- [ ] The same seed gives the same grid on x64, ARM64 and wasm32.
- [ ] A contradiction returns its cell, never panics, for every grid size up
      to 256 × 256 in the property test.
- [ ] `generate_and_test` over 100 seeds with `Reachable` reports the same
      pass count on every platform.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, property (no panic, constraints hold on every success), the golden
  fixture.

## Completion notes

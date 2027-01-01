---
id: "4343"
title: "Paths over a grid take a rule for each step, from one tile to the next: one-way passages, doors open from one side, ledges to jump down"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2151"]
nick_input: none
completed: 2026-12-31
---

# 4343 — Paths over a grid take a rule for each step, from one tile to the next: one-way passages, doors open from one side, ledges to jump down

## Context

A request from a game on the engine.

1. **The game ticket:** game#0338. It is not a blocker of this one.
2. **The job in one sentence:** find where a piece can go, how far a goal
   is and the way there, on a map where a step may be allowed one way and
   not back.
3. **No friction review:** a missing feature. The game builds a path cost
   in five places, and each would have to go round the engine.
4. **The generic shape:** `reachable_on`, `flow_field_on` and `find_path`
   (`crates/core/src/path.rs`, `path/find.rs`) and
   `GoalDistance::distance` (`crates/core/src/threat.rs`) take only what a
   tile costs to enter, `Fn(Pos) -> Option<u32>`. The rule wanted depends
   on the step: `Fn(from, to) -> Option<u32>`, the cost of walking from
   `from` onto `to`, or none.
5. **An example from another genre:** a sliding-block puzzle's conveyor
   belts, a dungeon crawler's trapdoors, a platform puzzle's drop-down
   ledges.

**The trap.** `flow_field_on` searches from the goals outwards, so it
walks each step backwards. A rule for steps must be asked in the walker's
direction there too: `rule(neighbour, tile)`, never `rule(tile,
neighbour)`. Asked the wrong way round, it leads every walker to the
closed side of a door.

## Nick input

None.

## Scope

**In:**
- A form of each search that takes the rule for a step, on any
  `Topology`: `reachable_by`, `flow_field_by`, `find_path_by` and
  `GoalDistance::distance_by` (working names). The rule is always asked as
  a walker would step: `(from, to)`.
- The forms of today call them with a rule that ignores `from`, and give
  the same answers, costs and paths, ties included.
- **Corners.** A diagonal passes two straight tiles. A tile beside it is
  open when the rule lets a walker step onto it from the diagonal's start.
  The module's docs say so, and a wall between two tiles then closes the
  corner.
- `Topology::step_weight` stays: it knows weights, not rules.
- `GoalDistance::distance_by` keeps entering a goal free, but only by a
  step the rule allows.
- **On top of 2151:** its `reachable_with_stops_on` and `walk_cost_on` get
  the same form, so tiles that end a move and one-way steps work together.
  A stopping tile is entered only from a neighbour the rule lets step onto
  it, in 2151's tie order. A drawn path with a step the rule forbids fails
  there as `Closed`.
- **Either order with 2198:** if 2198 is done, the rule is asked under its
  bucket queue; if not, nothing to do (2198 keeps the rule's arguments).
- **Either order with 2182:** if 2182 is done, its dense `find_path` takes
  the rule, and its corners asked once are asked once for each expanded
  tile; if not, 2182 keeps the rule's arguments.
- Additive: no break to the public API, no dependency. The game's PR that
  moves the pin follows this one.

**Out (do not do):**
- What makes a step one-way (a door, a ledge): the game's rule.
- Pushes, jumps and other moves that are no walk.
- Drawing a one-way tile, and the path arrow.
- The generic `search`, whose neighbours already know both ends.

**Estimated size:** about 600 lines (code 200, tests 320, docs 80).

## Implementation steps

1. Write the slow answer first, as a test helper: a search over every step
   of a small map, by the rule.
2. Give `dijkstra` the step's two ends in place of `leave` and `enter`
   apart, keeping its order of expansion.
3. Add the forms, 2151's two among them, and make today's call them.
4. Time `reachable` and `flow_field` before and after on a 64 × 64 map:
   the forms of today may not get slower.
5. Docs: the module's rules, `skills/shuyi-stage-grid/SKILL.md`, the
   book's grid chapter.

## Acceptance criteria

- [x] On a corridor with a one-way step, `reachable_by` reaches past it from one side and not from the other.
- [x] `flow_field_by` gives a distance on the open side and `None` on the closed side of the same step.
- [x] `find_path_by` goes round a door that only opens from the other side.
- [x] A stopping tile beside two neighbours, one of them behind a one-way step, is entered from the other, and `walk_cost`'s form refuses the closed step with its index.
- [x] Every existing path test passes unchanged, and a property test holds the old and new forms equal for a rule that ignores `from`.
- [x] `reachable` and `flow_field` take no more instructions than before, within 3 %.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above, four-way and eight-way, a wall between two tiles
  beside a diagonal among them.
- Property: on random small maps with random one-way steps, each form
  agrees with the slow answer, and every path found takes only allowed
  steps.

## Completion notes

`reachable_by`, `reachable_with_stops_by`, `walk_cost_by`, `flow_field_by`,
`find_path_by` and `GoalDistance::distance_by` take `step(from, to)`, asked
the way a walker steps. The `_on` forms, `find_path` and `walk_cost_on` call
them with a rule that ignores `from`. `flow_field_on` keeps its own call of
the one Dijkstra, so it still asks each tile's cost once.

- **A tile nothing enters has no flow distance** (and no
  `GoalDistance::distance_by`), though `reachable_by` and `find_path_by`
  walk from it. A rule alone can't tell it from a wall, and a rule that
  ignores `from` must answer as `flow_field_on` does.
- `distance_by` takes a `Topology`; `distance` stays four-way.
- **Instructions** (callgrind, a 64 × 64 map, 200 runs each, Rust 1.99.1,
  musl): `reachable` 329.9M before, 277.9M after; `flow_field` 370.7M
  before, 306.5M after; `find_path` 1249.6M and 1252.8M. With the search's
  `steps_by` iterator kept it was 375M and 408M, 10 to 14 % worse; a plain
  loop over the directions fixed that.
- **Same answers:** a temporary test held the new code equal to the old on
  3,000 random maps (reach, stops, paths, ties, both topologies and every
  corner rule, flow fields, partial paths). `by.rs` keeps the property tests.

Book: none, the book has no chapter on paths over a grid; the module docs,
the grid guide and the grid skill carry it.

Game: game#0338

Follow-ups: none

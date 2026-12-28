---
id: "2151"
title: "Reach with tiles that end a move when entered, and the cost of a drawn path with the step it fails at"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-28
---

# 2151 — Reach with tiles that end a move, and a drawn path's cost

## Context

A request from the game.

1. **The game ticket:** game#1419, which puts the game's movement on this
   once it lands
   (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1419-movement-on-the-engines-stopping-reach.md`).
   It is not a blocker of this one.
2. **The job in one sentence:** work out where a piece can move when some
   tiles may be entered but end the move there (a zone of control), and
   check an arrow the player drew tile by tile: its cost, or the step
   where it goes wrong and why.
3. **The friction numbers:** sweep game#1397 (2026-11-27). The game would
   keep about 40 lines: which tiles stop (next to an enemy that holds a
   stance), its step costs and its hostile tiles, as closures. It
   measures about 130 code lines in `crates/core/src/movement.rs` at its
   pin 230080d: a `Reach` that wraps `shuyi_core::path::Reach` with a
   `stops` list (about lines 169–240), the search that enters each
   stopping tile from its cheapest neighbour of the walk (about 352–382),
   and `path_cost` with its `PathError` (about 101–166, 400–450). About
   3×.
4. **The generic shape:** in `shuyi_core::path`, each on any `Topology`
   with a four-way form of the short name, as `reachable_on` and
   `reachable` are:
   - `reachable_with_stops_on(topology, width, height, start, budget,
     cost, stops)` and `reachable_with_stops`: `cost(pos) -> Option<u32>`
     as `reachable` has it, and `stops(pos) -> bool` for tiles that may be
     entered but not left. The walk goes on from every other tile, and
     from the start even if it stops. Each stopping tile is entered from
     its cheapest neighbour of the walk, the first in direction order on
     a tie, if that is within budget. The `Reach` it gives holds both:
     `cost`, `contains`, `path_to` and `tiles` cover the stopping tiles,
     `is_stop(pos)` says which they are.
   - `walk_cost_on(topology, path, cost, stops) -> Result<u32,
     StepError>` and `walk_cost`: every step one that
     `Topology::step_weight` allows, each entered tile with a cost, no
     step leaving a stopping tile entered after the start; `StepError {
     index, kind }` with `kind` one of `Empty`, `NotAdjacent` (a diagonal
     the corner rule forbids too), `Closed`, `Stopped`. The budget check
     stays the caller's (it knows its own error).
5. **An example from a game that isn't tactics:** none outside the grid;
   a board game with zones of control (a wargame's hex-less grid, a
   Wesnoth-like) is the user, so it is the tactics kit's.

The engine's one Dijkstra already has the hook: `dijkstra` in
`crates/core/src/path.rs` takes `leave: Fn(Pos) -> Option<u32>`, and a
tile whose `leave` is `None` keeps its cost and is never expanded. So
stops are one closure. Only the tie differs: the Dijkstra enters a tile
from the neighbour it expanded first, the smallest `(cost, y, x)`.

**Either order with 2198:** if 2198 is done, the stops go through the
`leave` of its bucket queue; if not, nothing to do (2198 keeps `leave`).

**Either order with 2199:** if 2199 is done, a reach holds compact arrays:
put the stopping tiles in them, each one's entry as the direction it was
entered by; if not, nothing to do (2199 moves the stopping tiles into its
arrays).

Amended 2026-12-22 (audit): built on the Dijkstra's own `leave` hook, on
any topology, with the tie rule spelled out.

## Nick input

None.

## Scope

**In:**
- `crates/core/src/path.rs`: `reachable_with_stops` and `walk_cost`, each
  with its `_on` form, `Reach::is_stop` (and the stopping tiles inside
  the existing `Reach`), `StepError`, `StepErrorKind`
  (`#[non_exhaustive]`).
- **The tie order is a requirement:** a game's recorded battles replay
  only if the entry neighbour is "cheapest, then first in `Dir::ALL`",
  exactly as the game's `movement.rs` picks it today. "First in
  `Dir::ALL`" can be read from the stopping tile towards the neighbour or
  the other way round: the worker reads which in the game's search first,
  writes it in the doc comment, and a test pins it. Eight-way uses
  `Dir8::ALL`, whose straight steps are in `Dir::ALL`'s order.
- `reachable` unchanged; additive: no break to the public API.

**Out (do not do):**
- What makes a tile stop or a tile closed (units, stances, sides): the
  caller's closures.
- Threat areas over this reach: `strike_area` (`threat.rs`) takes a
  `&TileSet`, so a game hands it `reach.tiles()`, stopping tiles
  included, and nothing there changes.

## Implementation steps

1. Add stopping tiles to `Reach` (a `TileSet` and their entries) without
   changing a plain `reachable`'s answer.
2. `reachable_with_stops_on`: one `dijkstra` call with `leave = |p| (p ==
   start || !stops(p)).then_some(0)`, then one pass over the stopping
   tiles reached, the start left out. It sets each one's `prev` to the
   first neighbour, in the tie order, that may be left, that a step of
   the topology joins to it (its corner rule applied), and whose cost
   plus the step's weight times the tile's own is the tile's cost.
3. `walk_cost_on` from the game's `path_cost`, minus its unit lookups,
   over `Topology::step_weight`.
4. Tests, and a property test: every tile `reachable_with_stops` gives
   has a `path_to` that `walk_cost` accepts at that tile's cost.
5. Docs: `skills/shuyi-stage-grid/SKILL.md`; the book's grid chapter.
6. The PR says the game's PR that moves the pin (game#1419) follows it.

## Acceptance criteria

- [x] On a 5 × 5 open grid, budget 4, with the ring around (2, 2)
      stopping: those tiles are in the reach and end their paths, and
      no tile past them is reached through them.
- [x] A stopping tile reachable from two neighbours at equal cost is
      entered from the first in `Dir::ALL`, read from the side the game
      reads it, in a case where the smallest `(y, x)` would be the other.
- [x] A start that is itself a stopping tile can be left.
- [x] Eight-way with `Diagonals::OCTILE`: a stopping tile is entered by a
      diagonal at 14 times its cost, and never past a closed corner.
- [x] `walk_cost` on a path that leaves a stopping tile fails with
      `kind: Stopped` and the index of that tile; a diagonal step with
      `NotAdjacent`; a closed tile with `Closed`.
- [x] The property test passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cases above.
- Property: reach and walk cost agree, on both topologies.

## Completion notes

- `shuyi_core::path` has `reachable_with_stops` and `walk_cost`, each with
  an `_on` form, `Reach::is_stop`, `StepError` and `StepErrorKind`.
- **Tie order:** the game's search reads `Dir::ALL` from the stopping tile
  towards the neighbour (`pos.step(dir)`), so the engine does too.
- `walk_cost` takes no map size: `cost` answers `None` off the map.
- `Breaking: none`.
- `Book:` no chapter of the book covers the grid kit; the doctest, the
  `shuyi-stage-grid` skill and `docs/guides/top-down-grid.md` carry it.
- `Game:` game#1419 adopts it, in the game's PR that moves the pin.
- `Follow-ups:` none.

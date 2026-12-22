---
id: "4318"
title: "A grid game edits, saves, scans, turns and chases with engine calls"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/core/src/grid.rs", "crates/core/src/path.rs", "examples/hello-grid/src/rules.rs", "examples/trails/src/bots.rs", "skills/shuyi-stage-grid"]
---

# 4318 — Grid games edit, scan, turn and chase with engine calls

## Context

Found by the system audit of 2026-12-21. Four jobs that every grid game
has are missing from `shuyi-core`, so each game and example writes them.

- **Tile sets.** `TileSet` (`crates/core/src/grid.rs:377`) has no
  `remove`, can't be collected from tiles or looped over with `for`, and
  can't be saved, since it derives no serde. Visions of Shuyi builds a
  second set the size of the map to take one tile out. 2120 keeps the
  tiles a player remembers in a `TileSet`, and those belong in a save.
- **Chasing.** `flow_field` gives each tile its distance to the goal, and
  nothing gives the next step. Hello, Grid's `Chase`
  (`examples/hello-grid/src/rules.rs:456`) takes the neighbour with the
  least distance, and 2735 plans the same. That is wrong where ground
  has a cost. A neighbour at distance 1 that costs 10 to enter loses to
  one at distance 2 that costs 1.
- **Turning.** Trails turns by finding a direction's index in `Dir::ALL`
  (`examples/trails/src/bots.rs:15`). `Dir8` has no `opposite`.
- **Scanning.** `Grid::positions()` gives tiles and `cells()` gives cells.
  A loop that wants both reads each cell again by its tile, as the grid
  template's `Stage::new` and Snake's `place_food` do.

## Nick input

None.

## Scope

**In:**
- **`TileSet`:** `remove`, `Extend<Pos>`, `IntoIterator` for `&TileSet`, a
  constructor from a size and tiles, and serde with a JSON Schema. A
  save with a wrong size or a bit outside the map is refused. The
  prelude has it.
- **The next step down a field:** a call that takes the field, a
  `Topology` and the cost function the field was made with, and gives the
  neighbour a cheapest walk goes to. A tie goes to the first in the
  direction list's order. It gives nothing at the goal, or where no walk
  exists. Two tiles that cost 0 to enter can be equally far and send a
  walker back and forth: a neighbour nearer to the goal wins such a tie,
  and the docs say what is left.
- **Directions:** `Dir` and `Dir8` turn left and right, `Dir8` gets
  `opposite`, and a call gives the direction from one tile toward
  another.
- **`Grid`:** `iter` and `iter_mut`, each tile with its cell, in reading
  order.
- Hello, Grid, Trails, Snake and the grid template use them where they
  have their own version today, and lose it. Their golden tables and
  records don't move.
- The `shuyi-stage-grid` skill lists the calls.
- **Either order with 2120:** if 2120 is done, its example of remembered
  tiles saves the set too; if not, 2120 writes that.
- **Either order with 2735 and 2776:** if one is done, its chasers and its
  tile sets use these calls, with their records and golden tables written
  again only where a step changes; if not, nothing to do (each uses them).

**Out (do not do):**
- Hex grids (2121) and eight-way movement in the template (2374).
- A faster search (2198).
- The game's own `area_tiles`. The game takes `remove` after a pin bump.

**Estimated size:** about 650 lines (code 260, tests 310, docs 80).

**Split:** past 1,000 lines, split off `TileSet`'s and `Grid`'s calls into
a new ticket, and keep the step and the turns.

## Implementation steps

1. The tile set, test first, with the refusals.
2. The step down a field, with the property test before the examples.
3. Directions and `Grid::iter`.
4. The examples and the template, one commit each.

## Acceptance criteria

- [ ] On ground where every tile costs 1 or more, following the step from
      any tile costs exactly what the field says, and arrives.
- [ ] A tile set saved and read back is equal, and one with a stray bit or
      a size that doesn't match is an error, not a panic.
- [ ] Four left turns, and eight for `Dir8`, give the direction back.
- [ ] Hello, Grid, Trails and Snake play their records with the same
      hashes as before.
- [ ] `cargo xtask check-no-std` passes, and new public types follow
      ADR-0039.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the step over random weighted maps, both topologies and each
  corner rule, against the field's own distances.
- Property: a `TileSet` against a `BTreeSet<Pos>` over random inserts and
  removes.
- Unit: the refusals, the turns, the direction toward a tile straight,
  diagonal and the same.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "2198"
title: "The grid Dijkstra runs on a bucket queue, and flow fields keep no predecessor grid"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2198 — The grid Dijkstra runs on a bucket queue, and flow fields keep no predecessor grid

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/core/src/path.rs:244-259`: `dijkstra` fills a
`Grid<Option<u32>>` of costs and a `Grid<Option<Pos>>` of predecessors,
and orders its frontier with `BinaryHeap<Reverse<(u32, i32, i32)>>`
(`:255`). `flow_field_on` (`:214`) throws the predecessor grid away.
Costs are small integers, so a bucket queue pops in O(1).

Hot callers: `crates/core/src/threat.rs:375` (a `GoalDistance` per kind)
and hello-grid's `rules.rs:310` and `:316`.

`GoalDistance` pays for a second thing: its cost closure runs
`goals.contains(&tile)`, a scan of a `Vec<Pos>`, on every question
(`threat.rs:368-374`). On an open 64x64 map the search asks about 12,200
times (4,096 tiles left and 8,064 edges entered, counted from the code),
so 30 goals cost up to about 365,000 comparisons a field.

Only today's 167.8 us per 64x64 field is measured. No gain is promised:
the before and after are the answer.

**No plain FIFO, on `Square4` either.** `Square4` fixes a step's weight,
not the tile's cost, which is the caller's closure (`GoalDistance` makes a
goal cost 0). And a FIFO expands one cost's tiles in `Dir8::ALL` order,
where the module docs promise `(cost, y, x)`: from (5, 5) the heap reaches
(6, 4) through (5, 4), and a FIFO through (6, 5).

**Either order with 2182:** if 2182 is done, its dense A* sits beside this
Dijkstra in `path.rs`, untouched; if not, 2182 leaves `dijkstra` to this
ticket.

**Either order with 2151:** if 2151 is done, its stops are tiles whose
`leave` is `None`: they keep their cost and are never expanded, on the
bucket queue too, which asks `leave` before it expands a tile, and 2151's
tests pass unchanged; if not, keep `leave` as it is (2151 passes its stops
through it).

**Either order with 3375:** if 3375 is done, add a flow-field scenario to
its bench gate and give the before/after here; if not, give the
before/after here alone (3375 adds no flow-field scenario).

**Either order with 2199:** if 2199 is done, `dijkstra` writes a reach into
its compact arrays: keep them and change only the queue; if not, 2199
changes what a reach is written into, under this queue.

**Either order with 4318:** if 4318 is done, the search has a third form,
which records each tile's next step for `flow_steps_on` and looks at equal
offers: it pops a bucket in `(y, x)` order as `Reach` does, and the oracle
test compares its steps too; if not, nothing to do (4318 adds that form
over this queue).

**Either order with 4343** (a rule for each step): if 4343 is done, the
bucket queue asks its rule with both ends of the step, and the oracle test
runs over one-way steps too; if not, nothing to do (4343 puts its rule
under this queue).

Amended 2026-12-22 (audit): the `Square4` FIFO is dropped, since it changes paths, and `GoalDistance`'s goal scan is in scope.

## Nick input

None.

## Scope

**In:**
- A bucket queue keyed by cost: a ring of buckets sized to the largest
  step cost, with a heap fallback past a cap; each bucket popped in
  `(y, x)` order, so costs, predecessors and paths are identical to the
  heap's order, zero-cost steps included.
- A no-predecessor variant for `flow_field_on`. Only costs are read
  there, so it may pop a bucket's tiles in any order.
- `GoalDistance::distance` builds a `TileSet` of its goals once a field,
  and its closure asks that.

**Out (do not do):**
- What a reach is stored in: 2199.
- A*: 2182.

## Implementation steps

1. `path.rs`: `struct CostBuckets` with `push(cost, y, x)` and `pop()`; keep
   today's `dijkstra` body as `dijkstra_heap` under `#[cfg(test)]` as the
   oracle.
2. `dijkstra` generic over whether it records `prev`.
3. `flow_field_on` calls the no-prev variant.
4. `threat.rs`: the goals as a `TileSet`.

## Acceptance criteria

- [ ] **Guard:** a proptest on random grids up to 24x24 (costs including
      0, walls, both topologies, several goals): cost and prev grids equal
      to `dijkstra_heap`'s, and the no-predecessor variant's costs too.
- [ ] From (5, 5) on an open four-way map of cost 1, (6, 4)'s path goes
      through (5, 4) (a fixed test).
- [ ] `flow_field_on` on a 64x64 uniform map and a `GoalDistance` field
      with 30 goals, before and after, are in the completion notes (a
      timed test loop, median of 100).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the oracle comparison; fixed regression grids for a 0-cost
  ring around a goal, a step cost past the bucket cap, and a 1x1 grid.
- Unit: the (5, 5) case; `GoalDistance`'s existing tests, a goal off the
  grid included.

## Completion notes

*(Filled in by the session that completes the ticket.)*

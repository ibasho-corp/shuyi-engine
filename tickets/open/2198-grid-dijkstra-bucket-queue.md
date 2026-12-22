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

Hot callers: `crates/core/src/threat.rs:374` (a `GoalDistance` per kind)
and hello-grid's `rules.rs:310` and `:316`.

Only today's 167.8 us per 64x64 field is measured; the 4-8x below is an
estimate.

**Either order with 2182:** if 2182 is done, its dense A* sits beside this
Dijkstra in `path.rs`, untouched; if not, 2182 leaves `dijkstra` to this
ticket.

**Either order with 3375:** if 3375 is done, add a flow-field scenario to
its bench gate and give the before/after here; if not, 3375 may add it.

**Either order with 2199:** if 2199 is done, its `flow_field_in` and
`reachable_in` use this bucket queue; if not, 2199 uses it when it lands.

## Nick input

None.

## Scope

**In:**
- A bucket queue keyed by cost: a ring of buckets sized to the largest
  step cost, with a heap fallback past a cap; each bucket popped in
  `(y, x)` order, so costs, predecessors and paths are identical to the
  heap's order, zero-cost steps included.
- A no-predecessor variant for `flow_field_on`.
- A `Square4` fast path (unit costs: a plain FIFO).

**Out (do not do):**
- A reusable scratch across calls: 2199.
- A*: 2182.

## Implementation steps

1. `path.rs`: `struct CostBuckets` with `push(cost, y, x)` and `pop()`; keep
   today's `dijkstra` body as `dijkstra_heap` under `#[cfg(test)]` as the
   oracle.
2. `dijkstra` generic over whether it records `prev`.
3. `flow_field_on` calls the no-prev variant.
4. The `Square4` uniform-cost path.

## Acceptance criteria

- [ ] **Guard:** a proptest on random grids up to 24x24 (costs including
      0, walls, both topologies, several goals): cost and prev grids equal
      to `dijkstra_heap`'s.
- [ ] `flow_field_on` on a 64x64 uniform map, before and after, is in the
      completion notes (a timed test loop, median of 100).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the oracle comparison; fixed regression grids for a 0-cost
  ring around a goal, a step cost past the bucket cap, and a 1x1 grid.

## Completion notes

*(Filled in by the session that completes the ticket.)*

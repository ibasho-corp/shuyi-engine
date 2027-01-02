---
id: "4916"
title: "The cells that a closed line cuts off, in one call"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4916 — The cells that a closed line cuts off, in one call

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

The most polished game of [`docs/research/first-hour.md`](../../docs/research/first-hour.md) gives the player the land a trail closes
off. Here an agent would write that by hand: `reachable`
(`crates/core/src/path.rs`) answers the opposite question and carries a cost
search. Trails (`examples/trails`) has the bikes, and not the land.

## Nick input

`None.`

## Scope

**In:**
- `TileSet::enclosed()` in `crates/core/src/grid.rs`: the cells that can't
  reach the edge without crossing the set.

**Out (do not do):**
- A game or a template that uses it.
- Areas as polygons.

## Implementation steps

1. One pass from the edge inward, four-way, with no cost search.
2. A bench on 128 by 128 cells.
3. `evals/discovery.ron`: "flood fill", "enclosed area" and "claim land" find it.
4. An example of ten lines in its docs.

## Acceptance criteria

- [ ] A ring gives its inside; a ring with a gap gives nothing.
- [ ] 128 by 128 takes at most 0.2 ms in release on CI's Linux runner (a first guess: calibrate once, then only lower it).
- [ ] The three searches find it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a ring, a gap, a loop against the wall, two loops, a full and an empty set.
- Property: on random sets it equals what `reachable` leaves out.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

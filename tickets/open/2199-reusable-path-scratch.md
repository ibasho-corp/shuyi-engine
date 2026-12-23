---
id: "2199"
title: "A small reach costs little on a big map, with no new API"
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

# 2199 — A small reach costs little on a big map, with no new API

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

A 5-step reach on a 64x64 map pays for all 4,096 tiles, twice over:

- `crates/core/src/path.rs:253-254` fills two grids, `Grid<Option<u32>>`
  and `Grid<Option<Pos>>`: 8 + 12 bytes a tile, about 80 KB (read from
  the code);
- `Reach::tiles` (`path.rs:136-144`) scans every tile again to find the
  few reached.

Bots pay it at each step of a playout: hello-grid's `rules.rs:420` calls
`self.reach().tiles()` in `legal_commands`. The finder measured that reach
at 8.26 us. How much of it is the fill and the scan isn't measured: the
search itself stays.

`Reach`'s fields are private, so what it holds can change with no change
to its API, and every caller gains.

**Why not a scratch the caller keeps.** An earlier form of this ticket
added a public `PathScratch`, kept in a game's rules state. It can't live
there: the state is cloned by every playout and by the solver, compared
and hashed, and `legal_commands` takes `&self`. A scratch would be 48 KB a
copy on a 64x64 map (three `u32` arrays). The price of leaving it out is
that a reach still makes a few heap calls.

**Either order with 2198:** if 2198 is done, keep its bucket queue and
change only what `dijkstra` writes a reach into; if not, 2198 puts its
queue under the arrays this ticket leaves.

**Either order with 2151:** if 2151 is done, its stopping tiles go into
the new arrays (a stopping tile is entered from a neighbour, so a
direction holds its entry) and `is_stop` answers as before; if not, 2151
adds its stopping tiles to these arrays.

Amended 2026-12-22 (audit): the public `PathScratch`, its `_in` functions and its ADR are replaced by a smaller `Reach` inside.

## Nick input

None.

## Scope

**In:**
- `Reach` holds, beside its origin, its budget and the map's size:
  - `cost: Vec<u32>`, zeroed;
  - `from: Vec<u8>`, zeroed: 0 for a tile out of reach, 1 to 8 for the
    `Dir8` it was entered by, 9 for the origin. It says what is reached,
    since every `u32` is a legal cost;
  - `touched: Vec<u32>`, the tiles reached, in the order found.
- `tiles()` puts the touched tiles into a `TileSet`, so they still come
  row by row. `cost`, `contains` and `path_to` answer as today.
- `PartialEq` compares what a reach answers, not the order of `touched`.

**Out (do not do):**
- A public scratch, or any new public item. If a caller still shows the
  allocation after this, that is a ticket of its own, with an owner
  outside the rules state.
- `flow_field_on`'s result: a public `Grid<Option<u32>>` over the whole
  map, which every tile fills.
- `find_path`'s arrays: 2182.
- The queue: 2198.

**Estimated size:** about 300 lines (code 120, tests 150, docs 30).

## Implementation steps

1. Keep today's `Reach` and `dijkstra` under `#[cfg(test)]` as the
   oracle.
2. Let `dijkstra` write into what its caller gives it (costs in a `Grid`
   for a flow field; the three arrays for a reach).
3. `Reach` over the arrays: `path_to` steps back by the direction.
4. Measure the 5-step reach, before and after.

## Acceptance criteria

- [ ] **Guard:** a proptest on random maps up to 24x24 (costs with 0,
      walls, both topologies, a start off the map, any budget): `cost`,
      `contains`, `tiles` in order, and `path_to` for every tile equal the
      oracle's.
- [ ] A tile reached at cost `u32::MAX` is in the reach (a fixed test).
- [ ] A 5-step reach on a 64x64 map peaks under 24 KB of heap, counted
      with `shuyi-alloc-count` (about 80 KB today; the arrays are 20 KB).
- [ ] The time of a 5-step reach with its `tiles()` on 64x64, before and
      after, is in the completion notes (a timed test loop, median of
      1,000).
- [ ] CI's `api` job finds no change.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the oracle comparison above; two reaches of one walk are
  equal.
- Unit: the `u32::MAX` cost; an origin off the map reaches nothing.
- Heap: the 5-step reach.

## Completion notes

*(Filled in by the session that completes the ticket.)*

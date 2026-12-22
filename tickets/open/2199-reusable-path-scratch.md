---
id: "2199"
title: "A reusable PathScratch makes small reachable/find_path calls cost the tiles they touch, not the map"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2182"]
nick_input: none
completed:
---

# 2199 — A reusable PathScratch makes small reachable/find_path calls cost the tiles they touch, not the map

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/core/src/path.rs:253-254` allocates two full-map grids on every
call, so a 5-step reach on a 64x64 map pays for 4,096 tiles. Bots pay it
thousands of times: hello-grid's `rules.rs:420` calls
`self.reach().tiles()` in `legal_commands`, which the rollout and plan
bots call per playout step. The finder measured that reach at 8.26 us.

2182 (the blocker) moves A* onto dense arrays with a limit, and its *Out*
(its line 128) lists "a scratch kept between find_path calls" as
unticketed: this is that ticket. `find_path_in` reuses 2182's dense A*.

New public API: it needs an ADR (`write-adr`). no_std, so no
`thread_local`.

**Either order with 2198:** if 2198 is done, `reachable_in` and
`flow_field_in` run on its bucket queue; if not, they use the heap as
today and 2198 switches them.

## Nick input

None.

## Scope

**In:**
- `pub struct PathScratch` with generation-stamped `cost`, `prev` and
  `done` arrays sized to the largest map seen, and a touched list.
- `reachable_in(&mut scratch, ...) -> ReachIn<'_>`, `flow_field_in`,
  `find_path_in`.
- `ReachIn` borrows the scratch; its `tiles()` iterates the touched list.
- The free functions keep their signatures, over a temporary scratch.
- `PathScratch` is `#[non_exhaustive]`-style per ADR-0039 (private
  fields, `PathScratch::new()`), so it may grow.

**Out (do not do):**
- Changing the free functions' answers.
- Threading a scratch through the bots (a follow-up in the game or the
  examples if the gain holds).

**Estimated size:** about 1,100 lines (code 550, tests 350, docs 200).

**Split:** past 900 lines, split off `flow_field_in` (step 4) into a new
ticket; `reachable_in` and `find_path_in` land first.

## Implementation steps

1. `path.rs`: `PathScratch { gen: u32, stamp: Vec<u32>, cost: Vec<u32>,
   prev: Vec<u32>, touched: Vec<u32> }`; a tile's value counts only when
   `stamp[i] == gen`; `begin(width, height)` bumps `gen` (clearing
   `stamp` on wrap).
2. `reachable_in` over the scratch; `ReachIn { scratch: &PathScratch }`
   with `tiles()`, `cost(pos)`, `path_to(pos)`.
3. `find_path_in` using 2182's dense A* with the scratch's arrays.
4. `flow_field_in`.
5. The free functions call the `_in` forms with a fresh scratch.
6. The ADR; hello-grid's `legal_commands` keeps one scratch in its rules
   state and uses `reachable_in` (the example shows the pattern).

## Acceptance criteria

- [ ] **Guard:** a proptest: the scratch functions, reused across random
      calls of random map sizes, equal the free functions.
- [ ] **Guard:** an alloc-count test: a warm `reachable_in` makes 0 heap
      calls.
- [ ] A 5-step reach on 64x64, before and after, is in the completion
      notes (a timed test loop, median of 1,000).
- [ ] The ADR is written.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: scratch vs free functions, with fixed cases for a map that
  shrinks then grows, and a generation wrap (`gen` forced to `u32::MAX`).
- Alloc-count: the warm reach.

## Completion notes

*(Filled in by the session that completes the ticket.)*

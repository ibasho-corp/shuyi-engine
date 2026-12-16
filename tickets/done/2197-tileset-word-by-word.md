---
id: "2197"
title: "TileSet works word by word: union by OR, iterate by trailing_zeros, strike rows as bit spans"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 2197 — TileSet works word by word: union by OR, iterate by trailing_zeros, strike rows as bit spans

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`TileSet` (`crates/core/src/grid.rs`) is a bit set of `u64` words, but two
of its hot operations work one tile at a time:

- `union_with` (`grid.rs:426-430`): `for pos in other.iter() {
  self.insert(pos) }`.
- `iter` (`grid.rs:443-460`): for each non-zero word, tests all 64 bits
  with `(0..64).filter(...)` and a division and a modulo per member.

`Threats::zone` unions one strike area per threat, and
`crates/core/src/threat.rs:111` `strike_into` inserts tile by tile.

The finder measured `union_with` at 6.06 us on a 64x64 set; ORing the
words is about 0.08 us. No open ticket proposes this.

## Nick input

None.

## Scope

**In:**
- `union_with` ORs the words when both sets have the same width and
  height; other sizes keep the per-member path, whose clipping
  `grid.rs:780-790` pins.
- `iter` loops `word &= word - 1` with `trailing_zeros`, keeping a
  running `x` and `y`, in the same `(y, x)` order.
- A crate-private `insert_row_span(y, x0, x1)` that sets bits by mask;
  `strike_into` uses it for each row of a strike.
- `intersect_with` and `difference_with` by AND and AND-NOT, if they
  exist or are cheap to add with the same size rule.

**Out (do not do):**
- Field of view (2120): it may use this later.
- Changing `TileSet`'s layout or public API beyond the two optional
  methods.

## Implementation steps

1. `grid.rs` `union_with`: `if self.width == other.width && self.height
   == other.height { for (a, b) in self.words.iter_mut().zip(&other.words)
   { *a |= *b } } else { /* today's loop */ }`.
2. `iter`: a word-skipping iterator struct.
3. `insert_row_span`: first/last word masks, full words between.
4. `threat.rs` `strike_into`: compute each row's `[x0, x1]` and call
   `insert_row_span`.

## Acceptance criteria

- [x] **Guard:** the `TileSet` proptest against a `BTreeSet` model
      (`grid.rs:792-830`) covers `union_with` with equal and unequal
      sizes, `iter`'s order, and `insert_row_span`.
- [x] **Guard:** a proptest that `strike_area` and `strike_area_from`
      equal a per-tile oracle (today's `strike_into` kept in the test).
- [x] `union_with` on two 64x64 sets, before and after, is in the
      completion notes (a timed test loop, median of 1,000).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the `BTreeSet` model, extended; fixed cases for a 1x1 set, a
  65-wide set (a row across a word boundary) and an empty word between
  members.
- Property: the strike oracle.

## Completion notes

What was done:

- `TileSet::union_with` ORs the words when both sets have one width and
  height, and keeps the per-member path (clipped to this set's map)
  otherwise.
- New `TileSet::intersect_with` (AND) and `TileSet::difference_with`
  (AND-NOT) under the same size rule; for sets of two sizes they go
  member by member.
- `TileSet::iter` is a private `Members` iterator: it skips empty words,
  takes each bit by `trailing_zeros` and `word &= word - 1`, and moves a
  running `x` and `y` on from the last member, dividing only when a
  member starts a new row, not once per member. The order is the same,
  row-major.
- A crate-private `TileSet::insert_row_span(y, x0, x1)` (both ends
  included, clipped to the map) sets the first and last words by mask
  and fills the ones between. `threat::strike_into` calls it for each
  row's band (one span when the band's `near` is 0, two otherwise); the
  module's *Cost* rule says so. It builds only with `threat` (the
  `bots` feature) or in tests: CI's builds without `bots` refused it as
  dead code on the first push.

Timing (a scratch release-mode test loop, deleted before the commit:
1,000 samples of 100 calls each, median per call, on two 64 × 64 sets
of 1,366 and 820 members, Nick's machine): `union_with` 2,096–2,695 ns
before, 8–12 ns after; `iter` over 820 members 1,434–1,585 ns before,
623–664 ns after. Three runs each. The 100-call batch is because
`Instant` on Windows ticks every 100 ns, so one call alone read 0 ns.

Guards:

- `grid.rs` `tile_set_ops_match_a_btree_set`: spans, then a union,
  intersection or difference with a second set of the same size or
  another, against a `BTreeSet` of `(y, x)`, rows up to 140 tiles (one
  or two word boundaries), and the order of `iter`. Each side of the
  second set is the first's half the time, so one width with two heights
  comes up: CI's mutants found the height half of the size rule untested
  when only whole sizes were drawn.
- `.cargo/mutants.toml` leaves out one mutant no test can catch:
  `TileSet::same_size` replaced with `false` sends sets of one size down
  the member-by-member path, which gives the same answer, only slower. It sits beside the
  existing `tile_set_matches_a_btree_set` (insert and `iter`), which is
  kept as it was.
- Fixed cases: `a_one_tile_set_unions_meets_and_spans` (1 × 1),
  `a_row_across_a_word_boundary` (65 wide),
  `iter_skips_an_empty_word_between_members`.
- `threat/tests.rs` `strike_areas_equal_the_per_tile_oracle`: the old
  `strike_into` kept in the test as `strike_into_per_tile`, and
  `strike_area` and `strike_area_from` equal to it on grids up to
  140 × 12 with ranges past the grid. The existing brute-force test
  stays too.

No break. The two new methods add to the public API.
No `Behaviour:` line: every result and the order of `iter` are the same.
Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi
'TileSet'`): its hits are its art tilesets, not this type.

Book: none, `TileSet` has no chapter in the book; the two new set
operations are documented on the type.
Skills: none, no schema, template, format or problem code changed;
`shuyi-stage-grid` lists `TileSet` by name only.
Guides: none, no new direction, module or move.

Follow-ups: none

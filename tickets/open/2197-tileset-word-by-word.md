---
id: "2197"
title: "TileSet works word by word: union by OR, iterate by trailing_zeros, strike rows as bit spans"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] **Guard:** the `TileSet` proptest against a `BTreeSet` model
      (`grid.rs:792-830`) covers `union_with` with equal and unequal
      sizes, `iter`'s order, and `insert_row_span`.
- [ ] **Guard:** a proptest that `strike_area` and `strike_area_from`
      equal a per-tile oracle (today's `strike_into` kept in the test).
- [ ] `union_with` on two 64x64 sets, before and after, is in the
      completion notes (a timed test loop, median of 1,000).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the `BTreeSet` model, extended; fixed cases for a 1x1 set, a
  65-wide set (a row across a word boundary) and an empty word between
  members.
- Property: the strike oracle.

## Completion notes

*(Filled in by the session that completes the ticket.)*

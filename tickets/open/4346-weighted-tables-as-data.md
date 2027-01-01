---
id: "4346"
title: "Weighted tables as data: WeightedTable in the core, checked at load"
type: feature
milestone: "Engine: roguelikes"
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4346 — Weighted tables as data: WeightedTable in the core, checked at load

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.5): the roguelike example (2735) needs it.

## Context

Split from 2119 (its **Split:** line). 2114 gave every `RandomSource`
`weighted_index` and `pick_weighted` (`crates/core/src/rng.rs`), which
return `None` on a bad slice. This adds the table a game reads from a file
and checks once, at load. It is in the core, not in `shuyi-procgen`
(`docs/decisions.md`, 2026-12-01): games that generate no map hold
encounter, drop and roll tables.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::WeightedTable`: weighted tables as data**
  (`crates/core/src/rng/table.rs`, re-exported from `rng` and the crate
  root). It is in the core, beside `rng.rs`'s weighted picks, not in
  `shuyi-procgen` (`docs/decisions.md`, 2026-12-01, where
  `shuyi-procgen` is held): encounter, drop and roll tables hold a
  `WeightedTable<Entry>` in games that generate no map. **Either order
  with 2747, 2751 and 2760:** if one is done, use its
  `shuyi_core::WeightedTable` and check it against this list; if not,
  write it here, and they use this one. 2114 gives every `RandomSource`
  `weighted_index` over `&[u32]` and `pick_weighted` over `&[(u32, T)]`,
  which return `None` on a bad slice. This adds the table a game reads
  from a file and checks once, at load:
  - `WeightedTable<T>` holds its entries `(u32, T)`, weight first, as
    2114's `pick_weighted` takes them, plus a copy of the weights and
    their total, all private. `new(entries)` refuses an empty list, a
    weight of 0, and a total over `u32::MAX` with `TableError`
    (`Empty`, `ZeroWeight { index }`, `TooHeavy`), whose `Display`
    names the problem;
  - `pick_index(&self, rng: &mut impl RandomSource) -> usize` calls
    2114's `weighted_index` over the weights: one `roll_below(total)`,
    and the same index `pick_weighted` would give. It is never `None`
    for a table `new` accepted; `unwrap_or(0)` covers it, because the
    workspace warns on `unwrap` and `expect` and clippy runs with
    `-D warnings`;
  - `pick(&self, rng) -> &T` is the entry at `pick_index`. `entries()`
    and `total()` read the table;
  - serde as a list of pairs: `Deserialize` through
    `#[serde(try_from = "Vec<(u32, T)>")]`, so RON reads
    `[(3, Potion), (1, Scroll)]` and reading checks what `new` checks,
    and a short hand-written `Serialize` that writes the entries alone;
  - a game keeps its tables inside its own data table and reads that
    with `shuyi_assets::ron::Ron<T>`, as ADR-0019 §7 says a game's data
    tables are read. No new file format. A test in
    `crates/core/tests/table.rs` reads such a table with
    `shuyi_assets::parse_ron` (what `Ron<T>` calls), and shows that a
    bad table's error names its file and line. `shuyi-assets` is a
    dev-dependency of the core already.
- **Golden row:** a new table `crates/core/tests/golden/table.ron` with a
  row `table picks seed 1`: the counts of 10 000 `pick_index` draws from
  `SimRng::new(1)` over the weights `1, 2, 3, 4`, written as four numbers.
  The test's name has `golden` in it; `cargo xtask golden --bless` writes
  it.
- **Public types (ADR-0039):** `TableError` is `#[non_exhaustive]`, and
  `WeightedTable` keeps its fields private.
- **Docs:** the core's `rng` doc names `WeightedTable`, and the
  `shuyi-procgen` skill and README name it.

**Out (do not do):**
- nested tables, "nothing" entries and guaranteed drops: a game writes
  them with its own `T`; no table asset kind.

**Estimated size:** about 350 lines (code 120, tests 180, docs 50).

## Implementation steps

1. Write `WeightedTable` in `crates/core/src/rng/table.rs` and its tests.
2. Write `crates/core/tests/table.rs` and its golden row; write the docs.

## Acceptance criteria

- [ ] `WeightedTable` refuses each of its three bad inputs, from code and
      from RON, and for every draw in `0..total` its `pick` gives what
      2114's `pick_weighted` gives (a `ScriptedRng` per draw).
- [ ] A game's data table with two weighted tables reads with `parse_ron`,
      and a bad one's error names its file and line.
- [ ] The golden row matches natively and in the `determinism` job.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: table picks at the edges of each weight; the three refusals.
- Integration: `crates/core/tests/table.rs`.
- Golden: `table.ron`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

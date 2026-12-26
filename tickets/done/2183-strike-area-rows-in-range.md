---
id: "2183"
title: "strike_area walks only the rows within the farthest range"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
---

# 2183 — `strike_area` walks only the rows within the farthest range

## Context

A request from the game.

1. **The game ticket:** game#1504,
   [the danger zone and threat areas fast again on the engine's `strike_area`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1504-the-danger-zone-and-threat-areas-fast-again-on-the-engines-strike-area.md).
2. **The job in one sentence:** build the tiles a piece can strike next
   turn as fast as a loop over only the rows it can reach.
3. **The friction numbers:** game#1180's row of the game's
   `docs/engine/friction.md` (2026-12-11): estimate 350 lines, measured
   436 (534 removed), net −98, no ratio. Its signal was a budget, not
   size: moving the game's threat areas onto `threat::strike_area` kept
   every seeded result, but `strike_into` walks every row of the grid for
   each stop tile, where the game's own loop walked only the rows in
   range. On the game's first chapter a danger zone took 177 µs (67
   before), every unit's threat area 277 µs (125 before), and a persona
   bot's try 20–40% longer. Outcome: an engine optimization, shipped as
   is and followed up here.
4. **The generic shape:** `strike_area`'s diamond around each stop tile
   covers only the rows within the farthest `max` of its ranges; the
   rows past it hold no tile in range, so the walk skips them. No
   change to what it returns.
5. **An example from a game that isn't tactics:** a tower-defense game
   showing every tower's coverage on a tall map, or a roguelike drawing
   each monster's reach on a long dungeon floor, rebuilds these areas
   every turn; with short ranges on a tall grid most of the rows walked
   today are out of reach.

## Nick input

None.

## Scope

**In:**
- `crates/core/src/threat.rs`: `strike_area` finds the farthest `max` of
  its non-empty ranges once and `strike_into` walks only the rows from
  `from.y − reach` to `from.y + reach`, clipped to the grid.
- The module docs' *Cost* line says the rows walked are those in range.
- The brute-force property test runs on grids taller than most ranges,
  so skipped rows are common.

**Out (do not do):**
- Any change to `strike_area`'s or `strike_area_from`'s results or
  signatures.
- A bench of `strike_area` in the engine: the game measures its danger
  zone itself (game#1504).

## Implementation steps

1. In `strike_area`, compute `reach`: the largest `max` among the ranges
   with `min <= max`, or `None` when there is none; pass it to
   `strike_into`.
2. In `strike_into`, after inserting `from`, return on `None`; otherwise
   loop `y` over `from.y − reach ..= from.y + reach` clipped to
   `0 ..= height − 1`, with saturating arithmetic (a range may be
   `u32::MAX`).
3. Update the *Cost* bullet of the module docs.
4. In `threat/tests.rs`, `arb_stops` makes grids up to 8 × 16.

## Acceptance criteria

- [x] `strike_into` loops only over the rows within the farthest range.
- [x] `strike_area_equals_brute_force` passes on grids up to 8 × 16,
      including ranges of `u32::MAX` and empty ranges.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: none new; the existing `threat` tests pass unchanged.
- Property: `strike_area_equals_brute_force` on taller grids.
- Snapshot / integration: none.

## Completion notes

`strike_area` finds the farthest `max` of its non-empty ranges once, and
`strike_into` walks only the rows from `from.y − reach` to
`from.y + reach`, clipped to the grid (saturating, so a range of
`u32::MAX` still walks the whole grid). With no non-empty range it
inserts the stop tile and returns, as before. The module docs' *Cost*
line says so. The brute-force property now runs on grids up to 8 × 16,
so rows out of reach are common; it and the other `threat` tests pass
unchanged.

No break: results and signatures are the same. Searched the game
(`gh search code --repo ibasho-corp/visions-of-shuyi 'strike_area'`):
its callers in `crates/core/src/movement.rs` get the same tiles, faster.

Book: no change, the book doesn't describe `strike_area`'s cost.
Skills: no change, no schema, template, format or problem code moved.
Game: game#1504 moves the pin and measures the danger zone and threat areas.
Follow-ups: none

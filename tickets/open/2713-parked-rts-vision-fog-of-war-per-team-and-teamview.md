---
id: "2713"
title: "RTS vision: fog of war per team, and TeamView, what each side knows"
type: feature
milestone: "Engine: real-time strategy"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2708"]
nick_input: none
completed:
---

# 2713 — RTS vision: fog of war per team, and TeamView

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§7, *Vision* and *What a team knows*. Each team sees only what its units
see. Nick, 2026-10-18 (`docs/decisions.md`): "A computer opponent sees
only what its side sees, unless its difficulty settings say otherwise."

`TeamView` is how that rule holds: the scene for a person (2716) and the
AI of a computer player (2714, 2715) both read enemy state through it,
and only through it.

It builds on 2707's units and kinds (`sight`) and 2708's grid.

**Either order with 2712** (combat): if 2712 is done, implement its
`SightCheck` trait for the team's `VisionGrid`, and the target pick
asks the grid instead of the sight radius. If not, 2712 uses the grid
when it lands. The name `Visibility` stays this ticket's per-cell enum.

Amended 2026-12-22 (audit): a unit whose stamp wouldn't change writes no
cell.

## Nick input

None.

## Scope

**In:**
- **Teams:** `RtsSettings::teams` maps each player to a team; allies
  share vision.
- **`shuyi_rts::vision::VisionGrid`**, one per team:
  - a coarser grid than the costs: the cell size is a setting (default
    two terrain cells);
  - per cell a `u16` count of units that see it, and an `explored` bit;
  - a cell is *visible* when its count is above 0, *explored* when it
    was ever visible, *unseen* otherwise.
- **Stencils:** for each sight radius in the loaded kinds (in vision
  cells), the offsets inside the circle (`dx² + dy² ≤ r²`), computed
  once, in a fixed order.
- **Stamping in buckets** (`RtsSettings::vision_buckets`, default 4):
  - each unit remembers where it last stamped (a column: the team, the
    cell and the stencil);
  - in its bucket, a unit whose team, vision cell and stencil equal its
    last stamp does nothing. Any other takes its old stamp off (counts
    down) and puts a new one on at its position (counts up, sets
    `explored`). So buildings and idle armies cost no cell writes;
  - a removed unit takes its stamp off when it is removed;
  - counts make the result independent of the order units stamp in.
- **Whole-map vision:** `RtsSettings::sees_all: Vec<TeamId>`, empty by
  default. A team in it sees every cell as visible. The docs call it a
  cheat, and 2715's difficulty names it so.
- **`TeamView<'a>`**, built from the sim and a team:
  - `cell(pos) -> Visibility` (unseen, explored, visible);
  - `units_in_rect(rect, out)` and `units_within(center, radius, out)`:
    own and allied units always, enemy units only in visible cells, in
    the grid's fixed order;
  - `unit(id) -> Option<SeenUnit>`: kind, owner, position, health share
    and order kind for own and allied units; kind, owner, position and
    health share for a visible enemy; `None` for an enemy that isn't
    visible;
  - nothing in it hands out `&UnitTable` or `&RtsSim`.
  - **Either order with 2733** (economy): if 2733 is done, it also
    gives the team's own economy, which 2715 and 2734 read:
    `stock(player)` and `supply(player)` (used, cap) for the team's
    players, each own building's production queue and rally point, and
    in `SeenUnit` whether an own worker is idle. If not, nothing to do
    (2733 adds it).
- **A boundary test:** a test reads the source files under
  `crates/rts/src/ai/` and `crates/rts/src/view/` and fails if one names
  `UnitTable`, `RtsSim::units` or `ProjectileTable`. The AI and the view
  get a `TeamView` and nothing else.
- **A text dump** of a team's grid: one character per cell (` `
  unseen, `.` explored, `#` visible).

**Out (do not do):**
- memory of buildings seen earlier (ghosts in explored cells) and
  heights: later tickets if a game needs them;
- line of sight blocked by terrain: per tile it is `shuyi_core::sight`
  (2120, parked with roguelikes); fog of war that uses it is a later
  ticket if a game needs it;
- the drawing of fog and the minimap (2716);
- what the view needs beyond these queries (facing, own units' queued
  orders, projectiles): 2716 adds it to `TeamView`;
- the AI that reads `TeamView` (2714, 2715);
- threads (2717).

## Implementation steps

1. Add teams and `sees_all` to `RtsSettings`.
2. Write `VisionGrid`, stencils and stamping in buckets, with the stamp
   column in `UnitTable`.
3. Write `TeamView` and its queries over 2708's grid.
4. Implement 2712's `SightCheck` for the grid, if 2712 is done.
5. Add the boundary test and the dump.

## Acceptance criteria

- [ ] After every unit has stamped once, the visible cells equal the
      union of the sight circles at the units' stamp positions, computed
      by brute force (property test).
- [ ] With the units standing still, bucket counts of 1 and 8 give the
      same grid after 8 steps (property test).
- [ ] With every unit standing still, no cell is written after each has
      stamped once (a counter in the test).
- [ ] An explored cell stays explored (property test).
- [ ] `TeamView` never returns an enemy unit in a cell that isn't
      visible (property test), and returns every own unit.
- [ ] A team in `sees_all` sees every enemy (unit test).
- [ ] The boundary test passes, and fails on a fixture file that names
      `UnitTable` under `ai/`.
- [ ] Two replays of a fixture give the same hash list, and a snapshot of
      a team's dump after 300 steps passes.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: stencils for radii 0 to 8; stamping on and off; a stamp that
  doesn't change; removal.
- Property: brute-force visibility; bucket independence; explored;
  `TeamView` hiding.
- Integration: the boundary test; replay.
- Snapshot: the vision dump.

## Completion notes

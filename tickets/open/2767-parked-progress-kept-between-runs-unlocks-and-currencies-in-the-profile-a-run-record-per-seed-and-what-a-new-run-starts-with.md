---
id: "2767"
title: "Progress kept between runs: unlocks and currencies in the profile, a run record per seed, and what a new run starts with"
type: feature
milestone: "Engine: roguelikes"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2767 — Progress kept between runs

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found on 2026-10-22 when the backlog was checked for roguelike gaps
([ADR-0033](../../docs/adr/0033-dungeon-crawlers-a-labyrinth-of-cells-and-walls-a-view-as-plain-data-skins-from-lines-to-3d-and-a-party-of-any-size.md)
§17's bar). 2735's roguelike forgets an ended run. Roguelites keep
something: unlocks (a new item in the tables, a new starting choice),
a currency spent between runs, and a record of each run (its seed, how
far it got, how it ended). Which unlocks exist and what they do is the
game's; keeping them, spending, and recording runs is shared.

**Who uses it**: roguelites, deck-builders (2737's card battle across
runs), arcade games that unlock modes, action roguelites, survival games
with a meta-progression.

Achievements (3036, parked) are the player's trophies, seen by stores;
this is game state the game reads at the start of a run. The two don't
share storage.

**From 2110 (done):** `Meta`'s saved form is a `SaveFormat` (`crates/core/src/save.rs`), read through `read_save`, with a `v1_*.ron` fixture and a `check_saved_forms` test; a later version reads it through `SaveFormat::upgrade`. Every `Storage` write is flushed (3045, done), so `Meta`'s is too.

**A run must replay after the profile moved on.** Ending a run adds its
record, and later unlocks and spending change the profile again. A hash of
the profile at the start would never match it later, and a hash can't give
the start back on another machine. So a run keeps what it started with,
not a hash of it.

Amended 2026-12-22 (audit): a run's record holds the unlocks and currencies it started with instead of a hash of `Meta`.

## Nick input

None.

## Scope

**In:**
- **`Meta`** in `shuyi_core::meta` (pure), in two parts:
  - `MetaStart`: unlocks (a set of the game's ids) and currencies (named
    counters, never below zero). It is the only part a run reads;
  - the past runs, with a cap on how many are kept: `RunRecord { seed,
    start: MetaStart, started_at_run: u32, measures: Vec<(String, i64)>,
    ended: String }`, the measures and ending named by the game.
  - `unlock(id)`, `spend(currency, amount) -> Result`, `earn`, `record`;
  - `MetaStart::hash()`, for the state hash of a run that holds it;
    `Meta` is serialisable with a format version (a `SaveFormat`,
    2110).
- **Kept in the profile** through the storage the engine has, one key
  per profile, written when a run ends (and flushed, as every `Storage`
  write is since 3045).
- **The start of a run**: the game's run setup takes a seed and
  `&MetaStart`, never the profile. So a run is its seed, its `MetaStart`
  and its commands. The game's own record type for `replay` (as the grid
  template's `StageRecord`) holds all three, and a replay never reads the
  profile. The docs show it with a small example.
- **A runs screen** in `shuyi_ui::screens`: past runs with their seed,
  measures and ending. Choosing one hands the game its seed and its
  `MetaStart`, so the same floors come back even after a later unlock
  changed the tables. What that run then earns goes to the profile as it
  is now. Actions only.
- Harness test and `frame-png` snapshot.

**Out (do not do):**
- what any unlock does: the game's;
- a shop between runs: the game's own menu over `spend` and `unlock`
  (2752's shop spends a pool in a party's sheets, not `Meta`'s
  currencies);
- online leaderboards (3054).

## Implementation steps

1. `MetaStart`, `Meta` and their rules.
2. Storage and the run-start contract.
3. The runs screen; tests.

## Acceptance criteria

- [ ] Spending more than a currency holds is refused and changes
      nothing.
- [ ] `Meta` survives a save round trip.
- [ ] A record made on a fresh profile replays to the same hashes after
      ten more runs and two unlocks were added to the profile. The test
      game's setup reads one of the two unlocks.
- [ ] A record reads back from its RON equal, `MetaStart` included.
- [ ] A Harness test restarts a past run from the runs screen after an
      unlock, and gets the past run's first state.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: unlocks, currencies, the record cap.
- Integration: storage round trip; the Harness test.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

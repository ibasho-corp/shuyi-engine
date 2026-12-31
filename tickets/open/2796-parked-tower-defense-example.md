---
id: "2796"
title: "A tower-defense example on the grid: waves as data, creeps on flow fields, towers placed by pointer that may not seal the path, and targeting rules"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2776"]
nick_input: none
completed:
---

# 2796 — A tower-defense example on the grid

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.5): placed in this release by the split Nick agreed to, and **still held**: it starts when D-2026-12-16.3 lets genre work start, or when Nick says yes to it.

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

The Bevy coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found tower defense among the kinds of game Bevy makes and
Shuyi can't, with no example ticket to show it. Bevy's ECS examples
show the pattern a tower defense is made of, entities that spawn in
waves and are found by range (`examples/ecs/`), but it ships no tower
defense.

Shuyi can build one on the grid without the free-movement kits:

- `TickSim` and the arcade template part (2137, 2739, done);
- chasers on flow fields over a grid, which the maze chase builds
  (2776);
- the pointer on grid maps (2405, done).

What no ticket plans is the game: waves of creeps as data, towers
placed on cells that must leave a path open, towers that pick a target
by a rule, and money between waves. It stays on cells, so it needs
neither 1122's numbers nor 2712's RTS combat (parked); a free-movement
version would build on those instead.

## Nick input

None.

## Scope

**In:**
- **Waves as data:** a `.waves.ron` of creep kinds (health, speed in
  steps per cell, reward) and waves (which kinds, how many, the gap
  between them); checked by `shuyi check` with the file and line.
- **Creeps** that walk the flow field from 2776 toward the exit, which
  is rebuilt when a tower is placed.
- **Placing towers** by pointer or by the cursor on the pad: a cell is
  refused when the tower would seal every path, with the reason shown.
- **Towers** with a range in cells, a reload in steps and a targeting
  rule (first, last, strongest, closest) picked per tower; hits in
  integers.
- **The example** in the gallery: one map, ten waves, money and lives,
  a win and a lose screen; replay hashes as tests, and a bot that plays
  it to the end as the solver's test.

**Out (do not do):**
- free movement and projectiles in flight (1122 and 2712, parked);
- upgrades trees and several maps (a follow-up);
- a map editor.

**Estimated size:** about 1,300 lines (code 650, tests 400, docs 250).

**Split:** past 1,000 lines, split off the targeting rules and the bot
into a new ticket.

## Implementation steps

1. Read 2776's flow fields, 2739's arcade part and 2405's pointer on
   grid maps.
2. Write the wave format and its checks.
3. Write the creeps' step and the rebuild of the field on placement.
4. Write placing, the sealed-path check, and the towers' step.
5. Write the example, its screens and its bot.
6. Write the docs page.

## Acceptance criteria

- [ ] A tower on a cell that would seal the last path is refused, and
  the field is unchanged.
- [ ] Creeps re-route the step after a tower is placed in their way.
- [ ] A tower set to "strongest" hits the creep with the most health in
  range; on a tie, the one nearest the exit.
- [ ] A wave file with an unknown creep kind fails `shuyi check` with
  its file and line.
- [ ] The bot clears all ten waves, and its run replays to the same
  hash.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the sealed-path check, each targeting rule, the wave timing.
- Property: any placement sequence leaves a path open or is refused;
  the same state on native and wasm32.
- Snapshot / integration: a game's replay hash; frame-png of the
  example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

---
id: "4310"
title: "2D fluids on a grid: smoke, fire and liquid as integer cell simulations a game may put in its rules, drawn by a skin as an overlay"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2337"]
nick_input: none
completed:
---

# 4310 — 2D fluids on a grid

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Fluid Simulation, Smoke / Fire Simulation.

No ticket simulates a fluid. Smoke and fire exist only as particle
looks.

## Nick input

None.

## Scope

**In:**
- A `shuyi-fluid` module (a line in `tools/layers.ron`; pure, no
  floats): `Gas` (density and heat advected on a coarse grid with
  buoyancy and a seeded curl, blocked by solid cells) and `Liquid` (a
  cellular water that falls, spreads and settles, conserving its
  amount).
- Sources and sinks as data; solid cells from a tile layer.
- Views: plain-data fields a skin paints as a tinted, smoothed overlay;
  fire as a heat-to-colour ramp from the palette.
- Budgets per grid size in the bench.

**Out (do not do):**
- 3D fluids;
- a float solver on the GPU;
- particles (2103).

**Estimated size:** about 1,100 lines (code 650, tests 300, docs 150).

**Split:** past 1,000 lines, split off the liquid into a new ticket.

## Implementation steps

1. Read 2337 and the layers file and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the gas step in integers, with conservation tests.
3. Write the liquid.
4. Add the views and the skin's overlay.
5. Write the docs page and an example.

## Acceptance criteria

- [ ] Smoke rises, stops under a ceiling and spreads along it.
- [ ] A closed tank of liquid holds exactly the same amount after 10,000
  steps.
- [ ] Both grids hash equal on the desktop and wasm32, in the golden
  table.
- [ ] `cargo xtask check-layers` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: advection of one cell; a liquid's fall and spread.
- Property: liquid amount is conserved.
- Snapshot / integration: goldens of each.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

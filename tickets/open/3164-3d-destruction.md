---
id: "3164"
title: "3D destruction: `shuyi bake` breaks a mesh into pieces ahead of time, a hit swaps the whole for its pieces as rigid bodies, and debris sleeps and fades under a budget"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3161", "3111"]
nick_input: none
completed:
---

# 3164 — 3D destruction

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Destruction, Fracture, Debris.

No ticket breaks anything. Unreal's Chaos and Godot add-ons break a mesh
by Voronoi cells made ahead of time.

Amended 2026-12-22 (audit): the fracture is asked for in the mesh's import
settings, not by a bake flag, so `shuyi bake --check` covers it.

## Nick input

None.

## Scope

**In:**
- A `fracture: (pieces: n, seed: s)` import settings section beside the
  mesh (ADR-0057, as 3149's `lods`), read by a plain `shuyi bake`: Voronoi
  cells clipped against the mesh, inner faces given a second material, written
  as one asset with the whole and its pieces.
- `Breakable { asset, strength }`: an impulse past the strength swaps
  the body for its pieces with the hit's velocity; pieces near the hit
  first, by distance.
- A debris budget in the target profile: the oldest sleeping pieces fade
  and go; small pieces may be view-only (no collision with the player).

**Out (do not do):**
- breaking at run time by cutting;
- 2D (4306);
- structural stress.

**Estimated size:** about 1,150 lines (code 700, tests 300, docs 150).

**Split:** past 1,000 lines, split off the debris budget into a new
ticket.

## Implementation steps

1. Read 3161, 3111 and 3115 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the `fracture` section and write the fracture in the tool.
3. Add `Breakable` and the swap.
4. Add the budget.
5. Write the docs page.

## Acceptance criteria

- [ ] The pieces' volumes sum to the whole's within 1 percent, and two
  bakes with one seed are byte-equal.
- [ ] A mesh changed after its bake fails `shuyi bake --check`, naming the
  file.
- [ ] A hit under the strength breaks nothing; one over it breaks the
  wall, and the pieces' momentum matches the impulse within tolerance.
- [ ] Past the budget, piece count never exceeds it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a cell clipped by a cube.
- Snapshot / integration: a wall's break hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

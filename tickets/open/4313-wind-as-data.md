---
id: "4313"
title: "Wind as one value: a direction and strength with gusts that particles, weather, spring chains and swaying sprites all read"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2103", "2370", "3262"]
nick_input: none
completed:
---

# 4313 — Wind as one value

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Wind System, Foliage Wind Animation (in 2D), Weather System, Heat
Shimmer (the wind's part).

2103 gives an emitter an `accel`, and 2370's Out excludes wind that
bends grass. Each thing that moves in the wind would otherwise invent
its own.

A 2103 particle is a formula, `origin + v·t + ½·a·t²`, so any step can be
drawn without the steps before it. A force that changes along the way has
no such formula: the particle would be stepped from its birth on every
frame. So a 2103 particle takes the wind once, when it is born. What is
seen of that: a gust moves only the particles born in it. Things with
state (4303's chains, 4308's particles) read the gust as it passes.

Amended 2026-12-22 (audit): 2103's particles take the wind at their birth, the sway is drawn with 3262's triangles, and chains and stateful particles got order clauses.

## Nick input

None.

## Scope

**In:**
- `Wind { dir, strength, gust: { period, amount, seed } }` on a stage: a
  pure function of place and step, in `Fx`.
- 2103's emitters, and so 2370's ambiences, take it by a flag. Each
  particle reads the wind at the emitter's origin and the particle's birth
  step, and adds it to `accel` for its whole life.
- `Sway { amount, phase_by_x }` on a sprite or tile layer: the top of
  the picture leans by the wind (a sheared quad, as two of 3262's textured
  triangles; no shader needed), for grass and trees.
- An ambience may set the wind. A switch must not move a particle born
  before it, so the wind at an earlier step stays answerable: whatever
  holds the wind keeps each one it replaced for as long as the longest
  particle life (2370's `AmbienceState` keeps only one ambience back).
- **Either order with 4303:** if 4303 is done, its chains read the wind at
  their own place on each step, by a flag, and a flag's lean joins the
  golden below; if not, nothing to do (4303 reads the wind).
- **Either order with 4308:** if 4308 is done, its stateful particles read
  the wind at their own place on each step; if not, nothing to do (4308
  adds it as one of its fields).

**Out (do not do):**
- 3D foliage (3168);
- wind as a force on a game's bodies (a game adds it);
- sound (2370 has the loop).

**Estimated size:** about 700 lines (code 370, tests 230, docs 100).

## Implementation steps

1. Read 2103, 2370 and 3262 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Write the function.
3. Wire the readers.
4. Add the sway and the docs.

## Acceptance criteria

- [ ] With strength zero nothing moves.
- [ ] Rain's slant and grass's sway both point with `dir` in one golden.
- [ ] With a gusting wind, `particles_at` for a step gives the same
  particles whether or not earlier steps were computed (2103's property,
  run again).
- [ ] An ambience's switch leaves every particle born before it on its
  path.
- [ ] The same step gives the same wind on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the gust at its period's ends; a switch within a particle's life.
- Property: a particle's place doesn't depend on the steps computed.
- Snapshot / integration: the golden above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

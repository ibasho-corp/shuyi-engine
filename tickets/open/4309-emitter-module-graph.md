---
id: "4309"
title: "Effects as a stack of modules: an effect file of several emitters, each a list of spawn, update and draw modules with parameters a game sets"
type: feature
milestone: "Engine: animation"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4308"]
nick_input: none
completed:
---

# 4309 — Effects as a stack of modules

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Niagara-style VFX, Particle Systems, Flipbook Textures, Smoke / Fire
Simulation (as authored effects).

Unreal's Niagara, Unity's VFX Graph and Godot's process materials let an
effect be composed from named modules and driven by parameters. 2103 and
4308 give one emitter with fixed fields.

## Nick input

None.

## Scope

**In:**
- An `effect` asset: several emitters with start offsets, each a list of
  modules from a fixed set (spawn rate and burst, shape, initial
  velocity, forces, colour and size over life, flipbook, collide, spawn
  event), evaluated in order.
- `params`: named numbers and colours a game sets on a playing effect (a
  fire's `intensity`), read by any module field through a curve.
- Stock effects: fire, smoke, sparks, dust puff, explosion, magic burst,
  each a file a game may copy.
- `shuyi check` validates an effect file, and the debug view lists
  playing effects with their counts.

**Out (do not do):**
- a node editor (the studio's);
- modules a game writes in code;
- GPU evaluation (4141).

**Estimated size:** about 1,000 lines (code 550, tests 300, docs 150).

## Implementation steps

1. Read 2103 and 4308 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the format (ADR-0007: its `Format`, fuzz-style test and golden
   row).
3. Evaluate module lists over both particle kinds.
4. Add parameters and the stock effects.
5. Write the docs page and the skill pack's entry.

## Acceptance criteria

- [ ] The stock fire with `intensity` at zero spawns nothing, and at 255
  spawns its maximum rate.
- [ ] An effect file naming an unknown module is a problem code naming
  it.
- [ ] A stock explosion's frames match their golden.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: module order; parameter curves at their ends.
- Property: the reader never panics.
- Snapshot / integration: goldens of the stock effects.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

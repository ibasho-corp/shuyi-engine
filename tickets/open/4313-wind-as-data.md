---
id: "4313"
title: "Wind as one value: a direction and strength with gusts that particles, weather, spring chains and swaying sprites all read"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2103", "2370"]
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

## Nick input

None.

## Scope

**In:**
- `Wind { dir, strength, gust: { period, amount, seed } }` on a stage: a
  pure function of place and step, in `Fx`.
- 2103 and 4308 emitters, 2370's ambiences and 4303's chains take it by
  a flag.
- `Sway { amount, phase_by_x }` on a sprite or tile layer: the top of
  the picture leans by the wind (a sheared quad; no shader needed), for
  grass and trees.
- An ambience may set the wind over time.

**Out (do not do):**
- 3D foliage (3168);
- wind as a force on a game's bodies (a game adds it);
- sound (2370 has the loop).

**Estimated size:** about 650 lines (code 350, tests 200, docs 100).

## Implementation steps

1. Read 2103 and 2370 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the function.
3. Wire the readers.
4. Add the sway and the docs.

## Acceptance criteria

- [ ] With strength zero nothing moves.
- [ ] Rain's slant, a flag's lean and grass's sway all point with `dir`
  in one golden.
- [ ] The same step gives the same wind on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the gust at its period's ends.
- Snapshot / integration: the golden above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

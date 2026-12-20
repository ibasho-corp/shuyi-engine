---
id: "3167"
title: "Positional sound in 3D: a listener and sources in 3D space, pan and falloff from their places, and Doppler from their speeds"
type: feature
milestone: "Engine: 3D"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2363", "3106", "4145"]
nick_input: none
completed:
---

# 3167 — Positional sound in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Spatial Audio (in 3D), Doppler Effect (in 3D).

2363 places sounds in 2D, and its Out says none of the 3D tickets has
sound and names no follow-up.

## Nick input

None.

## Scope

**In:**
- A `Listener3 { pos, forward, up, velocity }` taken from a 3D view's
  camera by default, and an `FxVec3` position on a play request.
- 2363's falloff curves by 3D distance; pan from the source's direction
  in the listener's frame, with sounds behind made quieter and duller
  through 4145's distance filter.
- 4145's Doppler from the 3D speeds.
- Split screen (3120): the nearest listener wins, as 2363 decides for
  2D.

**Out (do not do):**
- head-related filters, ambisonics and convolution (2933);
- occlusion by walls (2911);
- reverb zones in 3D beyond 4146's shapes given a height.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 2363, 4145 and 3106 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the listener and the 3D position.
3. Compute pan, gain and pitch.
4. Add it to the first-person example and the sound page.

## Acceptance criteria

- [ ] A source to the listener's right is louder in the right channel,
  and swapping `forward` swaps the channels.
- [ ] Gain at the falloff's far end is zero, and at its near end full,
  with a test each.
- [ ] The mix of a fixture scene is bit-equal on two runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: pan and gain at the four sides and the two ends.
- Snapshot / integration: the fixture's mix hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

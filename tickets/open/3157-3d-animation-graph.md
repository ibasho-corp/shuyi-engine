---
id: "3157"
title: "A 3D animation graph: 2104's states over 3110's clip mixes, additive layers, and blend spaces in one and two dimensions"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3110", "2104", "2159"]
nick_input: none
completed:
---

# 3157 — A 3D animation graph

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
State Machines, Animation Blending, Blend Spaces, Additive Animation,
Skeletal Animation, Animation Canceling (a transition's interrupt rule).

3110 mixes several clips with weights and bone masks; its Out leaves
animation state machines for 3D to a follow-up that does not exist.
2104, 2134 and 2159 give 2D states, additive layers and blend spaces.

## Nick input

None.

## Scope

**In:**
- The 2D graph's data (states, conditions on parameters, transitions
  with a cross-fade and an interrupt rule, `BlendSpace1` and
  `BlendSpace2`, `Layer { mode: Override | Additive, mask }`) evaluated
  into 3110's `AnimationMix`. One graph format for 2D and 3D, with the
  pose type the only difference.
- Frame events from clips reach the game as in 2104.
- The debug view (2320) shows the active state and weights.

**Out (do not do):**
- inverse kinematics (3158);
- root motion (3159);
- a node editor for graphs.

**Estimated size:** about 1,100 lines (code 600, tests 350, docs 150).

**Split:** past 1,000 lines, split off blend spaces into a new ticket.

## Implementation steps

1. Read 3110, 2104, 2134 and 2159 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Make the graph generic over the pose, or add a 3D evaluator,
   whichever the shipped code allows with less new surface; say which in
   the notes.
3. Add additive layers for 3D.
4. Add the debug lines and the docs.

## Acceptance criteria

- [ ] A walk-to-run blend space at half speed weights the two clips
  equally.
- [ ] An additive lean over a run changes the spine and not the feet.
- [ ] The graph's state after 1,000 steps is equal on two runs and on
  wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: transition conditions; blend-space weights at corners.
- Snapshot / integration: a pose sequence's golden hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

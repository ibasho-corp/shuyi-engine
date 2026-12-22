---
id: "4302"
title: "Root motion for 2D bone clips: a clip's root bone moves its character through the mover, so feet do not slide"
type: feature
milestone: "Engine: animation"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2105", "2134"]
nick_input: none
completed:
---

# 4302 — Root motion for 2D bone clips

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Root Motion, Motion Warping (a clip's travel scaled to a target, in 2D).

No ticket lets a 2D animation move its character: a lunge or a climb is
animated in place and moved by code that must guess its distance.

## Nick input

None.

## Scope

**In:**
- `root_motion: true` on a bone clip: the root bone's change per step
  leaves the pose and is returned as a wanted move, which a game hands
  to its mover (1122's collision decides what happens).
- Cross-fades blend the moves by weight.
- `scale_to(distance)`: the rest of the clip's travel scaled to end at a
  given distance.

**Out (do not do):**
- 3D (3159);
- sprite clips (a game moves those by hand);
- choosing clips by motion (2932).

## Implementation steps

1. Read 2105 and 2134 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Extract the root delta, across the loop's seam too.
3. Blend it in transitions.
4. Add `scale_to`.
5. Document it.

## Acceptance criteria

- [ ] A clip whose root travels 48 pixels a loop moves its character 48
  pixels a loop, exactly, over ten loops.
- [ ] Half-way through a cross-fade between a clip that moves 2 a step
  and one that moves 4, the move is 3.
- [ ] `scale_to` reaches a distance 25 percent longer on the clip's last
  step.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the seam; the blend.
- Snapshot / integration: positions over a clip.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

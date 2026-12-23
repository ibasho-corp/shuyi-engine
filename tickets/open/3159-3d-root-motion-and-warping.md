---
id: "3159"
title: "Root motion in 3D: a clip's root bone moves the character through the mover, and motion warping bends a clip's travel to reach a target"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3110", "3105"]
nick_input: none
completed:
---

# 3159 — Root motion in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Root Motion, Motion Warping.

No ticket lets an animation move its character. Without it feet slide,
and a vault never lands on the ledge it was aimed at.

The root bone's change is read from 3110's mix, sampled and
blended in `Fx12` in `shuyi-3d`'s pure part (3104's ADR amends ADR-0011 §4,
so rules may read it).

## Nick input

None.

## Scope

**In:**
- `root_motion: true` on a clip: the root bone's change per step is
  taken out of the pose and handed to 3105's character mover as a wanted
  move; blended clips blend their moves.
- `Warp { window, target }`: within a window of the clip (named by frame
  events), the remaining root travel and turn are scaled so the root
  ends at the target.
- Both in the simulation, in `Fx12`.

**Out (do not do):**
- 2D rigs (4302);
- matching a clip to the motion (2932);
- climbing rules.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 3110 and 3105 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Extract the root delta in the mix.
3. Feed the mover.
4. Add warping.
5. Document it with a vault.

## Acceptance criteria

- [ ] A walk clip that travels 2 m moves its character 2 m, within one
  unit a loop.
- [ ] Against a wall, the mover stops the character and the pose does
  not pass through.
- [ ] A vault warped to a ledge 20 percent farther lands on it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the delta across a loop's seam.
- Snapshot / integration: positions over a clip, on wasm32 too.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

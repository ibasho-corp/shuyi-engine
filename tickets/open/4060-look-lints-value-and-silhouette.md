---
id: "4060"
title: "Look lints: the frame lint can also warn when a frame's values are flat, when what matters does not stand out from the ground, and when two things share a silhouette"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3483", "4059"]
nick_input: none
completed:
---

# 4060 — Look lints in the frame lint

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Value Hierarchy, Silhouette Readability, Composition (what a check can
see of it), Scale Reference.

3006 (done) and 2324 check that palette roles stay distinct, and 3483
lints a frame's contrast. None looks at a picture the way an art
director does first: in greyscale, and as shapes.

3483 builds the frame linter this ticket extends: `shuyi_ui::frame::lint`,
its `FrameProblem`, `--lint` on `run`, `step` and `frame-png`, and the
`NoFrameProblems` expectation of `play.ron`. A second linter under `shuyi
check` would make an agent call two tools for one frame. The three
warnings here differ in one thing: they need the painted picture, where
3483's read the buffer.

Amended 2026-12-22 (audit): the warnings are new kinds of 3483's `FrameProblem`, found by its lint, in place of a `shuyi check --look` of their own.

## Nick input

None.

## Open questions

- Q1 [technical] Where does a game say which things are the player, a threat or a pickup? | default: a `focus` list in `play.ron` that names scene items by kind; the worker checks first that a scene item can be traced to its rectangle in the frame | open

## Scope

**In:**
- Three new kinds of `FrameProblem`, each with a problem code and a page:
  - flat values: the luminance histogram spans too little, or one band
    holds nearly everything;
  - focus: a thing tagged as the player, a threat or a pickup (Q1)
    differs from the ground around it by less than a luminance step;
  - silhouette: two kinds of thing whose filled outlines overlap too much
    to tell apart at play size.
- They are found by a second function beside `lint`, over the picture the
  painter gives (`raster::Painter`) and the buffer it was painted from.
- They are matters of taste, so they are asked for: `look: true` (`--look`)
  beside `lint` on `run`, `step` and `frame-png`, answered in the same
  `frame_problems`. With no painter, a limit says they weren't checked.
  `NoFrameProblems` leaves them out; a scenario asks with
  `NoLookProblems`.
- Thresholds as data with defaults measured on the examples, so every
  shipped example passes.
- `frame-png --grey` and `--silhouette` show what the lint saw.
- **Either order with 4003:** if 4003 is done, its tour asks for these
  three too and puts them beside each frame's tile; if not, nothing to do
  (4003 asks for them when it lands).

**Out (do not do):**
- a lint of its own under `shuyi check`, or a list of scenes of its own:
  every screen in one run is `shuyi tour` (4003 does it);
- judging beauty;
- leading lines and storytelling (4059 teaches them; no check claims to
  see them);
- 3D views until a 3D raster golden exists.

**Estimated size:** about 700 lines (code 350, tests 250, docs 100).

## Implementation steps

1. Read 3483, 3006, 2324 and 4003 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins. Settle Q1.
2. Write the three measures on the raster, and their `FrameProblem`
   kinds.
3. Measure the examples and set the defaults.
4. Add `look` to the three operations, `NoLookProblems`, the two
   `frame-png` flags, the problem codes' pages and the skill's note.

## Acceptance criteria

- [ ] A scene of mid greys only raises the flat-values warning; the
  shipped examples raise none.
- [ ] A player sprite within one luminance step of its ground raises the
  focus warning naming both.
- [ ] Two identical outlines with different colours raise the silhouette
  warning; a circle and a square of one size do not.
- [ ] `run --lint` alone gives none of the three, and `NoFrameProblems`
  passes on a frame with only these. `NoLookProblems` fails on it.
- [ ] A session without a painter answers a limit, not an empty pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each measure on a synthetic frame, at and just past its
  threshold.
- Snapshot / integration: `run --lint --look` on an example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

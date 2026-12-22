---
id: "4060"
title: "Look lints: `shuyi check` warns when a frame's values are flat, when what matters does not stand out from the ground, and when two things share a silhouette"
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

# 4060 — Look lints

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

## Nick input

None.

## Scope

**In:**
- Three warnings over a scene's raster frame, each with a problem code
  and a page: flat values (the luminance histogram spans too little, or
  one band holds nearly everything); focus (things tagged as the player,
  a threat or a pickup differ from the ground around them by less than a
  luminance step); silhouette (two kinds of thing whose filled outlines
  overlap too much to tell apart at play size).
- Thresholds as data with defaults measured on the examples, so every
  shipped example passes.
- `shuyi check --look` runs them on the scenes a game lists; `frame_png
  --grey` and `--silhouette` show what the lint saw.

**Out (do not do):**
- judging beauty;
- leading lines and storytelling (4059 teaches them; no check claims to
  see them);
- 3D views until a 3D raster golden exists.

**Estimated size:** about 850 lines (code 450, tests 300, docs 100).

## Implementation steps

1. Read 3483, 3006, 2324 and 4003 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the three measures on the raster.
3. Measure the examples and set the defaults.
4. Add the flags, the problem codes' pages and the skill's note.

## Acceptance criteria

- [ ] A scene of mid greys only raises the flat-values warning; the
  shipped examples raise none.
- [ ] A player sprite within one luminance step of its ground raises the
  focus warning naming both.
- [ ] Two identical outlines with different colours raise the silhouette
  warning; a circle and a square of one size do not.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each measure on a synthetic frame, at and just past its
  threshold.
- Snapshot / integration: `shuyi check --look` on an example.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

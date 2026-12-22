---
id: "3129"
title: "Many lights in a 3D view: clustered forward shading past 3104's eight point lights, with the count a budget of the target profile"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3117", "3124"]
nick_input: none
completed:
---

# 3129 — Many lights in a 3D view

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Clustered Forward / Deferred Lighting, Tiled Lighting.

3104 caps a view at eight point lights. 3117's Out promises clustered
shading as a follow-up when a measured scene needs it, and no ticket
exists. A street of lamps or a cave of torches passes eight at once.

## Nick input

None.

## Scope

**In:**
- Lights binned into view-space clusters (tiles by depth slices) on the
  CPU each frame, read by the fragment stage; the bins are view data,
  never simulation state.
- `max_lights` and `max_lights_per_cluster` in the target profile, with
  a problem code when a view passes them and the nearest lights kept.
- A bench scenario (ADR-0008 §6) of 256 lights, in CI's perf job.
- The ADR says why forward clustered and not deferred (transparent
  surfaces, WebGL 2's targets).

**Out (do not do):**
- stochastic many-light sampling (2928);
- the 2D light cap (4137);
- shadows for every light (3117's own caps stay).

**Estimated size:** about 1,000 lines (code 600, tests 300, docs 100).

## Implementation steps

1. Read 3104, 3117 and 3124's ADR and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Write the ADR.
3. Build the binning and the shader read.
4. Add the budget, the problem code and the bench.

## Acceptance criteria

- [ ] A view with 256 point lights paints within the bench's budget on
  the desktop profile.
- [ ] A view over `max_lights` reports the problem code once and keeps
  the nearest.
- [ ] Eight lights paint exactly as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the binning of a light on a cluster edge.
- Snapshot / integration: a many-light golden; the bench.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

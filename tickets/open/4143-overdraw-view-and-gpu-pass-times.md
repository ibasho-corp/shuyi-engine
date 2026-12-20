---
id: "4143"
title: "Where a frame's GPU time goes: a time per render pass in the profiler, and an overdraw view with a count CI can cap"
type: feature
milestone: "Engine: debug view"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2382", "2331"]
nick_input: none
completed:
---

# 4143 — Where a frame's GPU time goes

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
GPU Profiling, Frame Budget, Overdraw Reduction, Draw Call Batching
(seen per pass).

2382 times the whole frame on the GPU and leaves a time per pass to a
ticket if a developer asks. Nothing shows overdraw, the usual cost of 2D
layers and particles.

## Nick input

None.

## Scope

**In:**
- A timestamp pair per node of 2331's graph, shown in 2325's profiler as
  a stacked bar and returned by `shuyi perf`.
- An overdraw view in the debug view: each pixel tinted by how many
  times it was drawn; and an average overdraw number per frame from the
  raster reference, which a bench scenario may cap in CI.
- Draw calls per pass, beside 3341's totals.

**Out (do not do):**
- fixing what it finds;
- CPU profiling (2325);
- consoles' own profilers.

**Estimated size:** about 650 lines (code 350, tests 200, docs 100).

## Implementation steps

1. Read 2382, 2331, 2325 and 3341 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the timestamps per pass.
3. Add the overdraw count and view.
4. Document both.

## Acceptance criteria

- [ ] The passes' times sum to the frame's GPU time within the measured
  error.
- [ ] A fixture of three full-screen layers reports an overdraw of 3.0.
- [ ] A backend without timestamp queries shows the passes without
  times, and says why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the overdraw count on the fixture.
- Snapshot / integration: `shuyi perf`'s output shape.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

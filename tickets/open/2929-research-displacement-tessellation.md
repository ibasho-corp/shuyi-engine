---
id: "2929"
title: "Research: real displacement in 3D: tessellation, displaced meshes and micro-displacement, on targets that have no tessellation stage"
type: research
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3124", "3143"]
nick_input: none
completed:
---

# 2929 — Research: real displacement in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Displacement, Tessellation, Micro-Displacement.

3143 fakes depth by parallax. Real displacement moves vertices, which
needs the vertex stage 3123 excludes, and wgpu has no tessellation
shaders.

## Nick input

None.

## Scope

**In:**
- `docs/research/2929-displacement.md`: the ways to displace without a
  tessellation stage (meshes subdivided at bake, levels chosen by
  distance as 3155's terrain does; a vertex-stage height lookup;
  compute-made geometry), their cost, and where each engine stands.
- A spike of bake-time subdivision with a vertex-stage height lookup on
  one fixture.
- A verdict for each of the three terms, an ADR if something is to be
  built, and its tickets.

**Out (do not do):**
- building it;
- terrain (3155);
- virtual geometry (2930).

## Implementation steps

1. Read 3124's ADR, 3143 and 3155 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Survey and spike.
3. Write the report, the ADR if any, and the tickets.

## Acceptance criteria

- [ ] The report gives a verdict for each of the three terms.
- [ ] Any build ticket it writes is in `tickets/open/` and linked.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None beyond the spike.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

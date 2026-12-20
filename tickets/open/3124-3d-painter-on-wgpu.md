---
id: "3124"
title: "Research: the 3D painter on wgpu: float colour targets, a vertex stage and compute for 3D, and a 3D render graph, beside 3104's miniquad painter"
type: research
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3104", "3325", "2331"]
nick_input: none
completed:
---

# 3124 — Research: the 3D painter on wgpu

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Render Graph (for 3D), HDR Rendering (the targets it needs).

3104 paints 3D over miniquad with `RGBA8` targets only (GL 3.3 and WebGL
2), yet 3121 adds HDR colour on top of it. 3123's Out excludes vertex
shaders and compute, and 2331's Out says a 3D graph waits for 3D on
wgpu. No ticket plans 3D on wgpu. Many tickets of this batch need one of
the three: a float target (3136, 3140), a vertex stage (3168, 3153) or
compute (2929, 2930).

## Nick input

None.

## Scope

**In:**
- A report, `docs/research/3124-3d-on-wgpu.md`: what 3D needs from
  `shuyi-gpu` (3325) that the miniquad painter cannot give (float and
  depth targets, a vertex stage a game may fill, compute, storage
  buffers), measured on a spike that draws 3103's fixture scenes.
- Which targets keep the miniquad painter (WebGL 2, old GL) and what
  each loses, written as `limits` entries.
- An ADR (the `write-adr` skill) deciding the path: one 3D painter on
  wgpu with a GL fallback, or two painters; and how 2331's graph hosts
  3D passes.
- The build tickets the ADR needs, written with `write-ticket`, and the
  `blocked_by` of this batch's tickets corrected to them.

**Out (do not do):**
- building the painter (the tickets this one writes);
- ray tracing (2911);
- changing 3104's scope.

## Implementation steps

1. Read 3104, 3325, 2331, 3121 and ADR-0011, ADR-0136 and what they
   shipped (types, files, ADRs) before writing anything; where a name
   below differs from the shipped one, the shipped one wins.
2. Build the spike on a scratch branch: 3103's fixture scenes through
   `shuyi-gpu` with a float target and a vertex-stage hook. Measure
   frame time and binary size on the desktop and the web.
3. Write the report, then the ADR.
4. Write the build tickets and fix the edges of the tickets that named
   this one.

## Acceptance criteria

- [ ] The report states, per target profile, which of float targets, a
  vertex stage and compute it has, from a measured run.
- [ ] The ADR is in `docs/adr/` and names the build tickets.
- [ ] Every open ticket blocked by 3124 is blocked by a build ticket
  instead, or says why not.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- None beyond the spike's own run, which is not merged.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

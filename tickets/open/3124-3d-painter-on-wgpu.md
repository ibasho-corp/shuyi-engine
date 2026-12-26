---
id: "3124"
title: "Research: what 3D needs from shuyi-gpu: float colour targets, a vertex stage and compute per target, 3D passes in the render graph, and how a look the software raster can't draw is tested"
type: research
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3103", "3325", "2331"]
nick_input: none
completed:
---

# 3124 — Research: what 3D needs from `shuyi-gpu`

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Render Graph (for 3D), HDR Rendering (the targets it needs).

**Which painter is settled.** There is one GPU 3D painter, 3104's: a pass
over `shuyi-gpu` (its `raw` module, with a depth texture), with GL 3.3 and
WebGL 2 as the floor through wgpu's GL backend (ADR-0136 §6). Miniquad
leaves the engine (§16), so no target keeps a miniquad painter.

**What isn't settled.** 3104 plans `RGBA8` targets only, yet 3121 adds HDR
colour on top of it. 3123's Out excludes vertex shaders and compute, and
2331's Out leaves the 3D graph to this ticket. Many tickets of this batch
need one of the three: a float target (3136, 3140), a vertex stage (3168,
3153) or compute (2929, 2930). WebGL 2 has no compute (ADR-0136 §7).

Two more things have no owner:

- **Surface targets.** 3104 is a forward painter: its colour comes out
  already lit. Later effects read the surface itself: normals (3121's
  outline, 3128, 3135), roughness (3135), velocity (3140), diffuse light
  apart (3145). 3127's contact shadows and 3147's normal and roughness
  decals must run before the lighting. No ticket makes these targets, so
  each would add its own pass.
- **The test of a look the raster doesn't draw.** ADR-0052 §1 compares
  every painter with the software raster. Some tickets say "a CPU
  reference where cheap" (3126, 3127, 3137) and leave the rest without a
  test, and 3126 asks for a golden of an area light that its raster only
  stands in for with a point light. An agent also sees none of it in
  `frame-png`.

This research needs 3103's fixture scenes and `shuyi-gpu`, not a finished
GPU painter, so 3104 is no blocker: its plan is read here, not its code.

Amended 2026-12-22 (audit): the questions ADR-0136 already answered are
out, 3104 no longer blocks this, and the ADR also settles the surface
targets and how GPU-only looks are tested.

## Nick input

None.

## Scope

**In:**
- A report, `docs/research/3124-3d-on-wgpu.md`: what 3D needs from
  `shuyi-gpu` (3325) beyond ADR-0136 §6's pass (float targets, a vertex
  stage a game may fill, compute, storage buffers), measured on a spike
  that draws 3103's fixture scenes. A table says what each backend and
  target profile has, WebGL 2 and GL 3.3 included, and what a view loses
  without it, as `limits` entries.
- An ADR (the `write-adr` skill) that decides:
  - what 3D asks for in `Wants`, and how 2331's graph hosts 3D passes;
  - which surface targets exist (normal, roughness, velocity), whether
    from a pass before the lighting or as extra targets of the main pass,
    on which profiles, each made only when an effect or a decal of the
    view reads it, and once a frame;
  - **where the raster stops.** A look gets a raster version only when it
    reuses what the raster already does (a mirrored redraw, an exposure).
    Any other look is tested in the `render` job through `Gpu::headless`
    on lavapipe, in two ways: a property of the picture that fails when
    the effect is off or wrong (a contact line darker than the open
    floor), and a checked-in picture from that Mesa version, compared
    within a named tolerance and blessed again, with the reason, when
    Mesa moves;
  - how an agent sees such a look: 2327's `frame-png --gpu` draws 3D views
    too, and the answer says which painter drew. The raster stays the
    default and the only byte-exact gate.

  It amends ADR-0052 §1 and the line on pictures of a look in ADR-0011 §5.
- The build tickets the ADR needs, written with `write-ticket`. At least
  two, so that no ticket waits for a part it doesn't use: float targets,
  the surface targets and 3D passes in the graph; and the vertex stage and
  compute. The one that brings 3D to `frame-png --gpu` has 2327 in its
  `blocked_by`.
- The tickets that name this one, corrected: their `blocked_by` names the
  build ticket they need, and those that say "a CPU reference where cheap"
  follow the ADR's rule for tests.

**Out (do not do):**
- the painter itself (3104 does it) and the build tickets' work;
- ray tracing (2911).

## Implementation steps

1. Read 3103, 3325 and 2331 and what they shipped, ADR-0011, ADR-0052 and
   ADR-0136, and 3104 and 3121 as they stand; where a name below differs
   from the shipped one, the shipped one wins.
2. Build the spike on a scratch branch: 3103's fixture scenes through
   `shuyi-gpu` with a float target, a normal target and a vertex-stage
   hook. Measure frame time and binary size on the desktop, and on the web
   in a page of the spike's own, on WebGPU and on WebGL 2.
3. Write the report, then the ADR.
4. Write the build tickets, and correct the tickets that name this one or
   read a surface target (3121, 3127, 3128, 3135, 3140, 3145, 3147).

## Acceptance criteria

- [ ] The report states, per target profile, which of float targets, a
  vertex stage and compute it has, from a measured run.
- [ ] The ADR is in `docs/adr/` and names the build tickets, the surface
  targets with the ticket that makes each, and the rule for a look the
  raster doesn't draw.
- [ ] Every open ticket blocked by 3124, and every one that reads a surface
  target, is blocked by the build ticket it needs, or says why not.
- [ ] No open 3D ticket asks for a picture that nothing in the plan can
  make, and none leaves an effect without a test.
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

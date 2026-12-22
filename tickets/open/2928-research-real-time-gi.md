---
id: "2928"
title: "Parked: Research: real-time global illumination and many-light sampling for 3D: probe, screen-space, voxel, surfel and hybrid methods, and what to build first"
type: research
milestone: "Engine: ray tracing"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: max
status: blocked
blocked_by: ["2911", "3118"]
nick_input: none
completed:
---

# 2928 — Research: real-time global illumination and many-light sampling

> **Parked** (Nick, 2026-12-20: "we need all of this ticketed", after
the MVP; 2911, which this builds on, is parked): a follow-up of parked
work is parked too (`write-ticket`, *Parked work*). Nobody starts it
until Nick unparks it. Whoever unparks it sets `status: todo` and drops
`Parked:` from the title.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Real-time GI, DDGI (Dynamic Diffuse Global Illumination), Radiance
Cache, Surfel GI, Voxel GI (VXGI), Screen-Space GI (SSGI), Lumen-style
Hybrid GI, Multi-Bounce Indirect Light, Color Bleeding, Many-Light
Sampling, ReSTIR, MegaLights-style Stochastic Lighting, Virtual Shadow
Maps, Distance Field Shadows, Distance Field AO, RT Global Illumination
(RTGI).

3118's Out sends real-time global illumination to 2911's research, which
studies ray and path tracing as a module and names none of these
methods. 3278 researches 2D radiance cascades. Half of this list are
rival answers to one problem, so the first job is to choose.

## Nick input

None.

## Scope

**In:**
- `docs/research/2928-real-time-gi.md`: each method in a paragraph (what
  it needs: ray queries, compute, a voxel or distance-field scene,
  screen data only), what Bevy, Godot, Unity and Unreal ship, and what
  each costs on our targets, from published numbers and a spike of the
  cheapest (screen-space, then probes updated by 2911's rays or by a
  software distance field).
- A recommendation: one method for targets with ray queries, one
  without, and what the rest get (3132's bake).
- The same for many lights with shadows (ReSTIR, stochastic light
  sampling) and for virtual shadow maps and distance-field shadows and
  occlusion: build, wait, or never, with why.
- An ADR, and the build tickets written with `write-ticket`.

**Out (do not do):**
- building any of it;
- 2D (3278);
- the path tracer itself (2911).

## Implementation steps

1. Read 2911, 3118, 3278, 3124's ADR and ADR-0136 and what they shipped
   (types, files, ADRs) before writing anything; where a name below
   differs from the shipped one, the shipped one wins.
2. Survey and spike.
3. Write the report and the ADR.
4. Write the build tickets.

## Acceptance criteria

- [ ] The report covers each term this ticket takes, with a verdict for
  each.
- [ ] The ADR is in `docs/adr/` and names the build tickets, or says
  none and why.
- [ ] Each library named has its license stated and checked.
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

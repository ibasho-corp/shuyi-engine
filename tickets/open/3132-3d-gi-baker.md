---
id: "3132"
title: "`shuyi bake` computes 3D lightmaps and probes: bounced light with colour bleeding, probe volumes that blend, leak checks and light portals"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["3118", "3115"]
nick_input: none
completed:
---

# 3132 — `shuyi bake` computes 3D lightmaps and probes

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Global Illumination (GI), Baked GI, Lightmaps, Light Probes, Irradiance
Volumes, Spherical Harmonics (SH) Lighting, Multi-Bounce Indirect Light,
Color Bleeding, Light Leaking Prevention, Light Portals, Baked AO,
Practical Lights (emissive surfaces that light the bake).

3118 samples lightmaps from another tool and probe grids written by hand,
and computes neither. This is the engine's only light baker. Godot, Unity
and Unreal each ship a baker, so an agent there can light a room with one
command.

Amended 2026-12-22 (audit): the engine bakes no probes before this ticket,
and two bakes must be equal across thread counts and CI's systems.

## Nick input

None.

## Scope

**In:**
- `shuyi bake --light <scene>`: a CPU path tracer over the scene's
  static meshes (a BVH built in the tool) that writes a lightmap atlas,
  a probe grid and baked occlusion. Seeded, so two runs give the same
  bytes.
- Emissive surfaces light the bake; `bounces` is data.
- Several probe volumes per scene, blended at their edges; a probe
  inside a wall is marked invalid and skipped (the leak check), and a
  `Portal` rect guides sky rays through a window.
- Lightmap UVs generated when a mesh has none.

**Out (do not do):**
- baking at run time; real-time global illumination (2928);
- moving lights in the bake;
- a GPU baker.

**Estimated size:** about 1,500 lines (code 900, tests 400, docs 200).

**Split:** past 1,000 lines, split off probe-volume blending, leak
checks and portals (the third bullet) into a new ticket.

## Implementation steps

1. Read 3118, 3115 and 3111 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Write the BVH and the tracer in the tool crate (floats are fine in a
   tool; the output is integers). Sine, cosine and powers come from the
   workspace's `libm`, with no fused multiply-add, and tiles are summed in
   a fixed order.
3. Write the lightmap and probe outputs in 3118's kinds.
4. Add volumes, leak checks and portals.
5. Document the command.

## Acceptance criteria

- [ ] A white room with one red wall bakes a red tint onto the floor
  beside it.
- [ ] Two bakes with one seed are byte-equal, with one thread and with
  many, and equal on CI's Linux, Windows and macOS; the golden table
  holds the result's hash.
- [ ] A probe placed inside a wall does not light the room beyond.
- [ ] A room lit only by an emissive panel is not black.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the BVH against brute force; the furnace test (a closed white
  box keeps its energy).
- Snapshot / integration: the baked room's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

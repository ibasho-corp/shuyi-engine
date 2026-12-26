---
id: "3154"
title: "Under and through 3D water: refraction of what lies below, caustics on the bed, fog and tint under the surface, and an ocean from a baked spectrum"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3153"]
nick_input: none
completed:
---

# 3154 — Under and through 3D water

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Refraction, Water Caustics, Underwater Fog, FFT Ocean, Transmission
(through water).

3153 draws the surface from above. A pool's floor that does not bend,
and a camera that dives and sees clear air, break the picture.

Amended 2026-12-22 (audit): the rules' height over the ocean spectrum undoes
the sideways move, as 3153's does over its waves.

## Nick input

None.

## Scope

**In:**
- Refraction: the scene behind sampled with an offset from the surface
  normal, with the artefact at near objects masked by depth.
- Caustics: a tiling animated pattern (made at load from the seed)
  projected on surfaces below the water by the sun's direction, fading
  with depth.
- Underwater: when the camera is below the surface, fog and tint from
  the water's colours, and the surface seen from below with total
  reflection past the critical angle.
- `waves: Spectrum(id)`: `shuyi bake --ocean` computes a looping set of
  displacement pictures from a wind spectrum by FFT in the tool; the
  painter and the rules sample the same pictures.
  The pictures move points sideways too, so the rules' height undoes that
  move as 3153's `wave_at` does, with the same property test over displaced
  points.

**Out (do not do):**
- ray-traced caustics (2911);
- a run-time FFT;
- swimming rules (a game's).

**Estimated size:** about 1,150 lines (code 700, tests 300, docs 150).

**Split:** past 1,000 lines, split off the baked ocean spectrum into a
new ticket.

## Implementation steps

1. Read 3153 and what they shipped (types, files, ADRs) before writing
   anything; where a name below differs from the shipped one, the
   shipped one wins.
2. Add refraction and caustics.
3. Add the underwater state.
4. Add the ocean bake and its sampling on both sides.
5. Extend the water page.

## Acceptance criteria

- [ ] A straight pole through the surface looks bent at the waterline in
  the golden.
- [ ] Caustics appear on the bed and not above the surface.
- [ ] Two ocean bakes with one seed are byte-equal, and the loop's last
  frame joins its first within tolerance.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: Snell's offset at normal and grazing angles; the FFT against a
  direct sum on 16 points.
- Snapshot / integration: goldens above and below.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

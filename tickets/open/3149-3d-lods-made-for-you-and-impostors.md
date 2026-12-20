---
id: "3149"
title: "Levels of detail made for you in 3D: `shuyi bake` simplifies a mesh into its levels and bakes an octahedral impostor, and levels cross-fade by dither"
type: feature
milestone: "Engine: 3D"
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3119", "3111"]
nick_input: none
completed:
---

# 3149 — Levels of detail made for you in 3D

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Level of Detail, Mesh Simplification, Impostors, Octahedral
Impostors, Tree Impostors, Billboards, Dithered Level-of-Detail Transition,
Silhouette Detail.

3119 swaps `lods: [(max_distance, mesh)]` that an artist made. An agent
has no artist: it needs the levels made from the one mesh, and a far
tree drawn as a picture. 4008 renders sprite sheets from models offline,
for 2D.

## Nick input

None.

## Scope

**In:**
- `shuyi bake --lods <mesh> [--levels n] [--error e]`: quadric-error
  simplification in the tool (our own code, or a crate under MIT or
  Apache-2.0 checked with `cargo deny`), keeping UV seams and the
  silhouette within the error.
- `--impostor`: the mesh rendered from the directions of an octahedral
  grid into an atlas of colour, normal and depth, drawn as a billboard
  that picks and blends the three nearest views.
- `level_fade: Dither { band }` in 3119's draw: two levels cross-fade by a
  screen-door pattern.

**Out (do not do):**
- hierarchical levels for whole districts (2930);
- virtual geometry (2930);
- simplifying skinned meshes.

**Estimated size:** about 1,300 lines (code 800, tests 350, docs 150).

**Split:** past 1,000 lines, split off impostors into a new ticket.

## Implementation steps

1. Read 3119, 3111 and 4008 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Write the simplifier with its error bound.
3. Add the dither fade.
4. Add the impostor bake and its draw.
5. Document both commands.

## Acceptance criteria

- [ ] A 10,000-triangle sphere at half the triangles stays within the
  error bound of the original, and two runs give the same bytes.
- [ ] An impostor of a tree seen from 16 directions is within tolerance
  of the mesh's silhouette at its switch distance.
- [ ] Mid-fade, each pixel shows exactly one of the two levels.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: an edge collapse's quadric; the octahedral mapping round trip.
- Snapshot / integration: goldens of a level and an impostor.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

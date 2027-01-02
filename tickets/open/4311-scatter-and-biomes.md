---
id: "4311"
title: "Things scattered by rules: props placed over a map by density, noise, slope, spacing and exclusion, grouped into biomes, from a seed"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4311 — Things scattered by rules

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). Its first use is the arena start (3628), whose bigger map must not look empty: a criterion more is that trees and stones cover the arena from one `ScatterDef`, never on a start place. The 3D parts wait for 0.4.0.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Procedural Scattering, Biome Rules, Ground Cover, Rocks & Debris
Scattering, Clutter / Props, Set Dressing, Procedural Content Generation
(PCG), Kitbashing (placing parts of a kit by rules), Modular Assets.

2118 (done) makes noise, in `crates/procgen`. Nothing dresses a level:
trees by the hundred, rocks at cliff feet, clutter on a street. Unreal's
PCG and Godot's scatter add-ons do it by rules.

The answer is a list of things and places: plain data that a game loops
over, whatever it keeps its things in.

Amended 2026-12-22 (audit): the output is a plain list, so the ticket waits for neither the level generators nor ECS scenes, and the bake is out.

## Nick input

None.

## Scope

**In:**
- `ScatterDef` in `shuyi-procgen`: layers of `{ things, density, noise,
  min_spacing (Poisson disc), on: tile kinds, slope, avoid: [layers,
  radius], jitter }`, in `Fx`. It is serde, checked as it is read (an
  error names the field), and a game reads it from RON as one of its own
  data tables, with `shuyi_assets::ron::Ron` (ADR-0019 §7).
- `scatter(&ScatterDef, seed, area, ground: impl Fn(Pos) -> Ground) ->
  Vec<Placement>`, where a `Placement` is a thing's name, a position, a
  turn and a scale. `Ground` says the kind, height and slope at a tile. A
  flat map answers slope 0; a 3D terrain can answer its own.
- The cost per tile is bounded: placements go in a grid of cells
  `min_spacing` wide, so a candidate is checked against the cells near
  it, never against every placement.
- `Biome { when: ranges of height, moisture, temperature (noise fields),
  layers }`: which layers apply where, with a blend band.
- An example that dresses a small tile map at load.
- **Either order with 4320:** if 4320 is done, noise has no tile that is
  the same for every seed, and nothing more is needed; if not, 4320 writes
  this ticket's golden placements again.

**Out (do not do):**
- layouts of rooms and caves (2119);
- ECS scenes and their instances (2221): a game on the ECS loops over the
  list and spawns what it likes; a helper is a follow-up if one asks;
- drawing the list in 3D: the same loop, over a game's own meshes;
- `shuyi bake --scatter`: one seed gives the same list at every load, and
  the bake doesn't know a game's ground. `Placement` is serde, so a game
  that wants to edit the list by hand keeps it in a file of its own;
- roads (3156);
- an in-window brush (the studio's).

**Estimated size:** about 800 lines (code 400, tests 280, docs 120).

## Implementation steps

1. Read `crates/procgen/src/noise.rs` and 2118's ADR on what a seed
   promises.
2. Write `ScatterDef`, its checks and `scatter`.
3. Add biomes.
4. Add the golden row and the example.
5. Write the docs page and extend the `shuyi-procgen` skill.

## Acceptance criteria

- [ ] No two things of a layer are nearer than `min_spacing`.
- [ ] A layer with `avoid` leaves the radius empty.
- [ ] On a map four times the area, a layer compares at most a few more
  pairs per candidate, not four times as many (a test counts them).
- [ ] The example places its things with no ECS.
- [ ] One seed gives byte-equal placements on the desktop and wasm32.
- [ ] A biome's band holds things of both neighbours and its core only
  its own.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: Poisson disc spacing; a biome's range test.
- Property: placements stay inside the area.
- Snapshot / integration: a map's placement hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

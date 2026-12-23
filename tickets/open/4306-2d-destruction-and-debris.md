---
id: "4306"
title: "2D destruction: a sprite or a tile breaks into shards that fly as rigid bodies or as particles, and destructible tiles change the map"
type: feature
milestone: "Engine: more styles"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2103", "3262"]
nick_input: none
completed:
---

# 4306 — 2D destruction

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Destruction (in 2D), Fracture (in 2D), Debris, Impact Effects.

No ticket breaks anything in 2D. A crate that bursts and a wall that
crumbles are among the first things a platformer or a shooter asks for.

Amended 2026-12-22 (audit): shards are 3262's triangles rather than
2160's rig meshes, their shape and the area check changed, and physics
(1128) is an either-order clause, not a blocker.

## Nick input

None.

## Scope

**In:**
- `shatter(picture, seed, pieces)`: a sprite's rectangle cut into convex
  Voronoi cells, made at load or by `shuyi bake`, the same from one seed.
  Each shard is its cell with the sprite's own texels, transparent ones
  included, drawn as 3262's textured triangles. A cell with no opaque
  pixel is dropped.
- The shards leave as 2103 particles: one burst of as many particles as
  there are shards. The view keeps the shards' meshes in a list, and the
  skin draws for each particle the shard its `index` picks (a particle's
  `look` is only an index into the skin's looks, and holds no mesh).
- **Either order with 1128:** if 1128 is done, the shards can also leave
  as `shuyi-physics` bodies with convex-hull colliders, under a debris
  budget where sleeping shards fade and go; if not, nothing to do (1128
  adds that way out).
- `Destructible` on a tile layer: a hit removes a tile through a command
  (so the rules, saves and replays see it) and may spawn shards.

**Out (do not do):**
- terrain carved per pixel;
- 3D (3164);
- damage rules (a game's).

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read 2103 and 3262, and 1128 if it is done, and what they shipped
   (types, files, ADRs) before writing anything; where a name below
   differs from the shipped one, the shipped one wins.
2. Write the shatter.
3. Add the particle way out, and the physics one if 1128 is done.
4. Add destructible tiles as a command.
5. Write the docs page.

## Acceptance criteria

- [ ] Every opaque pixel is in exactly one shard, for a solid, a
  ring-shaped and an L-shaped sprite, and one seed gives the same shards.
- [ ] Removing a tile changes the state hash and replays the same.
- [ ] The live shards never pass their cap: the emitter's `max_alive`,
  and with 1128 done the debris budget.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a cell clipped to a rect.
- Snapshot / integration: a crate's burst golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

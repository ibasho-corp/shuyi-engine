---
id: "2168"
title: "The transform pass in shuyi-ecs: one system that resolves 2157's parent table over 2153's ChildOf, parents before children"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2153", "2157"]
nick_input: none
completed:
---

# 2168 — The transform pass in shuyi-ecs

## Context

[ADR-0189](../../docs/adr/0189-an-opt-in-ecs-of-our-own-beside-the-arena.md)
§7 (ticket 2904) answers *parent and child transforms* for both stores
with one kit: 2157's `Pose2` and `Parents`, store-free and generic over
the id, resolved parents before children by (depth, id). An arena stage
keeps `parent` and `local` as fields and calls `resolve` in its step.
`shuyi-ecs` gets one system and no transform hierarchy of its own, so
there is one propagation order to keep equal, not two. Bevy does this
with `Transform`, `GlobalTransform` and its propagation systems.

The sketch is `research/ecs/src/sketches/transforms.rs` (the kit 53
code lines, the ECS side 16, with tests), in 2904's harness. Once 2705's
last commit deletes the harness, read it at the commit
`docs/research/ecs.md` links. It uses a whole-unit offset for a
pose; 2157's `Pose2` adds angle and scale.

It needs 2153's `ChildOf(Entity)` (the relation) and 2157's table. 2139's
numbers and angles are done.

Amended 2026-12-22 (audit): 2157 no longer waits on the rotated sprites.

## Nick input

None.

## Scope

**In:**
- **In `shuyi-ecs`**, a `transform` module:
  - `LocalPose(Pose2)`: an entity's pose on its parent, or in the world
    when it has no `ChildOf`;
  - `WorldPose(Pose2)`: its pose in the world, written only by the pass;
  - `propagate`: one system that gathers every entity with a
    `LocalPose` and its `ChildOf` (if any) into 2157's `Parents<Entity>`,
    resolves it, and writes each `WorldPose`, inserting it where it is
    missing. Parents come before children, by (depth, id), so a child
    reads its parent's pose of this step even when the parent was
    spawned after it. A parent with no `LocalPose`, or despawned, counts
    as none: the child is a root where it stands;
  - a loop is never a hang. The system writes no `WorldPose` that step
    and puts 2157's `ParentsError` in a resource, `PoseError`
    (`Option<ParentsError>`), cleared on the next step that resolves.
    **Either order with 2155:** if 2155 is done, the system also returns
    the loop as an `EcsError` (a tick game logs it, a turn game's
    command is refused), with a test; if not, nothing to do (2155 makes
    this system's loop an `EcsError` when it adds systems that fail).
- **Where it runs:** once a step, after the systems that move things and
  before those that read where things are (collision, the view). The
  game adds it to its schedule with `.after` and `.before`; the module
  docs say where, as ADR-0189 §8's step 5 does for `EcsTickSim`.
  **Either order with 2108:** if 2108 is done, add a paragraph on the
  pass and where it runs to the book's chapter "An optional ECS", with
  its snippet; if not, nothing to do (2108's chapter says it, from this
  ticket).
- Both components are registered by name (`"local_pose"`,
  `"world_pose"`), so they are in the dump, the hash and a scene, like
  any component (ADR-0189 §2, §3).
- `LocalPose` and `WorldPose` are tuple structs with a public field,
  listed in `tools/exhaustive.ron` as `plain` (ADR-0039).

**Out (do not do):**
- 2157's `Pose2`, `Parents` and `resolve` (2157);
- a transform hierarchy of the ECS's own, or `Changed` tracking that
  skips unmoved subtrees: a later ticket, if a measured game asks;
- the arena's side, a few lines a game writes (2157's docs page);
- interpolating poses between steps for drawing (2361, parked).

**Estimated size:** about 350 lines (code 80, tests 180, docs 90).

## Implementation steps

1. Read ADR-0189 §7 and §8, the sketch with its tests, and the code of
   2153 (`ChildOf`) and 2157 (`Parents`, `resolve`, `ParentsError`).
2. Write `crates/ecs/src/transform.rs`: the two components, the
   `PoseError` resource and the `propagate` system.
3. Write the tests below.
4. Write the module docs (and the book's paragraph, as the clause
   says), then run the gates.

## Acceptance criteria

- [ ] A moved parent carries its child and its grandchild in the same
      step, whatever order they were spawned in.
- [ ] Two runs give one hash list, natively and in CI's wasm job.
- [ ] A loop of `ChildOf` leaves every `WorldPose` as it was and sets
      `PoseError`; the next step without the loop clears it.
- [ ] A child whose parent was despawned is a root from then on: its
      `WorldPose` becomes its `LocalPose` (a parent at x 100 and a
      child's `LocalPose` at x 3 give 103, then 3 after the despawn).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a three-level chain; spawn order reversed; a loop; a despawned
  parent.
- Property: random forests resolved by the system equal 2157's `resolve`
  on the same links.
- Snapshot / integration: a golden hash list over 50 steps of a moving
  chain, on native and wasm32.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

---
id: "2711"
title: "RTS steering: separation, arrival, pushing with priorities, groups and formations"
type: feature
milestone: "Engine: real-time strategy"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: xhigh
status: todo
blocked_by: ["2708", "2710"]
nick_input: none
completed:
---

# 2711 — RTS steering: separation, arrival, pushing, groups, formations

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): genre packs moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

[ADR-0015](../../docs/adr/0015-real-time-strategy-at-scale-command-sims-columns-flow-fields-and-ai-in-layers.md)
§6. After 2710, units follow flow fields but pass through each other and
pile onto one point at the goal. Steering (Craig Reynolds, *Steering
Behaviors For Autonomous Characters*, 1999) makes them spread out, pass
each other and stop in an area. It is a weighted sum of small forces, in
`Fx`, read from the spatial grid (2708).

**Read the last state, write the next** (ADR-0015 §3) holds here too:
each unit computes its own velocity and its own push from its
neighbours' last positions, and writes only its own row. No unit moves
another. That keeps the result independent of the order units are
visited in, and ready for 2717.

**Not every row can move.** ADR-0015 §3 makes buildings and resource
nodes unit rows with speed 0, and 2712 asks that a holding unit never
moves. A unit against a wall can't move that way either. So the pushing
rule says who is fixed, or the other unit of the pair would never get
out of the overlap.

**2718 gates the cost, late.** It comes after the AI and the economy, so
this ticket measures a march once and writes the number down, before more
is built on the grid, the fields and the steering.

Amended 2026-12-22 (audit): rows that can't move are never pushed, the
overlap tolerance is promised for pairs and measured for crowds, and the
march's instructions per step are measured here.

## Nick input

None.

## Scope

**In:**
- **`Fx` roots:** steering needs `FxVec2::length` and `normalize`.
  **From 2139 (done):** `Fx::sqrt`, `FxVec2::length`, `length_squared`
  and `normalize` exist: use them.
- **Settings per kind**, a `steer` block in `*.unit.ron` with defaults:
  `separation_radius`, `separation_weight`, `flow_weight`,
  `arrival_radius`, `push_iterations` (the last one in `RtsSettings`).
- **`shuyi_rts::steer`**, each step, per unit, in `Fx`:
  - **the wanted direction:** the flow field's direction (2710), the
    straight line, or the unit's formation slot;
  - **separation:** for each neighbour within `separation_radius` (a
    `within_radius` query on 2708's grid), a push away, stronger the
    closer it is: `(r − d) / r` along the line between them. Two units
    on one point push apart along a fixed direction chosen from their
    ids, never a random one;
  - **arrival:** inside `arrival_radius` of the goal, speed falls in
    proportion to the distance;
  - the velocity is the weighted sum, capped at the kind's speed (and at
    the group's speed, below). With `Hold` at the head of its orders, it
    is zero.
- **Groups:**
  - the units of one move command form a `Group` (`GroupId`, members,
    leader = the lowest `UnitId`, goal, optional formation);
  - a group moves at its slowest member's speed;
  - **the arrival area:** a circle around the goal whose area is the
    members' total area divided by a packing setting (default 0.6, as
    an `Fx`). A member stops when it is inside the area and touches a
    stopped member of its group, or reaches the goal point. So the
    first ones stop at the goal and the rest fill around them;
  - a group ends when every member has stopped or taken another order.
- **Formations:**
  - `*.formation.ron`: a name and slots, each an offset from the leader
    in `Fx`, turned with the leader's facing through
    `shuyi_core::Angle`'s `sin_fx` and `cos_fx` (2139, done);
  - members take slots in a fixed order: by kind index, then by
    `UnitId`;
  - `Move` and `AttackMove` gain `formation: Option<String>`, with a
    serde default, so old records still load;
  - the format (ADR-0007): `formation`, extension `.formation.ron`, with
    a fuzz-style test and a determinism fixture (each fixture's decoded
    hash as a row of `shuyi-rts`'s golden table, 2116's
    `shuyi_assets::golden`, which 2707 runs on wasm32 in CI's
    `determinism` job).
- **Pushing** (ADR-0015 §6), after moving, for `push_iterations` rounds
  (default 2):
  - each unit sums the overlaps with its neighbours at the new positions
    and moves itself out by its share;
  - **fixed rows** take no share, and the other unit takes all of the
    overlap. A row is fixed when its kind's speed is 0, when its head
    order is `Hold`, or when a wall stopped its push in the round before
    (a flag it writes in its own row, cleared each step). Two fixed rows
    stay as they are;
  - otherwise its share: an idle unit takes all of an overlap with a
    moving one; a unit takes all of an overlap with an enemy if it
    overlaps an ally too, so allies make way first; otherwise the two
    take half each;
  - a push never moves a unit into a wall cell of its class; it stops at
    the edge;
  - rows with a `footprint` are left out of separation and pushing: their
    cells are walls (2709) for the classes they block, and an air unit
    passes over them. So a query reaches only as far as the largest
    radius of a kind without one.
- **The tolerance**: a setting (default a quarter of the smaller
  radius). Two units alone that start a step apart end it overlapping no
  more than that, unless both are fixed. In a crowd, a fixed number of
  rounds can leave more: the thousand-unit test measures how much.
- **ADR-0015 §6** promises the tolerance for every unit and names no
  fixed row: amend its *Pushing* bullet (`write-adr` skill).
- **The march's cost:** instructions per step of 1 000 units of one
  player, ordered in 10 groups across a 256 × 256 map, counted by
  Callgrind on Linux over a release test binary, and written in the
  completion notes beside `steam-deck`'s `frame_instructions`
  (20 000 000, `targets/steam-deck.ron`). It gates nothing here. If it is
  over, write a ticket for the cost.

**Out (do not do):**
- RVO2, ORCA or any velocity obstacles (ADR-0015 §6; a later ticket if a
  game needs them);
- choosing targets, and fighting (2712);
- squads and their decisions (2714);
- the bench scenarios and their gates (2718);
- threads (2717).

## Implementation steps

1. Use 2139's `Fx` roots.
2. Write separation and arrival over the spatial grid, reading last
   positions and writing next ones.
3. Write `Group`, its speed and the arrival area.
4. Write formations, the format and the command field.
5. Write pushing with fixed rows, priorities and the wall rule.
6. Measure the march.
7. Write the README's steering section, with the settings and what each
   costs.

## Acceptance criteria

- [ ] Two units alone, from random starts with no overlap and random
      orders, on open ground or with one against a wall, end no step of
      600 overlapping more than the tolerance, unless both are fixed
      (property test).
- [ ] 1 000 units ordered to one point all stop within 1 200 steps,
      inside a circle 1.5 times the arrival area's radius, with zero
      velocity (integration test). The largest overlap on the way is
      measured, written in the completion notes, and held as that test's
      bound.
- [ ] No row of speed 0, and no unit whose head order is `Hold`, is ever
      moved by a push (property test).
- [ ] The march's instructions per step are in the completion notes, with
      the command.
- [ ] A group moves at its slowest member's speed (unit test).
- [ ] Members of a formation move take their slots in the documented
      order, and reach them on open ground (unit test).
- [ ] An idle unit yields to a moving one; a unit between an ally and an
      enemy moves before the enemy does (unit tests).
- [ ] A push never leaves a unit in a wall cell (property test).
- [ ] Visiting the rows in reverse order gives the same hashes (a test
      build flag reverses the passes), which proves no unit writes
      another's row.
- [ ] Two replays of a fixture give the same hash list; old records with
      no `formation` field load.
- [ ] Each formation fixture decodes to its row in `shuyi-rts`'s golden
      table (2116's `shuyi_assets::golden`), checked on x64, ARM64 and
      wasm32 by CI's `test` and `determinism` jobs; arbitrary bytes
      never panic.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: separation between two units; two units on one point; arrival
  slowing; group speed; formation slots; push shares.
- Property: a pair's overlap tolerance; fixed rows; walls; order
  independence.
- Integration: a thousand units to one point.
- Fuzz-style and fixture: the `formation` format.

## Completion notes

---
id: "2106"
title: "Paths for free movement: a navigation mesh built from a tile collision map, routes over it, and a path a mover follows"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["1122"]
nick_input: none
completed:
---

# 2106 — Paths for free movement: a navigation mesh

> **Unparked** (Nick, 2026-11-28, `docs/decisions.md`, *parity with the other engines is tier 2*): real-time core moves to tier 2, the work that brings Shuyi to parity with the other engines. It starts when every id in `blocked_by` is done.

## Context

Found by the 2026-10-20 comparison with Bevy 0.20 and Godot 4.6. Godot
has `NavigationServer2D`, `NavigationRegion2D` and `NavigationAgent2D`;
Bevy uses crates such as `vleue_navigator`. Shuyi has:

- `shuyi_core::path`: Dijkstra over a square grid in four directions,
  for turn games, where a walker steps from tile to tile;
- 1122's collision kit: free movers in `Fx` that stop at walls, and
  nothing that finds a way round them;
- 2709 and 2710 (parked until after the game launches): sectors,
  portals and flow fields shared by armies of a thousand units. Their
  ADR (ADR-0015) lists a navigation mesh among the alternatives it
  didn't take for armies.

A few free movers need a way round walls too: a villager walking to the
shop in a farming game, an enemy chasing the player in a top-down action
game, a follower in a platformer's overworld. This ticket gives them
that, on 1122's `TileCollision`, deterministic and in `Fx`.

The mesh is axis-aligned rectangles, because the walls come from tiles:
rectangles cover a tile map exactly, merge in a fixed order, and need no
triangulation library.

**The walls are grown first, then the mover is a point.** Covering the
raw tiles and moving each portal's ends inward by a radius doesn't keep
a mover clear of walls (worked by hand, 16 px tiles):

- A narrow place inside one rectangle is never tested. Row 0 is open in
  columns 0 to 10, row 1 in columns 0 to 2 and 8 to 10, and the rest is
  solid. Row 0 is one rectangle with a 48 px portal at each end, so a
  mover 20 px tall is sent along a row 16 px tall.
- A portal end moved in by `r` is `r` from the corner along the portal,
  but a segment crossing there at 45 degrees passes `0.71 r` from it.

Growing every solid tile by the mover's half extents answers both, and
is exact for 1122's movers, which are boxes. The price is one mesh for
each size of mover.

Amended 2026-12-22 (audit): the mesh is built from walls grown by the
mover's box, in place of portals shrunk by a radius at each query.

## Nick input

None.

## Scope

**In:**
- **`shuyi_core::nav`**, beside `path` (pure, `no_std`, in `Fx`):
  - `NavMesh::from_tiles(&TileCollision, half: FxVec2) -> NavMesh`, for
    a mover whose box is `2 * half`:
    - each solid tile grows by `half` on every side, and the map's edge
      comes in by `half`. What is left is where the box's centre may
      be;
    - that space is cut along the sorted edges of the grown tiles and
      covered by rectangles, merged greedily in row order (widest run
      first, then as many rows down as fit), so the same map always
      gives the same mesh;
    - edges are inclusive: a mover resting against a wall has its centre
      on one. So a corridor exactly as wide as the box is a rectangle of
      zero width, which is kept, and a portal may have zero length;
    - one-way tiles count as solid (they are a side-view thing;
      documented);
    - a **portal** is the shared edge of two touching rectangles.
  - `NavMesh::locate(point) -> Option<RectId>` and
    `nearest_walkable(point) -> Option<(Fx, Fx)>`, both of the box's
    centre in that space.
  - `NavMesh::route(from, to) -> Option<Path>`, for the box's centre:
    - A* over rectangles; a step costs the distance between portal
      midpoints, and the heuristic is the straight distance. Ties break
      by `(f, g, rect id)`;
    - the corridor of portals becomes corner points with the funnel
      algorithm ("simple stupid funnel", Mikko Mononen, 2010, from
      its description);
    - `None` when the box doesn't fit at `from` or `to`, or they aren't
      connected.
  - **Square roots. From 2139 (done):** `Fx::sqrt` exists: use it.
  - `Path { points: Vec<(Fx, Fx)> }` and `Path::follow(&mut self, pos,
    speed) -> (Fx, Fx)`: the motion for this step toward the next
    point, dropping a point when it is reached and slowing to stop
    exactly on the last one. A game passes the motion to 1122's
    `Mover`, which steps x then y in whole pixels: it can leave a
    diagonal segment by up to a step and slide on a corner, and
    `follow` steers on from where it is. The docs say that the path
    is clear, not each pixel the mover takes.
  - **Either order with 2122:** if 2122 is done, `Path` holds a
    polyline `shuyi_core::curve::Curve` (`Curve::lines(points, false)`)
    instead of its own `points`, and `follow` reads its corners from
    it. `Curve::lines` refuses two points in one place, so a route
    from a point to itself is handled before the curve is built. If
    2122 isn't done, write `Path` as above, and 2122 then writes a
    follow-up ticket that makes the change. `follow` stays this
    ticket's: it steers from where the mover really is, which
    collision can stop, and 2122's `CurveFollower` (which moves by
    distance, and nothing stops) doesn't do that.
- **Changes to the map:** rebuild the mesh. Document the cost
  (measured on a 256 × 256 map in a test: the time, the rectangles and
  the bytes of one mesh), and nothing incremental. A game with movers of
  several sizes builds one mesh a size, and the docs say so beside the
  cost.
- **The debug view (from 2315, done; ADR-0085):** a `nav` channel
  helper, `shuyi_ui::debug::nav::gizmos(&NavMesh, Option<&Path>, to_px,
  &mut Gizmos)`: rectangles (`Bounds`), portals and the path (`Path`).
  If 2317 is done, use its `to_px` and `debug::collide::px`; if not,
  take the caller's offset, as 2317 does, and 2317 moves the helper
  onto `px`.
- **The example:** in 1119's tick example (the dot's room), a second
  dot follows the first round a wall.

**Out (do not do):**
- polygon obstacles from Tiled or LDtk object layers: a follow-up
  after 1124 if a game asks (the mesh here is tile rectangles only);
- movers avoiding each other (steering; for armies, 2711);
- following a curve by distance, with loops and ping-pong (2122's
  `CurveFollower`);
- jumps, ladders and other links between areas;
- crowds and flow fields (2709, 2710);
- 3D navigation;
- code over a store: `NavMesh`, `Path` and `route` name neither
  `Arena<T>` nor `shuyi-ecs`'s `World` (2904's ADR), and a game keeps
  each follower's `Path` in whichever store it uses.

**From 2117 (done):** route through `shuyi_core::path::search`
(`search(start, goal, neighbours, heuristic) -> Found`, generic over the
node and the cost, whose `Default` is a cost of nothing; ties by the
node's order) rather than writing a search here.

## Implementation steps

1. Read 1122's `collide`, `shuyi_core::path` (its determinism rules),
   2709's text for the A* tie-breaks it chose, and 2122's
   `shuyi_core::curve` if it is done.
2. Write the grown walls, the rectangle merge and the portals, with
   tests on hand-drawn maps.
3. Write `route` with the funnel.
4. Write `Path::follow`.
5. Add the debug helper and the example.
6. Run the gates.

## Acceptance criteria

- [ ] The rectangles cover exactly the places where the box's centre may
      be, and their insides don't overlap (a property test).
- [ ] The box, swept along each segment of a route, overlaps no solid
      tile; touching one is allowed (a property test on random maps and
      box sizes).
- [ ] A route exists exactly when a flood fill joins the two points. The
      test's flood fill is its own: every whole-pixel place where the
      box overlaps no solid tile, on maps and boxes of even pixel sizes.
- [ ] The same map, start and goal give the same points on every run.
- [ ] A corridor narrower than the box gives `None`, and one exactly as
      wide gives a route.
- [ ] The example's replay hash is stable across runs and builds.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a U-shaped wall; a corridor exactly as wide as the box; a
  start inside a wall; a goal in a closed room; Context's row 0 map,
  which gives `None` for a box 20 px tall; a route past a corner at 45
  degrees.
- Property: cover and no overlap; the swept box; determinism; `follow`
  never overshoots the last point.
- Snapshot / integration: the example, and the `nav` channel's
  snapshot.

## Completion notes

*(Filled in by the session that completes the ticket.)*

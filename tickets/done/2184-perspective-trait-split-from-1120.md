---
id: "2184"
title: "The `Perspective` trait and the `TopDownGrid` and `TopDown` markers in `shuyi_core::perspective`, split out of 1120 so 3D and the top-down kits start before the camera"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-15
---

# 2184 — The Perspective trait, split out of 1120

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

1120 (world layers and the camera) defines `shuyi_core::perspective`:
the `Perspective` trait, the 2D projection on a trait of its own, and
the `TopDownGrid` and `TopDown` markers (1120's Scope, *Perspective
markers*). Three sprint lanes wait on those names and nothing else of
1120:

- 3101 (the 3D space) adds its 3D markers to the trait (3101's Scope,
  "`shuyi_core::perspective::Perspective` (1120)");
- 3610 (the top-down controller) is generic over `TopDown`;
- 1122's kit and 2185's hits take `P: Perspective` where 1120 asks
  kits to.

1120 itself is a large change to the frame and lands mid-sprint at the
earliest. Splitting the trait out lets 3101 start on day one, and
keeps 1120 to the frame.

## Nick input

`None.`

## Open questions

- Q1 [fact] Are 2740 and 2741 done, so that their markers or trait come here? | default: no, both parked | settled by doc: tickets/open/2740 and 2741 (both parked)
- Q2 [technical] Where does `Perspective2d` live, as `Projection` is behind `shuyi-ui`'s `grid` feature? | default: `frame::perspective` behind `grid` too | settled by agent: crates/ui/src/frame.rs (`#[cfg(feature = "grid")] pub mod perspective`), Scope below
- Q3 [technical] Does `Perspective` carry anything but its bounds? | default: a `NAME`, the catalog's answer id | settled by agent: crates/core/src/perspective.rs (`const NAME`, `docs/modules.ron`'s ids)
- Q4 [fact] Is a unit-struct marker `closed` or `plain` in `tools/exhaustive.ron`? | default: `plain` | settled by doc: tools/exhaustive.ron:9 (`plain`: "or a unit struct")

## Scope

**In:**
- `crates/core/src/perspective.rs`: the trait `Perspective` (no 2D
  projection on it) and the markers `TopDownGrid` and `TopDown`, as
  1120's Scope words them (ADR-0009 §3).
- `Projection` is `shuyi-ui`'s (`crates/ui/src/grid/layout.rs`), which
  `shuyi-core` can't reach (`tools/layers.ron`). So the 2D trait,
  `Perspective2d: Perspective` with its `Projection`, goes in
  `shuyi_ui::frame::perspective`, implemented there for the two
  markers, behind the `grid` feature as `Projection` is (Q2).
- `Perspective` carries `const NAME: &'static str`, the marker's answer
  id in the module catalog (`docs/modules.ron`), for tools and
  messages (Q3).
- 2740 and 2741 are parked (Q1): 2740 adds its `HexGrid` marker, and
  2741 implements this trait.
- The sprint's ticket PR already pointed 1120, 3101, 2740 and 2741 here.
- The markers are zero-sized types listed in `tools/exhaustive.ron` as
  `plain` (a unit struct, Q4) with a comment (ADR-0209).

**Out (do not do):**
- `WorldLayer`, `Camera` or anything in the frame (1120).
- `Isometric`, `SideView`, `HexGrid`, `FirstPersonGrid` (1126, 1127,
  2740, 2741).

**Estimated size:** about 300 lines (code 120, tests 80, docs 100).

## Implementation steps

1. Write `crates/core/src/perspective.rs` and export it from `crates/core/src/lib.rs`; write `Perspective2d` in `shuyi_ui::frame::perspective`.
2. Add a unit test that each marker implements `Perspective`, and that `TopDownGrid` and `TopDown` implement `Perspective2d`.
3. List the markers in `tools/exhaustive.ron`; CI's `api` job shows the listing's new lines (no listing is checked in).

## Acceptance criteria

- [x] `shuyi_core::perspective::{Perspective, TopDownGrid, TopDown}` and `shuyi_ui::frame::perspective::Perspective2d` exist and are documented; `cargo xtask check-layers` passes.
- [x] `cargo xtask tickets doubt` reports no name created by both 1120 and 2184.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit: each marker implements its traits. `cargo xtask api` listing.

## Completion notes

- `shuyi_core::perspective`: the trait `Perspective` (bounds `Copy +
  Default + Debug + Eq + Hash + Send + Sync + 'static`, and `const NAME`)
  and the unit-struct markers `TopDownGrid` (`top-down-grid`) and
  `TopDown` (`top-down`). Unit tests: each marker is a `Perspective`
  with its own name and holds no data; a doc test.
- `shuyi_ui::frame::perspective::Perspective2d: Perspective` with
  `const PROJECTION: Projection`, implemented for both markers as
  `Projection::TopDown`; a unit test and a doc test.
- Both markers listed `plain` in `tools/exhaustive.ron`, with a reason.
- Handed over: 2740 (add `HexGrid` and its `Perspective2d`), 2741
  (implement the trait), 3101 (3D markers implement `Perspective`
  alone, with their catalog ids), 1120 (`Perspective2d` is behind the
  `grid` feature), 1126 and 1127 (their markers' shape).

Deviations:
- The 2D trait is behind `shuyi-ui`'s `grid` feature (on by default),
  as `Projection` is; the ticket didn't say (Q2).
- `Perspective` has a `NAME`, which the ticket didn't ask for (Q3): the
  catalog's id, so tools and messages name a stage's perspective as
  `shuyi new --perspective` does.
- The markers are `plain`, not `closed`: the file's header puts unit
  structs there (Q4).
- Step 3's "add the listing lines": no listing is checked in; CI's
  `api` job prints the new lines. Fixed in the steps.

Breaking: none (additions only).
Book: none, no stage, layer or kit takes a marker yet: the book's chapter on perspectives comes with the first that does (1120, 3610).
Skills: none, no schema, template, format or problem code changed.
Nick input: none.
Follow-ups: none

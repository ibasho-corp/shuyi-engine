---
id: "2184"
title: "The `Perspective` trait and the `TopDownGrid` and `TopDown` markers in `shuyi_core::perspective`, split out of 1120 so 3D and the top-down kits start before the camera"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

## Scope

**In:**
- `crates/core/src/perspective.rs`: the trait `Perspective` (no 2D
  projection on it) and the markers `TopDownGrid` and `TopDown`, as
  1120's Scope words them (ADR-0009 §3).
- `Projection` is `shuyi-ui`'s (`crates/ui/src/grid/layout.rs`), which
  `shuyi-core` can't reach (`tools/layers.ron`). So the 2D trait,
  `Perspective2d: Perspective` with its `Projection`, goes in
  `shuyi_ui::frame::perspective`, implemented there for the two
  markers.
- **Either order with 2740:** if 2740 is done, add its `HexGrid`
  marker in `shuyi_core::perspective`, with `Projection::Hex` as its
  `Perspective2d` projection in `shuyi-ui`; if not, nothing here (2740
  adds it).
- **Either order with 2741:** if 2741 is done, the trait is already in
  `shuyi_core::perspective`, with `FirstPersonGrid` in `shuyi-crawl`:
  add the two markers and the 2D trait to it; if not, write the trait
  here, and 2741 implements it.
- The sprint's ticket PR already pointed 1120, 3101, 2740 and 2741 here.
- The markers are zero-sized types listed in `tools/exhaustive.ron` as
  `closed` with a comment (ADR-0209), or `#[non_exhaustive]` where
  they may grow.

**Out (do not do):**
- `WorldLayer`, `Camera` or anything in the frame (1120).
- `Isometric`, `SideView`, `HexGrid`, `FirstPersonGrid` (1126, 1127,
  2740, 2741).

**Estimated size:** about 300 lines (code 120, tests 80, docs 100).

## Implementation steps

1. Write `crates/core/src/perspective.rs` and export it from `crates/core/src/lib.rs`; write `Perspective2d` in `shuyi_ui::frame::perspective`.
2. Add a unit test that each marker implements `Perspective`, and that `TopDownGrid` and `TopDown` implement `Perspective2d`.
3. Run `cargo xtask api` and add the listing lines.

## Acceptance criteria

- [ ] `shuyi_core::perspective::{Perspective, TopDownGrid, TopDown}` and `shuyi_ui::frame::perspective::Perspective2d` exist and are documented; `cargo xtask check-layers` passes.
- [ ] `cargo xtask tickets doubt` reports no name created by both 1120 and 2184.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Unit: each marker implements its traits. `cargo xtask api` listing.

## Completion notes

*(Filled in by the session that completes the ticket.)*

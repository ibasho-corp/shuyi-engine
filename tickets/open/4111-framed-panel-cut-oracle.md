---
id: "4111"
title: "A framed panel anywhere draws exactly the unbounded panel cut at the buffer's edge: an oracle property for panel_border, title_plate and nine_slice"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4111 — A framed panel anywhere draws the unbounded panel cut at the edge

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3298 made a framed panel partly off the buffer be cut at its edge, not
squeezed onto it. The rule is `inside_buffer`
(`crates/ui/src/frame/draw.rs:431-433`) in `panel_border` (line 398).
Its guard is one example,
`a_panel_half_past_the_edge_is_cut_not_squeezed`
(`crates/ui/src/frame/draw/tests.rs:352`), and `draw/tests.rs` has no
proptest. `title_plate` (`draw.rs:454`) and `nine_slice`
(`crates/ui/src/frame/slice.rs:533`) draw the same kind of picture and
have the same edge.

## Nick input

None.

## Scope

**In:**
- A helper that maps a drawn sprite list to the source pixels it shows
  at each buffer pixel.
- An oracle property over panel positions for `panel_border`, then
  `title_plate` and `nine_slice`.
- 3298's input kept as a fixed case.
- **Either order with 3293:** if 3293 is done, the plate's property
  takes its rule (a plate is never pulled in, and its slices are drawn
  uncut when it fits); if not, the plate's property states the same rule
  as its premise, and 3293 keeps it green.

**Out (do not do):**
- Pulling a plate in at the edge (3293 says it isn't).
- Changing the draw rules unless the property fails (then the fix is in
  scope, as a bug, with a `Behaviour:` line).

## Implementation steps

1. In `crates/ui/src/frame/draw/tests.rs`, write `coverage(sprites)`:
   for each buffer pixel, which picture's source pixel shows there (or
   none).
2. Generator: a buffer of 8..40 by 6..30 cells, a panel `Rect` placed
   anywhere from fully off to fully inside on every side, a `PanelLook`
   with or without a `PanelFrame` and outset 0..8.
3. Property: for a panel not wholly inside, `coverage` of the drawn
   sprites equals the coverage of the same panel drawn into a buffer
   padded by the panel's size on every side, shifted back and cut to the
   buffer.
4. Property: a panel wholly inside keeps whole corners, and every
   sprite's clip lies inside the buffer.
5. Run the same two properties over `title_plate` and `nine_slice`.
6. Keep 3298's input as a fixed case.

## Acceptance criteria

- [ ] The properties hold over 512 cases for each of the three draws.
- [ ] Restoring the squeeze rule from before 3298 (by hand) fails the
      `panel_border` property.
- [ ] Guard (AGENTS.md rule 14): the oracle proptests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the padded-buffer oracle (step 3) and the inside case
  (step 4), for three draws.
- Unit: 3298's input.

## Completion notes

*(Filled in by the session that completes the ticket.)*

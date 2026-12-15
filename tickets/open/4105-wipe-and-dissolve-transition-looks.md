---
id: "4105"
title: "Wipe and dissolve transition looks, in a Bayer order, on `GlyphBuffer::copy_from`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2339"]
nick_input: none
completed:
---

# 4105 — Wipe and dissolve transition looks

## Context

2339 (done) gave the engine its screen transition looks:
`shuyi_ui::frame::transition` with `TransitionLook::Cut` and
`TransitionLook::Fade` on the frame's veil, `progress` and `compose`,
`Ctx::transition_look`, `Game` playing a look from the last frame with
input dropped, every painter drawing the veil, and its ADR
(`docs/adr/0230-*.md`). Its size clause split this part off: past about
600 lines, `Wipe`, `Dissolve` and `copy_from` go to a follow-up. This is
that follow-up, its text taken from 2339's scope.

game#0813
([`0813-screen-transitions.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/0813-screen-transitions.md))
names a wipe of cells among the looks Nick picks from. A dissolve into a
battle, a wipe between rooms are other 2D games' too; on the Playdate a
dissolve is the one-bit way to change a picture.

The one-bit renderer already fades a sprite's pixels out in a 4 × 4
Bayer order (`BAYER` and `shows`, `crates/ui/src/frame/onebit.rs`).

## Nick input

None.

## Scope

**In:**
- **`TransitionLook`** (`crates/ui/src/frame/transition.rs`, already
  `#[non_exhaustive]`) gains:
  - `Wipe { ms: u16, edge: Edge, through: Option<Rgb> }` and
    `Dissolve { ms: u16, through: Option<Rgb> }`;
  - constructors `wipe(ms, edge)` and `dissolve(ms)`; `through(self,
    Rgb)` sets their `through` too; `name()` gives `"wipe"` and
    `"dissolve"`, `ms()` their `ms`.
  - `Edge { Left, Right, Top, Bottom }`, `#[non_exhaustive]` or listed
    `closed` in `tools/exhaustive.ron` (four edges: a closed set): the
    edge the new frame comes in from.
- **`compose`** for them, pure as 2339's:
  - `Wipe`: the first `permille × cols / 1000` columns from its edge
    show `to` (for `Top` and `Bottom`, the first `permille × rows /
    1000` rows); the rest are copied from `from` with `copy_from`.
  - `Dissolve`: a cell shows `to` where its rank in the 4 × 4 Bayer
    order (`BAYER[y & 3][x & 3]`) is below `permille × 16 / 1000`, so
    all of it at 1000 and none at 0. Make `onebit.rs`'s `BAYER`
    `pub(crate)` and use it here; `onebit/reference.rs` keeps its own
    copy, as the reference stays apart from the fast renderer. Copy the
    cells that still show `from` in one pass, cutting `to`'s items once
    against all of them, not with one `copy_from` per cell: an 80 × 30
    frame would otherwise rebuild the item list up to 2400 times a frame.
  - `through`: two halves. Below 500 the look runs at `permille × 2`
    from `from` to a frame of blank cells in that colour
    (`Cell::new(' ', c, c)`, no items, no backdrop); from 500 it runs at
    `(permille − 500) × 2` from that frame to `to`.
  - It sets the frame's transition note, as 2339's looks do.
- **`GlyphBuffer::copy_from(&mut self, other: &GlyphBuffer, rect: Rect)`**
  (`crates/ui/src/frame/glyph_buffer.rs`): `other`'s cells of `rect`, at
  the same place, with `other`'s items clipped to those cells' pixels (a
  sprite keeps its `src`, `dest` and `base`; its `clip` shrinks). This
  buffer's items there are cut first (`cut_items`). It is `blit` for a
  part, in place. `other`'s text runs whose sprites come along come too,
  as `blit` brings them (`copy_runs`, generalised from an offset to the
  cells copied). A see-through cell copied from `from` shows `to`'s
  backdrop; the doc says so (where the backdrop changes with the screen,
  a `Fade` looks right).
- **Either order with 1120** (world layers, parked): if 1120 is done,
  `compose` takes the world-layer items over the cells it takes from a
  frame with them, as it takes the other items, and a test shows it. If
  not, nothing to do (1120's Scope says world layers take part).
- **The toy's lobby** (`Lobby::update`, `crates/ui/src/toy.rs`) asks for
  a `Dissolve` of 400 ms when it opens Key bindings.
- 2339's ADR is amended, not edited: it already says looks are composed
  per cell; if this ticket changes a rule of it, a new ADR supersedes
  that section (the `write-adr` skill).

**Out (do not do):**
- an iris, slides that move whole frames, a crossfade (2339's **Out**);
- the player's reduced-motion setting that turns wipes and dissolves
  into fades (2340);
- shot enters in cinematics (2364).

**Estimated size:** about 900 lines (code 400, tests 400, docs 100).

## Implementation steps

1. Read 2339's ADR, `transition.rs`, `transition/tests.rs`, and
   `glyph_buffer.rs`'s `blit`, `cut_items` and `runs.rs`'s `copy_runs`.
2. Add `copy_from` and a private cut against many rectangles at once
   (one rebuild of the item list), with unit tests beside the buffer's.
3. Add `Edge`, `Wipe` and `Dissolve` to `transition.rs`, their
   constructors, `name`, `ms` and `compose`, with the tests below.
4. Give the toy's lobby its dissolve; add its picture snapshot beside
   2339's fade snapshot in `crates/cli/tests/it/toy.rs` (`--lobby`, the
   second entry picked, `Step::Wait(0.2)`).
5. Update the module docs of `transition.rs` and `glyph_buffer.rs`.

## Acceptance criteria

- [ ] `compose` at 0 gives `from`'s cells and items, and at 1000 gives
      `to`'s, for `Wipe` and `Dissolve`, with and without `through`.
- [ ] Every cell of a composite is the cell at that place of `from`, of
      `to` or of the `through` frame, and every item's visible part lies
      in cells taken from its own frame (property test over random
      frames, looks and progress).
- [ ] The cells showing `to` never decrease as the progress grows, for
      `Wipe` and `Dissolve` (property test).
- [ ] A module that draws over (2358) keeps its cells and items whole at
      every progress of a `Dissolve`.
- [ ] A picture snapshot of the toy's lobby half way through its
      dissolve is reviewed and committed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each look's cells at 0, 250, 500, 750 and 1000, with and without
  `through`; `copy_from` with a rectangle, a sprite, a sprite with a
  `base` and a text run; the dissolve's item list rebuilt once.
- Property: the two composite properties above; `compose` is pure.
- Snapshot: the lobby's dissolve half way.

## Completion notes

*(Filled in by the session that completes the ticket.)*

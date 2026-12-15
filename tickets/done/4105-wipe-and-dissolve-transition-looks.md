---
id: "4105"
title: "Wipe and dissolve transition looks, in a Bayer order, on `GlyphBuffer::copy_from`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2339"]
nick_input: none
completed: 2026-12-15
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

- [x] `compose` at 0 gives `from`'s cells and items, and at 1000 gives
      `to`'s, for `Wipe` and `Dissolve`, with and without `through`.
- [x] Every cell of a composite is the cell at that place of `from`, of
      `to` or of the `through` frame, and every item's visible part lies
      in cells taken from its own frame (property test over random
      frames, looks and progress).
- [x] The cells showing `to` never decrease as the progress grows, for
      `Wipe` and `Dissolve` (property test).
- [x] A module that draws over (2358) keeps its cells and items whole at
      every progress of a `Dissolve`.
- [x] A picture snapshot of the toy's lobby half way through its
      dissolve is reviewed and committed.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each look's cells at 0, 250, 500, 750 and 1000, with and without
  `through`; `copy_from` with a rectangle, a sprite, a sprite with a
  `base` and a text run; the dissolve's item list rebuilt once.
- Property: the two composite properties above; `compose` is pure.
- Snapshot: the lobby's dissolve half way.

## Completion notes

- **`GlyphBuffer::copy_from`** (`crates/ui/src/frame/glyph_buffer/copy.rs`):
  another buffer's cells of a rectangle, in place, with its items
  clipped to them (a sprite keeps `src`, `dest`, `base` and `band`), its
  glyph styles, its text runs (`copy_runs` now takes what a copy brings
  of each sprite, so `blit` and `copy_from` share it) and the pictures
  its painted items show. A wide character comes whole or as a space.
  The crate-private `copy_cells_from` copies many rectangles at once.
- **One cut for many cells:** `copy_cells_from` cuts this buffer's
  items against a mask of the cells copied (`Mask` in `copy.rs`): each
  item is cut by the cells it spans, in runs along each row lengthened
  down the rows, and the item list is rebuilt once; the pieces brought
  are placed in one merge (`place_all`), as one `place` after another
  would. A test-only counter (`glyph_buffer/rebuilds.rs`) shows an
  80 × 30 dissolve rebuilds the list once. A single rectangle cuts with
  `cut_items`, as a fill does, unchanged.
- **The looks** (`crates/ui/src/frame/transition.rs`): `Wipe { ms, edge,
  through }`, `Dissolve { ms, through }`, `Edge` (listed `closed` in
  `tools/exhaustive.ron`), `wipe`, `dissolve`, and `through`, `name` and
  `ms` for them; `compose` takes each cell from one frame in one copy,
  in two halves through a frame of blank cells when `through` is set.
  `onebit.rs`'s `BAYER` is `pub(crate)` and the dissolve's order;
  `onebit/reference.rs` keeps its own.
- **The toy's lobby** dissolves into Key bindings (400 ms), and
  `crates/cli/tests/it/toy.rs` keeps its picture half way
  (`lobby_dissolve_half_way.png`), reviewed: a 4 × 4 checker of the
  lobby's cells and the Key bindings' cells.
- **Tests:** each look's cells at 0, 250, 500, 750 and 1000 with and
  without `through`, all four edges; `copy_from` with a rectangle, a
  sprite, a sprite with a base, text runs and wide characters; property
  tests that each cell and item of a composite is one frame's, that the
  ends are the frames, that `compose` is pure and that the new frame's
  cells never go; a module's bar and rectangle whole through a dissolve
  played by `Game` (`a_module_keeps_its_cells_and_items_whole_through_a_dissolve`).

Deviations:

- A dissolve's cells kept from the old frame are runs along each row,
  a run lengthened down the rows below while they have the same run: at
  0 the whole frame is one rectangle, so the old frame's items come
  whole, not split at every row (the property test's first failure,
  kept in `crates/ui/proptest-regressions/frame/transition/tests.txt`).
- `copy_from` copies nothing between buffers whose cells differ in size,
  and clips the rectangle to both buffers (the ticket said neither).
- ADR-0230 is not superseded: its §6 already says `Wipe` and `Dissolve`
  take cells per cell through `copy_from` under the same rules, and its
  Consequences already say a see-through cell shows the new frame's
  backdrop. No rule of it changed, so no new ADR.
- 2339's fade property (`a_composite_shows_one_frame_whole_at_every_progress`)
  drew `ms` from 0, and a fade of 0 ms is a cut, so its first end is the
  new frame, not the old: Windows CI on #992 found it with `main` merged
  in (reported by 3376's session). Its ends now take a cut's start as
  the new frame; the unit test of a cut already holds `fade(0, …)` to
  `to` as drawn, and the new properties draw `ms` from 1.
- CodeRabbit measured the first cut (each hole against every piece so
  far) as quadratic in the cells: 17 ms a frame for an 80 × 30 dissolve
  in a release build, 300 ms at 160 × 60. The mask cut takes 0.75 ms and
  3 ms. Its pieces are other rectangles than one `copy_from` per
  rectangle gives; the test compares the cells and what covers each
  pixel, in order.
- A copy brings only the pictures of the painted pieces it brings, and
  only those this buffer has none of under that name: a picture it holds
  is its own (in a transition, the newer one; a skin writes it again
  every frame). Two versions of one picture can't both show while a look
  plays: the old frame's cells show the new version. No ticket: it lasts
  a look, and a frame has one picture per name (ADR-0078).
- A wipe or a dissolve through a colour keeps the ticket's blank frame,
  no backdrop: in its first half a see-through cell of the old frame
  shows none (CodeRabbit asked for the new frame's; the doc of `compose`
  now says so).
- 1120 isn't done: its clause now says what 4105 leaves it (world-layer
  items over a copied cell come with it, with a test beside 4105's).

Nothing changes for the game: every change is an addition, and
`TransitionLook` was `#[non_exhaustive]`. Searched: `gh search code
--repo ibasho-corp/visions-of-shuyi 'TransitionLook'` and `'copy_runs OR
cut_items'` (none).

No break: `Edge`, `TransitionLook::{Wipe, Dissolve, wipe, dissolve}` and
`GlyphBuffer::copy_from` are additions. `Edge` joins `TransitionLook` in
`shuyi_platform::prelude` (so in `shuyi::prelude`): a game that wipes
names it, and `check-imports` keeps a game's names in the preludes.

Book: the chapter *Games and screens*' *How the change looks* gains the
wipe and the dissolve.

Skills: none, no schema, template, format or problem code changed.

Game: game#0813 adopts the wipe once the pin moves past this PR.

Split: past 1,000 counted lines (1,302 with the review's changes and the mutants' tests), it
splits cleanly at `GlyphBuffer::copy_from` (`copy.rs`, its tests and
`runs.rs`, about 600 lines) landing before the looks.

Coordinated: no overlap reported by the 8 sessions told (4007, 3990,
3799, 3376, 3975, 4006, 3942, 3980).

Coordinated: 2338 (both touch `crates/ui/src/toy.rs`: this
PR only the lobby's Key bindings arm; whichever lands second merges `main` and re-blesses the lobby's fade and dissolve pictures if its panel frames change them)

Follow-ups: none

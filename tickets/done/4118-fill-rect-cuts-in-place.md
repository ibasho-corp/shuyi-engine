---
id: "4118"
title: "fill_rect cuts sprites in place: no new item list per fill and no Vec per edge sprite"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4118 — fill_rect cuts sprites in place: no new item list per fill and no Vec per edge sprite

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Every frame starts with a fill over the whole buffer, and a fill over
sprites rebuilds the item list:

- `crates/ui/src/game.rs:1143`: each redraw clears the frame with
  `self.buffer.fill_rect(self.buffer.bounds(), blank)`.
- `crates/ui/src/frame/glyph_buffer.rs:1132-1157`: `cut_items` allocates
  `Vec::with_capacity(self.items.len() + 3)` and copies every item once
  any item meets the hole.
- `subtract` (`glyph_buffer.rs:625`) returns a `Vec<Rect>` for each sprite
  on the hole's edge; `copy.rs` and `draw.rs` call it too.

The finder's synthetic scene of 3,686 sprites: a fill meeting items costs
96-117 us, 14 menu fills 300-490 us, the steady frame 550 us. At a typical
40x22-tile map (about 900 sprites) the fills cost about a quarter of
that, still several hundred microseconds on the web or the Playdate.

No open ticket names `cut_items` except 2335 and 2336, which add item
kinds that pass through it.

**Either order with 3221:** if 3221 is done, use its `shuyi-alloc-count`
dev-dependency in `shuyi-ui` for the guard below; if not, add it here and
3221 reuses it.

**From 3292 (done):** the buffer keeps `sort::Tails` beside its items
(each layer's highest key and where the gizmos start), and every list a
cut rebuilds goes back through `GlyphBuffer::set_items`, which recomputes
them. The in-place cut keeps them true too: a cut only removes or splits
items, so recomputing after it is enough. `place` asserts in tests that
they are the items' own, so a cut that forgets fails the crate's tests.

**Either order with 2335:** if 2335 is done, its rotated sprites go
through the in-place cut like any sprite (the reference test covers
them); if not, 2335 adds its item kind to this ticket's reference test.

**Either order with 2336:** if 2336 is done, its shapes go through the
in-place cut (the reference test covers them); if not, 2336 adds its item
kind to this ticket's reference test.

## Nick input

None.

## Open questions

- Q1 [technical] Where do the pieces of a split sprite wait, past its
  first? | default: a scratch `Vec` on the buffer, as step 3 says |
  settled by agent: Scope, **In**, and step 3: no scratch. A field of
  any size grows `GlyphBuffer` (224 bytes, no padding) and fails clippy's
  `large_enum_variant` on `shuyi-platform`'s `Presented` (the frame enum
  is at the limit, boxed or not); a forward pass compacts and counts the
  pieces, and a backward pass writes them.
- Q2 [technical] Does a whole-buffer clear keep the text runs' box? |
  default: yes, `clear()` it | settled by agent: Scope, **In**: the runs
  go to `None`, as `Runs` is never empty where a buffer keeps it (two
  frames with no runs are equal); their strings are freed either way,
  and freeing allocates nothing.
- Q3 [fact] Is there a `glyph_buffer/tests.rs`? | default: yes | settled
  by doc: no, the inline `mod tests` of `glyph_buffer.rs` and one
  `*_tests.rs` file a topic; the reference and its tests are
  `glyph_buffer/cut_tests.rs`.
- Q4 [fact] Are 3221, 2335 and 2336 done? | default: no | settled by
  doc: all three in `tickets/open/`, so this ticket adds the
  `shuyi-alloc-count` dev-dependency, and 2335 and 2336 add their kinds
  to the reference test.
- Q5 [fact] Where is the finder's 3,686-sprite scene? | default: in a
  bench | settled by doc: in no file of the repository (`grep -rn 3,686`);
  this ticket builds one (3,600 tiles and 86 units standing on them) in
  `crates/ui/tests/fill.rs`.

## Scope

**In:**
- `cut_items` compacts in place, from the first item the hole meets:
  a forward pass moves each item kept, or a cut item's only piece, down,
  and drops those cut into none; from the first item cut into more
  pieces on, a cut item moves down whole and its pieces past the first
  are counted. A backward pass, from the end to that item only, grows
  the list by that count and writes each cut item's pieces (Q1).
- `subtract` returns `([Rect; 4], u8)`; `copy.rs` and `draw.rs` callers
  follow.
- A fill covering the whole buffer clears `items`, keeping its capacity,
  and drops the runs (Q2).
- Item order, text runs' cut flags and the overhang rule unchanged.

**Out (do not do):**
- Sorting keyed items: 4120.
- Making `Item` smaller: 4122.
- Cloning the frame: 4119.

## Implementation steps

1. `glyph_buffer.rs`: before the change, copy today's `cut_items` into
   `glyph_buffer/cut_tests.rs` as `cut_items_reference` (test-only, Q3).
2. `subtract(r, hole) -> ([Rect; 4], u8)`; update the callers in
   `glyph_buffer/copy.rs` and `frame/draw.rs`.
3. `cut_items`: find the first item meeting `rect`; from there, a read
   index and a write index; an item kept, or a cut item's only piece, is
   moved to the write slot; from the first item cut into more pieces on,
   a cut item is moved whole and the pieces past its first are counted;
   then the list grows by that count, and from the back down to that
   item each cut item is replaced by its pieces (`cut_parts`). Each item
   left is at least one piece, so none is written over unread (Q1).
4. `fill_rect`: when `rect` contains `self.bounds()`, `items.clear()` and
   the runs `None` (Q2), then fill the cells.

## Acceptance criteria

- [x] **Guard:** a property test against `cut_items_reference` (random
      items of every kind, holes, overhangs and text runs): identical
      `items()` and `texts()` after each fill.
- [x] **Guard:** a `shuyi-alloc-count` test: a whole-buffer clear and a
      fill over 1,000 items, after one warm-up fill, allocate nothing.
- [x] Every existing snapshot of `shuyi-ui` and the examples is unchanged.
- [x] Lines: the completion notes count the lines of `cut_items` and
      `subtract` before and after.
- [x] The cost of one fill meeting items, and of a steady frame of the
      3,686-sprite scene, before and after, is in the completion notes
      (a timed test loop, median of 100).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: the reference comparison; fixed cases for a hole inside one
  sprite (four pieces), a hole meeting a text run's edge, and an
  overhanging sprite.
- Unit: `subtract` over the existing `subtract_cases`.
- Alloc-count: as the guard says.

## Completion notes

`fill_rect` no longer builds a new item list, nor a `Vec` for each
sprite on the hole's edge:

- `subtract` returns `([Rect; 4], u8)`; `copy.rs` and `draw.rs` follow.
- `cut_items` cuts in place, in two passes (Q1): forward from the first
  item the hole meets, items kept and a cut item's only piece move down
  and items cut into nothing are dropped; from the first item cut into
  several pieces on, a cut item moves down whole and its extra pieces are
  counted, and a backward pass from the end to that item grows the list
  by that count and writes each cut item's pieces (`cut_parts`, the
  pieces of one item, at most 16, in an array). Each item left is at
  least one piece, so the backward pass never writes over an item not
  yet read. The tails are recomputed after the cut.
- A fill covering the whole buffer clears the items (keeping their
  capacity) and drops the runs, with no cut (Q2).
- `glyph_buffer/cut_tests.rs` keeps the cut before 4118 as
  `cut_items_reference` (with the old `subtract`): a property test of
  random rectangles, sprites (keyed, in either layer, standing on a
  base), painted pictures, gizmos and text runs (outlined or not), then
  1 to 5 fills (some over the whole buffer) with more drawn between,
  checks the same `items()`, `texts()` and tails after each fill. Fixed
  cases: a hole inside one sprite (four pieces, in its place), a hole on
  a text run's edge, an overhanging sprite, and a whole-buffer fill that
  leaves a buffer equal to a new one; and, on a test-only count of the
  items the backward pass rewrites, a fill that splits nothing into
  several pieces rewrites none, and one that splits the last item
  rewrites only it (CI's mutants found the shortcut for a single piece
  untested). Broken on purpose, the tests fail
  (the merge skipped, the pieces reversed, a single piece left uncut).
- `crates/ui/tests/fill.rs`, a test program of its own on
  `shuyi-alloc-count`'s global counter (new dev-dependency of
  `shuyi-ui`, with `global`): after one warm frame, a fill of a menu
  over 1,000 sprites half a cell off the grid (cut in two or four on its
  edges) and a whole-buffer clear allocate nothing. With a clone put
  into the fill, it fails (1 allocation).

**Deviations.** No scratch `Vec` on the buffer (Q1): `GlyphBuffer` is
224 bytes with no padding, and any field, even an `Option<Box<_>>` of 8
bytes, makes `shuyi-platform`'s `Presented` fail clippy's
`large_enum_variant`; the two passes need no storage at all. The runs go
to `None` on a whole clear instead of being cleared in their box (Q2).
The reference test file is `cut_tests.rs` (Q3).

**Lines.** `cut_items`: 60 before, 85 after, with `cut_parts` (16) new;
`subtract`: 17 before, 23 after.

**Timing** (Windows, 24 cores, optimised build, other sessions building
beside it; a scene of 3,600 tiles and 86 units standing on them,
3,686 sprites, on a 100 × 36-cell buffer; a fill is one 30-cell menu
row; a steady frame is a whole-buffer clear, the scene drawn, and 14
menu rows filled; medians of 100):

| | before (`main`) | after |
| --- | --- | --- |
| one fill meeting items (`tests/fill.rs` `timing`) | 49–51 µs | 50–52 µs |
| steady frame (`tests/fill.rs` `timing`) | 701–733 µs | 453–534 µs |
| one fill, paired in one process (`cut_tests::timing_tests::paired_timing`) | 188–209 µs | 64–70 µs |
| a frame's fills, paired in one process | 3.0–3.5 ms | 596–603 µs |

The before column of `tests/fill.rs` is `main`'s three files swapped in
and the same test run, three times each, bracketed by runs of the new
code. The paired test times the reference cut and the new one back to
back on fresh copies, so its reference pays for a fresh 590 KB list each
fill; the steady frame is the figure a game sees. A single fill costs
the same: both still move every item after the first one met (4122 has
the note).

No break: `subtract` and `cut_items` are crate-private.
No behaviour change: items, their order, the runs and their cut flags are
the reference's after every fill (the property test). The game calls
`fill_rect` the same way (`gh search code --repo
ibasho-corp/visions-of-shuyi 'fill_rect'`: screens' clears and panels).
Book: none, no public item or behaviour changed.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move.

Checks: `cargo xtask gates --fast`, `cargo xtask check-no-std` (CI
found the timing test's `std::` paths first: it is in
`cut_tests/timing_tests.rs`, a file under `#![cfg(feature = "std")]`), `cargo clippy -p shuyi-ui -p
shuyi-platform --all-targets --all-features -D warnings`, `cargo test -p
shuyi-ui` (and `--test fill`), `cargo test -p shuyi-platform`, and
`cargo test -p hello-grid -p snake -p trails` (their snapshots
unchanged). `cargo test -p shuyi-ui --no-default-features --lib` does
not build on `main` either (`sort_tests.rs`, `raster/card/tests.rs`, …
use `Vec` and `rebuilds` without `std`); no gate runs it, and this
change adds nothing to it.

Coordinated: told 4232, 4223, 4119, 4120, 4227, 4010, 4121 and 4228
(`[shuyi-intent]`, as `tickets peers` listed them).
Coordinated: 4119 (#1055 lands first; 4118 adds no field to
`GlyphBuffer`, so its hand-written `Clone` needs nothing, and 4118 keeps
4119's one `shuyi-alloc-count` dev-dependency line, its comment naming
`tests/fill.rs` too)
Coordinated: 4120 (whichever of #1057 and #1059 lands second merges;
`self.seal();` stays first in `cut_items`, whose in-place cut recomputes
the tails with `Tails::of`, and the whole-buffer clear sets
`Tails::default()`)
Coordinated: 4121 (no overlap: #1056 leaves `glyph_buffer.rs` and the
sprites `add_text_in` adds as they are)

Follow-ups: none

---
id: "4122"
title: "Shrink Item from 160 bytes by moving rare fields out of line"
type: research
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4118", "4119"]
nick_input: none
completed:
---

# 4122 — Shrink Item from 160 bytes by moving rare fields out of line

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`Sprite` (`crates/ui/src/frame/glyph_buffer.rs:350-395`) carries an
`ImageId` (a `&'static str`, two words), three rectangles, an
`Option<PxRect>` base, an `Option<SliceBand>` band, an
`Option<TextRunId>` and a `SortKey`. The finder measured
`size_of::<Item>()` at 160 bytes, so every item copy, insert, clone and
compare moves 160 bytes.

The gain (1.6-1.9x on item-bound operations) is unmeasured, and the
change breaks the game well beyond a `Breaking:` line: the game builds
`Sprite { ... }` literals in at least 8 files (`gh search code --repo
ibasho-corp/visions-of-shuyi 'Sprite {'`: screens/title, game_over,
portrait, debug, map_sprite_import and the tileset tools). So it is
research: measure after the in-place cut (4118) and `clone_from` (4119),
which remove most item copying, and decide then.

**From 4118 (done):** the cut no longer allocates, but it still moves
every item after the first one a fill meets, once forward and, when a
sprite splits, once back: a fill of one menu row over the 3,686-sprite
scene moves about 3,200 items. The scene and its timing loops are
`crates/ui/tests/fill.rs`' `timing` (a whole steady frame) and
`cut_tests::timing_tests::paired_timing` in `crates/ui/src/frame/glyph_buffer/` (the
fills alone, against the cut before 4118), both run by hand on an
optimised build.

**Either order with 4158** (a later screen covers an earlier one): if 4158
is done, the frame knows which screen an item came from: keep that out of
`Item`'s size. If not, 4158 keeps to the size reached here.

**The cut also scans.** `cut_items`
(`crates/ui/src/frame/glyph_buffer.rs:1432-1453`) looks through the item
list for the first item a fill meets. A fill that meets none walks the
whole list, also when an earlier fill already cut everything there.
`panel` fills its rectangle (`frame/draw.rs:349`), `panel_border` with a
picture frame fills four strips inside it (`draw.rs:408-411`), and a menu
fills each row inside it (`widgets/menu/glyph.rs:159`). The audit
estimates these scans at 0.15 to 0.35 ms a frame on the 3,686-sprite
scene, and much less on a real map (not measured).

Amended 2026-12-22 (audit): the measurement covers the scans that meet
nothing, beside the item moves.

## Nick input

None.

## Scope

**In:**
- After 4118 and 4119, measure item-bound frame costs (the 3,686-sprite
  scene and Hello, Grid) and the share of time in item moves.
- Measure too the share of a frame spent in `cut_items`' scans that meet
  nothing, on the 3,686-sprite scene and on a map of about 600 sprites. If
  it is over the same 15% threshold, write a follow-up ticket that
  remembers the last rectangle cut and skips a fill inside it. Write two
  limits into it: a picture frame's border sprites land inside that
  rectangle, so it must shrink to the inside cells; and an item whose
  `base` meets it must clear it, not only one whose visible pixels do.
- If still material (the notes say what threshold, decided before
  measuring: over 15% of a frame's time in item moves), design the cut:
  `band` and `base` to side tables keyed by item index, `ImageId`
  interned as `u32` keeping `path()`, `Sprite` given accessors and a
  builder.
- An ADR (`write-adr`) with the measurements and the choice, and the
  game's migration if the cut goes ahead (with the game's pin bump).

**Out (do not do):**
- Implementing the cut in this ticket: a follow-up ticket, written with
  its size, if the ADR says go.

## Implementation steps

1. Measure: `size_of` of `Item` and each variant; a profile of the two
   scenes with 4118 and 4119 in; the share of a frame in `cut_items`' scans
   that meet nothing, on the 3,686-sprite scene and on a map of about 600
   sprites.
2. Prototype the cut on a branch (not merged) and measure it.
3. The ADR; the follow-up ticket if go.

## Acceptance criteria

- [ ] The ADR gives `size_of::<Item>()` before and in the prototype, and
      the scenes' frame times with and without the prototype.
- [ ] The notes give the scans' share of a frame on both maps, and name the
      follow-up ticket if it is over the threshold.
- [ ] **Guard:** if the cut goes ahead, the follow-up ticket's criteria
      include `const _: () = assert!(size_of::<Item>() <= 96);` beside
      `Item`; if not, a `const` assert at today's size (160) is added
      here, so an `Item` never grows unnoticed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The `const` size assertion.

## Completion notes

*(Filled in by the session that completes the ticket.)*

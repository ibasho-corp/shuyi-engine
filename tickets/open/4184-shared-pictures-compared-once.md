---
id: "4184"
title: A picture or a scene many sprites share is compared, hashed and copied once a call, not once a sprite
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4184 — A picture or a scene many sprites share is compared, hashed and copied once a call, not once a sprite

## Context

Found by the audit of 2026-12-22, by four finders independently, by
reading. Nothing was timed.

An atlas sprite is a `PaintedSprite` that names its whole page
(`frame::atlas::sprite`, ADR-0157). A page has up to 4096 pixels a side; a
1024 × 1024 one is 4 MiB. The code around painted pictures was written
for one item a picture, so work the size of a page runs once per
**item**:

- `GlyphBuffer::absorb_pictures` (`crates/ui/src/frame/glyph_buffer.rs:1415`)
  loops over the other buffer's items and calls `PaintedTable::absorb` for
  each painted one. `absorb` runs `same_look` (`painted.rs:400`), a full
  compare of the pixels, which is slowest when they are equal: the normal
  case. It runs on every `set_backdrop`, `blit` and frame of a fade's first
  half.
- `painted_line` (`frame/snapshot.rs:430-441`) hashes the whole picture
  for each item, so each frame text an agent reads pays it.
- `render_changed` (`frame/onebit.rs:516-532`, the Playdate's painter)
  compares the old and the new picture once per painted item.

Three more places do work that isn't needed at all:

- `show_frame_of` (`glyph_buffer/veil.rs:137-141`) takes this buffer's
  table out, then `clone_from`s the old frame, which allocates and copies
  every picture of it, and then drops them.
- `Backdrop::fade` (`glyph_buffer/backdrop.rs:88`) clones the scene with
  its pictures. Painters read only the top buffer's table.
- `Backdrop` derives `PartialEq` with `scene: Rc<GlyphBuffer>` first.
  `GlyphBuffer` isn't `Eq`, so `Rc`'s pointer shortcut doesn't apply: two
  frames that share one scene are compared cell by cell and item by item.
  The Playdate's display does it for each frame
  (`crates/playdate/src/display.rs:252`), the headless platform for each
  presented frame (`crates/platform/src/headless.rs:112`), and since 3345
  `App` does it on every frame of every game that may rest
  (`crates/platform/src/app/rest.rs`).

**The size of it, by arithmetic.** 200 sprites of one 4 MiB page in a
backdrop's scene compare 800 MiB a frame; after this ticket, 4 MiB. How
many milliseconds that is depends on the cache, so step 1 measures it.

**Who reaches it.** No example, template or engine skin places many atlas
sprites today: only tests, the docs and the render card call
`atlas::sprite`. The book and the `shuyi-screen` skill recommend atlas
sprites for units, so a game that follows them does, and so do sprites
imported by 1123. Say so in the notes; don't claim a gain for a game that
paints one item a picture.

## Nick input

None.

## Scope

**In:**
- Each distinct picture is compared at most once per `absorb_pictures`
  and once per `render_changed`, and hashed once per snapshot.
- No copy of pictures that are dropped (`show_frame_of`) or never read
  (`Backdrop::fade`).
- `Backdrop`'s equality by hand: the cheap fields first (scale, clip,
  console, origin), then `Rc::ptr_eq(a, b) || a == b`. The answer is the
  same: `Backdrop::new` makes the origin finite, so a scene equals itself.
- Every picture, snapshot and hash stays byte for byte the same, and no
  public signature changes.

**Out (do not do):**
- A content stamp, or pixels behind a shared pointer, so that the one
  compare left goes too. A stamp needs a global atomic, which ADR-0078
  rejected for revisions, and shared pixels touch `Send` and 4119's
  allocation guard. If step 1 shows that one compare a page still costs
  over 0.5 ms a frame on a 2048 × 2048 page, write a follow-up ticket with
  the number.
- The raster's RGBA copy of a page for each sprite (4186 does it: it reads
  the page in place, so no copy is left to share).
- What a fade does to the new screen's pictures (4183).
- How often and how much of a picture is uploaded (4620).
- The size of an `Item` (4122).

**From 4183 (done):** `show_frame_of` no longer calls `absorb_pictures`.
For each painted item of the old frame, and of its backdrop's scene, it
calls `HeldPictures::show` (`crates/ui/src/frame/painted/held.rs`), which
compares the pictures, swaps the old one in only where it differs, and
clones it once a look. Keep that, and call it once a picture. `keep_old`
(`frame/transition.rs`) notes the pictures a wipe brings once each
already.

## Implementation steps

1. Measure first, on an optimised build, by hand: `set_backdrop`,
   `to_snapshot` and a fade's first half, for 1 and for 200 sprites of one
   1024 × 1024 RGBA page. Put the table in the completion notes. If 200
   sprites cost less than 1 ms more than 1 sprite in all three, do only the
   `Backdrop` steps (4 and 5) and say so.
2. `absorb_pictures`: walk `other.pictures` (a few) and absorb those that
   some item shows (`items.iter().any(..)`). It allocates nothing, which
   3221's pins need. `copy_cells_from` (`copy.rs:108`) already absorbs only
   what the buffer lacks: leave it.
3. `to_snapshot`: one `BTreeMap<PaintedId, u64>` of fingerprints for the
   call, handed down to the backdrop scene's `snapshot_with`.
4. `render_changed`: work out once which pictures differ between the two
   tables, and only if the frame or its scene has a painted item. Compare
   the backdrops first and look at the scene's items only when they are
   equal (`old.backdrop() != new.backdrop() || repainted(..)`): today
   `scene_repainted` walks them even when the pan already decided it.
5. `Backdrop`'s `PartialEq`, as in Scope.
6. A copy of a frame without its pictures, for `show_frame_of` and
   `Backdrop::fade`. Destructure the struct, so a field added later can't
   be missed.

## Acceptance criteria

- [ ] A test-only count of whole-picture compares and hashes is the same
      for 200 sprites on one page as for 1 sprite, for `set_backdrop`,
      `blit`, a fade, the snapshot and `render_changed`. (The check that keeps the gain.)
- [ ] A test-only count of deep scene compares is 0 for two backdrops that
      share a scene and for a moved origin, and 1 for two equal scenes
      built apart.
- [ ] A fade's first half copies no picture that both frames hold alike.
- [ ] The notes have step 1's table before and after.
- [ ] No snapshot, raster picture or hash changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the counts above; two pictures in one scene, one of them shown by
  no item; a picture missing from the table still draws magenta.
- Property: `Backdrop`'s equality gives the derived answer for random
  scenes, clips, origins and scales; `render_changed` equals a full
  `render` for random painted frames (extend
  `crates/ui/src/frame/onebit/painted_tests.rs`).

## Completion notes

*(Filled in by the session that completes the ticket.)*

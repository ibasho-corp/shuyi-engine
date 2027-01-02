---
id: "4620"
title: Uploading a painted picture costs what changed in it, not the whole picture and a copy of it
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["4183"]
nick_input: none
completed: 2027-01-02
---

# 4620 — Uploading a painted picture costs what changed in it, not the whole picture and a copy of it

## Context

Found by the audit of 2026-12-22, by four finders independently, by
reading. Nothing was timed.

`PaintedTextures::texture` (`crates/app/src/painted.rs:49-88`) uploads a
painted picture (ADR-0078) again in any frame whose revision moved. What
that costs today:

- **A copy for nothing.** `Painted::rgba_into`
  (`crates/ui/src/frame/painted.rs:367`) copies an RGBA picture whole into
  a scratch list, only to hand macroquad a slice. `pixels()` is already
  that slice.
- **A slow expansion.** For an indexed or a one-bit picture it calls
  `rgba_at` for each pixel: a multiplication, a `match` on the kind, two
  bounds checks and a push of 4 bytes, into a list it never reserves. A
  software renderer's screen (the planned DOOM demo, 2780) pays it every
  frame.
- **The whole page for one sprite.** `frame::atlas::insert`
  (`crates/ui/src/frame/atlas.rs:64`) writes only the new sprite's rows,
  but through `pixels_mut`, so the whole page is uploaded. A 16 × 16 icon
  is 1 KiB; its 2048 × 2048 page is 16 MiB.
- **The whole page again after one frame away.** `end_frame` drops the
  texture of a picture not drawn in the frame (ADR-0078 §7), although the
  frame's table keeps the picture. A page whose only sprite in view blinks
  is made again at each blink.

macroquad 0.4.16 has `Texture2D::update_part` (`src/texture.rs:781`),
which nothing here uses.

**Who reaches it.** Outside tests, docs and the render card, only the
toy's plasma paints a picture, and nothing calls `atlas::insert`. So
today's gain is small, and the ticket starts by measuring. It matters for
a game that adds avatars or icons while it runs, and for 2780.

## Nick input

None.

## Scope

**In:**
- An RGBA picture uploaded from its own pixels; the other kinds expanded
  through a table.
- A named rectangle written and uploaded alone, for RGBA pictures.
- A texture kept for 60 frames after it was last drawn, while the frame's
  table still has its picture. *Tunable*, a constant, no setting. This
  amends ADR-0078 §7.
- New public methods of `Painted`: `rgba_bytes` and `write_rect`.
  Additive, no break.

**Out (do not do):**
- Comparing or hashing pictures less often (4184).
- Uploading indexed pictures as indices, with the palette in a shader.
- Freeing the images' textures (ADR-0128 §7 keeps them for the run).
- Packing a game's own images into pages: ADR-0136 §2 chose one texture an
  image.
- A partial upload for indexed and one-bit pictures.

**Either order with 3341:** if 3341 is done, its `upload_bytes` counts the
rectangle uploaded, not width × height × 4; its `painted` frame doesn't
change. If not, nothing to do (3341 counts what is handed to the upload).

**Either order with 3229:** if 3229 is done, `forget_all` also makes the
next upload of each picture a whole one. If not, nothing to do (3229
clears the entries, and a picture with no entry is uploaded whole).

**From 4185 (done):** `Uploaded` has the frame number step 6 needs: `drawn`,
the frame it was last drawn in. No painted texture is remembered outside
the map, so dropping an entry is enough.

## Implementation steps

1. **Measure**, on an optimised build, by hand: `rgba_into` for a
   320 × 200 and a 1024 × 1024 indexed picture and for a 2048 × 2048 RGBA
   one, and the frame in which `atlas::insert` writes a 16 × 16 sprite to a
   2048 × 2048 page in a window (`paint_us` in the perf record). If that
   frame costs under 2 ms more than its neighbours, leave out steps 4 and
   5 (the rectangle), say so in the notes, and land the rest.
2. **Lend, don't copy.** Add `Painted::rgba_bytes<'a>(&'a self, scratch:
   &'a mut Vec<u8>) -> &'a [u8]`: the pixels themselves for RGBA, the
   scratch list filled by `rgba_into` otherwise. `PaintedTextures` uses it.
   `rgba_into` stays: `raster::of_painted` owns its picture, and 4152 names
   it as a material's input.
3. **Expand through a table.** `rgba_into` reserves width × height × 4.
   For `Indexed` it builds a `[[u8; 4]; 256]` from the palette once a call.
   For `OneBit` it expands a byte at a time, row by row, with the mask, and
   without the unused bits at a row's end.
4. **`Painted::write_rect(rect, rgba)`** for an RGBA picture: copies the
   rows, moves the revision, and joins `rect` to a private record of what
   was written since a revision. `pixels_mut`, `palette_mut` and
   `mask_mut` mark the whole picture. So does each path that replaces the
   pixels or sets the revision: `clone`, `clone_from`, and the table's
   `put` and `absorb`. The record takes no part in equality, `Debug`, the
   fingerprint or a snapshot. `atlas::insert` uses it.
5. **Upload the rectangle.** When the size is the same and the uploaded
   revision is not older than the one the record starts at, copy its rows
   tightly packed and call a new `update_part` closure. In every other case
   upload the whole picture. `update_part` takes a macroquad `Image` that
   owns its bytes: move the scratch list into one and back.
6. **Keep an undrawn texture.** `end_frame` takes the frame's
   `PaintedTable`. It drops a texture whose picture left the table, or
   that wasn't drawn for 60 frames. Keep the frame number in `Uploaded`.
   4183's floor under revisions is what makes this safe: a picture removed
   and put in again never has the old revision.
7. Amend ADR-0078 §7, and the module docs of `painted.rs` in both crates.

## Acceptance criteria

- [x] `rgba_into` equals `rgba_at` pixel by pixel for every kind, size
      and mask.
- [x] An RGBA picture's upload is handed the picture's own slice (same
      address in a test).
- [x] After `atlas::insert` of a 16 × 16 sprite, the bytes handed to the
      upload are 1,024. Two inserts between frames upload their union. A
      revision the uploader missed uploads whole.
- [x] A picture hidden for a frame and shown again is not uploaded; one
      out of the table is dropped at the end of that frame; one hidden for
      61 frames is made again.
- [x] The notes have step 1's numbers, and the same measured after.
- [x] The render card matches the raster in the `render` and `web-render`
      jobs (run in a window here, 15 of 15 captures; the jobs are CI's).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: after any sequence of `write_rect`, `pixels_mut`, clones,
  removes, inserts and frames with and without the picture, the fake
  texture's bytes equal the picture's.
- Property: `rgba_into` against `rgba_at`.
- Unit: the counts above, over the fake texture of
  `crates/app/src/painted.rs`. Its test
  `a_new_size_is_made_again_and_a_picture_not_drawn_is_dropped` changes
  with ADR-0078 §7.

## Completion notes

**What was done.**
- `Painted::rgba_bytes` lends an RGBA picture's own pixels, and
  `rgba_into` expands the other kinds through a table of the palette, or a
  byte of bits at a time.
- `Painted::write_rect` writes a rectangle of an RGBA picture;
  `atlas::insert` uses it. The picture remembers its last writes
  (`crates/ui/src/frame/painted/written.rs`), and `PaintedTextures` uploads
  only what was written since the texture's revision.
- A texture stays for 60 undrawn frames while the table has its picture.
- ADR-0078 §2, §4 and §7, `docs/platform-backends.md`, the book and the
  `shuyi-screen` skill say so.
- The render card has a `card-part` capture: a rectangle written after the
  card was drawn, compared with the raster's picture in the window and, in
  CI, in the browser.

**Measured** with a scratch program on a release build without LTO, in a
window on Nick's machine while other builds ran: only the ratio of before
and after is good. The two were run in turn, three times each; each cell is
the range of the runs' medians, in µs.

| What | Before | After |
| --- | --- | --- |
| `rgba_into`, 320 × 200 indexed | 122–132 | 12–15 |
| `rgba_into`, 1024 × 1024 indexed | 2,003–2,240 | 208–215 |
| `rgba_into`, 400 × 240 one-bit with a mask | 208–225 | 62–67 |
| `rgba_into`, 2048 × 2048 RGBA (the upload no longer calls it) | 1,573–1,634 | 1,484–1,620 |
| The frame that inserts a 16 × 16 sprite on a 2048 × 2048 page | 2,714–2,852 | 95–102 |
| The frame that shows that page again after one without it | 2,852–3,022 | 27–30 |
| The frame that changes a 320 × 200 indexed picture | 229–251 | 124–131 |
| Their neighbours, which change nothing | 26–31 | 26–30 |

Before the change was written, the inserting frame cost about 3 ms more
than its neighbours (2,966–3,105 against 32), past step 1's 2 ms, so steps
4 and 5 were done. What is uploaded, counted in a test: 1,024 bytes for the
sprite; its page is 16 MiB.

**Who gains today:** a game that inserts sprites while it runs, blinks an
atlas's only sprite, or paints an indexed or one-bit picture often. The
engine's own screens do none of these but the toy's plasma.

**Deviations.**
- A third new public method, `Painted::written_since`: the record lives in
  `shuyi-ui` and the uploader in `shuyi-app`, which has to ask.
- The record keeps the last 8 rectangles with their revisions, not one
  union since a revision. Nothing tells the picture that it was uploaded,
  so one union would grow with every insert until it was the page.
- `write_rect` answers whether it wrote; what doesn't fit writes nothing.
- `PaintedTextures` drops every texture when it draws a buffer of another
  size or glyph scale. Such a buffer's table counts revisions anew (4660),
  and a rectangle written since one of them would have been uploaded over
  the old table's pixels.

**Size:** about 1,010 counted lines, most of them tests. It would split
after step 3 and before step 6; each part edits the same function.

Behaviour: shuyi-app: a painted picture's texture stays on the graphics card for 60 frames after it was last drawn, while the frame's table has the picture; it went with the first frame that didn't draw it
Book: `frame-and-skins.md` says an inserted sprite's own pixels are sent, and names `write_rect`
Skills: `shuyi-screen` names `write_rect`
Coordinated: no peers told (the conductor's instruction)
Follow-ups: none

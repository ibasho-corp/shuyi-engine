---
id: "4183"
title: A painted picture keeps the pixels its screen painted, through a fade and when it is removed and put in again
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2027-01-02
---

# 4183 — A painted picture keeps the pixels its screen painted, through a fade and when it is removed and put in again

## Context

Found by the audit of 2026-12-22, by reading the code. Neither case was
run in a window. A skin's painted pictures (ADR-0078, 2399) live in the
`PaintedTable` of `Game`'s one long-lived `GlyphBuffer`. In two cases
the player sees a picture's old pixels.

**1. A fade overwrites the new screen's picture for good.**

- In a fade's first half `compose` calls `to.show_frame_of(from)`
  (`crates/ui/src/frame/transition.rs:238-240`). `to` is `Game`'s own
  buffer (`crates/ui/src/game.rs:1297`).
- `show_frame_of` (`crates/ui/src/frame/glyph_buffer/veil.rs:136`) keeps
  `to`'s table, then calls `absorb_pictures(from)`. `PaintedTable::absorb`
  (`crates/ui/src/frame/painted.rs:651`) copies the old frame's pixels
  over a picture of the same id that differs.
- The next frame's `stack.draw` starts from that table. A skin writes a
  picture only in a frame that changes it (ADR-0078 §2), so the new
  pixels are lost, not just hidden.

It takes three things together: the old frame shows an item of that
picture, the new screen writes other pixels to it during the fade's first
half, and it doesn't write them again later. Example: both screens show
the atlas page `hud#0`, and the new one calls `atlas::insert(..,
"avatar", ..)` during a 400 ms fade. `atlas::show` fills only pages that
are missing, so the avatar's rectangle stays blank after the fade. A
picture repainted every frame recovers by itself. One made with
`tagged_or_insert_with` (ADR-0247) gets its old tag back, so it is made
again on each frame of the first half (about 12 at 60 frames a second).

Wipes and dissolves don't do this: `copy_cells_from` never replaces a
picture the buffer holds (`glyph_buffer/copy.rs:106-115`). Under reduced
motion they play as fades, so they reach the bug too. The test
`the_new_frame_keeps_its_widths_and_pictures`
(`frame/transition/tests.rs:100`) uses only an id the old frame lacks.

**2. A revision comes back.** ADR-0078 §2 promises that "an id's revision
never comes back while its table lives". `PaintedTable::remove`
(`painted.rs:609`) forgets the revision, and a vacant insert starts at the
new picture's own. `PaintedTextures::texture`
(`crates/app/src/painted.rs:58`) uploads only when the revision or the
size differs. So a skin that, in one draw, removes a 64 × 64 `MINIMAP`
painted once, puts in a new one of that size and paints it once has
revision 1 again: the window keeps the old level's map. The raster and
the snapshots read the pixels, so no headless test sees it. It takes the
same size, the same count of writes and no frame without the picture in
between. No engine code does it today. The test
`a_picture_put_in_again_at_the_same_revision_is_still_copied`
(`glyph_buffer/clone_tests.rs:170`) shows that two revisions meet; 4119
fixed the frame's copy for it, not the upload.

## Nick input

None.

## Scope

**In:**
- **The fade puts the pictures back.** `Game` keeps the pictures a fade's
  first half replaces, and gives them back before the screens draw again.
  The old frame keeps its old look.
- **A floor under revisions.** `PaintedTable` has a private `floor: u32`:
  `remove` raises it past the removed picture's revision, and every
  vacant insert starts at the floor or at the picture's own revision, the
  larger. It is 0 until something is removed, so no snapshot's `rN`
  changes.
- ADR-0078 §2 and §3 say both, and `compose`'s doc says what it does to
  `to`'s pictures.
- A `Behaviour:` line for `shuyi-ui`.

**Out (do not do):**
- Letting `to`'s picture win, as a wipe does. It is smaller, but a game
  whose screens share one full-screen picture would show the new screen
  at once under a fade-out's veil.
- Comparing a picture once a call instead of once a sprite (4184).
- Keeping an undrawn picture's texture (4620 needs the floor for it).
- The shake, the flash and the steps during a look (4155).

**Either order with 4184:** if 4184 is done, `show_frame_of` copies the
old frame without its pictures and visits each picture once: keep that,
and hold back only the pictures that differ. If not, nothing to do (4184
keeps what this ticket holds back).

**Estimated size:** about 450 lines (code 150, tests 250, docs 50).

## Implementation steps

1. Write the failing tests first: a fade with one picture id in both
   frames, and remove then insert through each entry point.
2. In `painted.rs`, give the free function `put` the floor, and route all
   five vacant inserts through it: `insert`, `update`,
   `tagged_or_insert_with`, `get_or_insert_with` (now `or_insert_with`)
   and `absorb` (now a direct insert). `clone` and `clone_from` copy the
   floor. Write `PartialEq` by hand and leave the floor out, or two tables
   that look the same would differ; keep it out of `Debug` too.
3. In `veil.rs`, `show_frame_of` takes a `&mut HeldPictures`
   (`pub(crate)`): for each picture it is about to replace, the id, the
   screen's own `Painted`, and the revision the old one is shown at. Add a
   crate-private `compose_holding` with that argument for `Game`; the
   public `compose` keeps its signature and calls it with a list it drops.
4. `Game::redraw` gives the held pictures back first of all, before
   `start_look` and `stack.draw`. Each comes back at a revision past the
   one shown. If the table's revision is no longer the one shown, a
   module drew into the picture after the look (`Hook::DrawOver`,
   `game.rs:1242`): keep the module's.
5. Show the old picture at one revision for the whole look, so the window
   uploads it once and not on every frame of the first half. That
   revision always names the same pixels, and the screen's own is always
   past it.
6. Rewrite the setup of `clone_tests.rs:170` so it reaches two equal
   revisions another way (two tables of their own).
7. Update ADR-0078 and the docs of `compose` and `show_frame_of`.

## Acceptance criteria

- [x] After a fade ends, `buffer.pictures()` shows the same pixels and
      tags as in a game that played no look.
- [x] With `atlas::insert` in a fade's first half, the sprite shows after
      the fade.
- [x] In the first half the frame still shows the old frame's pixels.
- [x] A tagged picture is made once over a fade, not once a frame.
- [x] `PaintedTextures` uploads a replaced picture at most twice over a
      whole fade: the old one, then the new one.
- [x] A picture removed and put in again through each of the five inserts
      has a revision past the removed one's, and `PaintedTextures` uploads
      it a second time.
- [x] No existing snapshot changes.
- [x] Guard (`AGENTS.md` rule 14): the property test over looks below, and
      the test over every insert.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: over any look, progress steps and pictures of the same id
  that differ, the table after the look equals the one without a look.
- Unit: the floor through each insert, `clone` and `clone_from`; equality
  ignores it; a module's write after `compose` is kept.
- Unit, in `crates/app/src/painted.rs`: the upload counts above, over the
  fake texture.
- Scenario, through the headless harness: `atlas::insert` during a fade,
  and the same with reduced motion and a wipe.

## Completion notes

**What was done.**
- `PaintedTable` has a floor under its revisions, and every way in over no
  picture (`insert`, `update`, `tagged_or_insert_with`,
  `get_or_insert_with`, `absorb`) goes through `put`, which keeps to it.
- `HeldPictures` (`crates/ui/src/frame/painted/held.rs`) holds the
  screens' own pictures while a look shows the old frame's. It lives in
  `Game`'s playing look, so it ends with it. `Game::redraw` gives them
  back first of all; `compose_holding` fills it, and the public `compose`
  keeps its signature and drops them.
- ADR-0078 §2 and §3, and the docs of `compose`, `show_frame_of`,
  `remove` and `insert`, say so.

**Deviations.**
- A picture the old frame shows and the screens have taken out is lent
  too, and goes again when the pictures are given back, in a fade, a wipe
  and a dissolve. Without it the table after a look differed from one
  without, and the screens' `get_or_insert_with` would find the old
  pixels: the same problem by another way in.
- A picture of the same look keeps its own tag in a fade's first half
  (the old frame's replaced it).
- A fade's first half shows the pictures of the old frame's backdrop too.
  It showed the new screen's under the old backdrop.
- `PaintedTable` is boxed inside, and `None` while it was never given a
  picture. The floor made `GlyphBuffer` 8 bytes bigger, past clippy's
  `large_enum_variant` for `shuyi_platform`'s `Presented`; boxed, a frame
  is smaller than it was. Its `Debug` text is now `PaintedTable {id:
  picture, ..}` without the field's name.
- The platform's test of a picture put in again at the same revision
  reaches that revision by assigning through `get_mut`, as taking it out
  no longer does.

**Tested.** The property over any look and the one over a window's
textures passed 6,000 cases each, and fail with the giving back or the
floor taken out. The window's uploads were counted over the fake
texture; no game was run in a window.

Guard: `after_any_look_the_pictures_are_those_of_no_look` and `a_window_never_shows_a_pictures_old_pixels` (any looks, changes and module drawing over them), and `a_picture_put_in_after_one_was_taken_out_has_a_revision_past_it` over every way in
Behaviour: shuyi-ui: a painted picture a screen writes, puts in or takes out while a fade's first half plays is there after the fade; the old frame's picture no longer replaces it, and one made by its tag is made once, not once a frame
Behaviour: shuyi-ui: a painted picture put in a table after another was taken out starts at a revision past that one's, so a snapshot's `rN` of it is higher
Behaviour: shuyi-ui: `frame::transition::compose` leaves a picture both frames paint alike with the new frame's tag, and in a fade's first half takes the pictures of the old frame's backdrop
Book: none, the chapter on painted pictures already says a picture is kept between frames and written only when it changes; this makes it true while a look plays
Skills: none, no schema, template, format or problem code changed
Coordinated: no peers told (the conductor's instruction)
Follow-ups: 4660

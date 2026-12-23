---
id: "4611"
title: "An atlas made again while the game runs is shown whole: its new picture is never drawn with its old map, nor its new map over the old picture"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/frame/atlas.rs", "crates/assets/src/atlas.rs", "crates/ui/src/basic.rs", "crates/app/src/pictures.rs", "crates/app/src/render.rs"]
---

# 4611 — An atlas made again is shown whole

## Context

Found by the audit of 2026-12-22, by reading. An atlas is two things that only
work together: a picture, and a map of where each part is. Two places replace
one and keep the other.

**1. A sprite atlas: new rectangles over the old page.** `atlas::show`
(`crates/ui/src/frame/atlas.rs:54`) puts a page in the frame with
`get_or_insert_with`: "A page already there is kept as it is". A page is named
`<atlas.ron path>#<index>`, so an atlas read again has the same names, and the
table outlives the restart of the game's screens. Under `run --watch` an
artist saves one sprite 4 pixels taller. The game's own part reads the folder
again and packs a new `Atlas`, tallest first, so rectangles move.
`atlas::sprite` gives the new rectangles, and the old page is under them:
units are drawn cut out of their neighbours, until the program is started
again. The raster reads the same table, so `frame-png` shows it too.

It isn't only `--watch`: two levels that build an atlas under one id do the
same in a shipped game. It is the way the book gives for a game with many
sprites, though no template or example uses it yet.

**2. The font: a new picture under the old map.** `remakes`
(`crates/app/src/pictures.rs:30`) asks for the font only when its PNG changed,
and `Renderer::remake` (`crates/app/src/render.rs:215`) then takes `look.font`.
On the short path that is `BasicData::font`, which `reload` never reads again.
A developer adds a character and runs `font-atlas`, which writes the PNG and
the map. The window takes the new PNG with the start's map: every glyph packed
after the new one is drawn as its neighbour. The docs say a new atlas needs a
restart (`docs/formats.md:1620`, ADR-0164 §1), but half of it is applied, and
nothing says so. A game that keeps its atlas in a `Hot` value has the other
half: a changed map alone gives the frame new widths, and the window keeps the
old map.

The headless `App` has no renderer, so its test of a reloaded atlas
(`crates/platform/src/app/tests/reloaded_atlas.rs`) sees none of this.

2242 made a changed picture redraw while the game runs. It treated the font's
PNG as a picture like the others, which is how the second case came in.

## Nick input

None.

## Scope

**In:**
- **Sprite pages know their pixels.** `Page` keeps a `stamp`: an FNV hash, 8
  bytes at a time, of its size and pixels. `AtlasBuilder::build` and the read
  of a baked atlas work it out once. `Atlas::insert` mixes the old stamp with
  the sprite's name, rectangle and pixels, so it never reads a whole page
  again. The stamp isn't serialized and isn't part of `Page`'s equality.
- **`show` puts in a page whose stamp isn't the shown one's**, through
  `tagged_or_insert_with` (ADR-0247), the tag being the page's side and
  stamp. `insert` sets the new tag on the picture it wrote to (`set_tag`:
  `pixels_mut` keeps the old one), so the next `show` copies nothing.
- **The font reloads as one value on the short path.** `BasicData` records the
  files of the font's read, the map and the PNG, and reads it again when
  either changes, as it does the palette. A failed read keeps the old font and
  shows its errors over the frame.
- **The window takes a new font whole or not at all.** When the PNG or the
  map changed, the renderer takes the decoded PNG and `look.font` together.
  While the game's reload of the font has failed, it takes neither. Which of
  the two happens is a function without a window, beside `remakes`.
- `Behaviour:` lines: `atlas::show` replaces a page of the same name whose
  pixels differ; the font atlas reloads under `--watch`.
- ADR-0157 §5, ADR-0164 §1, `show`'s doc, `docs/formats.md`'s *Hot reload* and
  the book's two pages that say a new atlas needs a restart.

**Out (do not do):**
- A new picture beside the ones the game started with: it still needs a
  restart (ADR-0164 §1).
- Uploading less than a page (4620 does it).
- Pages of an atlas that shrank: a page with a higher number stays in the
  table, drawn by nothing.
- A fingerprint in `FontAtlasDef`: `check --baked` compares the source's value
  with the baked one, which never reads the PNG.

## Implementation steps

1. The tests of the sprite atlas, seen failing: show A, then B under one id
   with a taller sprite.
2. The stamp and `show`. Time the hash of a 2048 × 2048 page (16 MiB) in a
   debug and an optimised build, and write both in the notes.
3. `BasicData`'s font: `Reads::font`, `reload`, its doc. Check that the
   context's cell widths follow (`use_look_widths` runs after each reload).
4. The window's rule. `remakes` needs the map's path too: a game on its own
   `GameData` that names none keeps today's rule for the PNG.
5. By hand: run a new game with `--watch`, add a character with `font-atlas`,
   and see it drawn with no restart. Then break `atlas.ron` and see the old
   text stay whole.
6. The docs and the ADRs.

## Acceptance criteria

- [ ] After `show` of A then of B, the raster of B's sprite equals B's image,
      and the page's revision moved by one.
- [ ] `show` twice moves nothing. After `insert`, `show` copies nothing, and
      the picture equals the page.
- [ ] Two atlases built from the same images are equal and have one stamp; a
      baked atlas read back has its source's.
- [ ] For each of: the PNG alone changed, the map alone, both in one look, the
      map one look after the PNG, and a good PNG beside a broken map: the font
      drawn is the whole old pair or the whole new one once the files are at
      rest. **Guard:** this table, over the function without a window.
- [ ] On the short path a new character is drawn after both files are saved,
      by a test in `crates/platform/tests/it/basic_reload.rs` up to the look,
      and by hand in the window.
- [ ] No snapshot or raster test changes but those of `show`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the stamp (a pixel, a size, an insert); `show`; the font's reload,
  good and failed.
- Property: after any sequence of inserts and shows of two atlases under one
  id, the table's pages equal those of the atlas shown last.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*

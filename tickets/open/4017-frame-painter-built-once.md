---
id: "4017"
title: "A session decodes each image its pictures draw once, and tool-time PNG files encode at a fast level"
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

# 4017 — A session decodes each image its pictures draw once, and tool-time PNG files encode at a fast level

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Each picture a tool paints decodes the game's images again.
`frame_png::Painter::new` (`crates/cli/src/frame_png.rs:772`) decodes the
font atlas and every image of the `ImageTable`, drawn or not, and every
session builds one per picture:

- `BasicTools::picture(h, scale)` (`crates/cli/src/basic.rs:346`), a public
  function with no `self`. `BasicTools::session_of` calls it from the
  closure it gives `Headless::with_picture`, and so do the template's own
  `session_of`
  (`templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs:173`),
  the tutorial's steps 9 and 10 and the tic-tac-toe reference. A field on
  `BasicTools` would reach none of the last three.
- Hello, Grid's `picture` (`examples/hello-grid/src/tools.rs:134`) and the
  toy's `painter` (`crates/cli/src/toy.rs:398`), their own copies.

`clip` and `compare` paint through that same closure
(`Session::play_painting`), so an N-frame clip decodes every image N times
(`clip` takes up to 120 frames by default).

`encode_png` (`crates/cli/src/codec.rs:15`) uses `Compression::High`, also
for pictures an agent reads once over MCP: 2.0-5.3 ms a picture where a
fast level takes 0.2-0.9 ms (the finder's measurement).

The game's own tools call `Painter::new` (visions-of-shuyi
`crates/tools/src/game_tools.rs`), so its signature stays.

**Either order with 3808:** if 3808 is done, the cache is keyed on the
formats its new `Painter` constructor takes, too; if not, 3808 adds the
formats to this ticket's cache key when it changes the constructor.

**Either order with 4521:** if 4521 is done, `frames` of `BasicTools`, the
grid template, Hello, Grid and the toy plays the game once: give each one
`PainterCache` for all its pictures; if not, nothing to do (4521's
`frames` uses the cache when it lands).

Amended 2026-12-22 (audit): the cache sits in the closure a session paints with, where the template's games reach it, and is keyed per image by its file's bytes, as no image table or bundle has a revision.

## Nick input

None.

## Scope

**In:**
- `frame_png::PainterCache`: the decoded font atlas and images a session
  keeps between its pictures. It decodes an image the first time a frame
  draws it, and again when its file's bytes changed (a reload,
  `Harness::change_file`).
- `BasicTools::painting()`, additive: a closure for
  `Headless::with_picture` that owns a `PainterCache`. `BasicTools`' own
  session, the template, the tutorial's steps 9 and 10 and the tic-tac-toe
  reference use it. Hello, Grid and the toy own a `PainterCache` in their
  closures.
- `BasicTools::picture` paints as today, through a new cache for its one
  picture, so it decodes only what the frame draws.
- `encode_png_fast` in `codec.rs`: indexed colour when at most 256
  colours, `Compression::Fast` otherwise. MCP answers and tool pictures
  use it; files written to disk keep `High`.

**Out (do not do):**
- Changing `Painter::new`'s signature, or what it decodes:
  `Painter::raster()` hands out a painter with every image.
- `GameTools::frames`' default, which plays the game again for each frame
  of `frame-png --count` (4521 gives the engine's own tools one that plays
  once).
- The GIF or APNG that `clip` and `compare` write: 4016.
  `frame-png --apng` and `--preview` stay as they are.

## Implementation steps

1. `frame_png.rs`: `PainterCache`, whose `render` takes what
   `Painter::new` takes, the frame's `GlyphBuffer` and the scale. The
   images a frame draws are those of its `Item::Sprite`s, in `items()` and
   in the backdrop's `scene().items()`. Each is keyed by a hash of the
   bytes `read` gives; the atlas by its definition, its bytes and the
   clear colour. Give `raster::Painter` an additive method that puts one
   decoded image in place, so no picture clones the others.
   `decodes()` counts the images decoded, for the guard.
2. `basic.rs`: `painting()`, the cache in a `RefCell` (`with_picture` takes
   an `Fn`), and `picture` over a new cache. Then the template, the
   tutorial, the reference, Hello, Grid and the toy. A template edit
   changes shuyi-cli's `plans.golden`: bless it. The tutorial's steps come
   from `site/tutorial-steps/patches/` (`cargo xtask tutorial-steps`).
3. Time the hashing beside a cached picture. If it is more than a tenth of
   it, key on a counter the reload raises once the new bytes are read, and
   say so in the notes.
4. `codec.rs`: `encode_png_fast`; the MCP `frame_png` answer
   (`mcp/host.rs:643`) and the tools' in-memory pictures call it.

## Acceptance criteria

- [ ] **Guard:** a 10-frame `clip` decodes each image its frames draw once
      and an image no frame draws never, on `BasicTools`' session and on
      one that calls `with_picture(BasicTools::painting())` itself, as the
      template does. After `change_file` changes one image, that image is
      decoded again, the others are not, and the picture shows the new
      one.
- [ ] A picture through the cache equals `Painter::new`'s pixel for pixel,
      on a frame with a backdrop, and after a palette reload changes the
      clear colour.
- [ ] **Guard:** `encode_png_fast`'s PNG files decode to the same pixels as
      `encode_png`'s (a property test over random small pictures of up to
      300 colours).
- [ ] The time of 10 `frame_png` calls on the grid template, before and
      after, is in the completion notes (median of 5).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the decode count, as the guard says; the cached picture beside
  `Painter::new`'s.
- Property: fast and high PNG files decode equal.
- The existing `frame_png` snapshots unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*

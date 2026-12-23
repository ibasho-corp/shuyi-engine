---
id: "3808"
title: "A picture in a format the game registers is drawn by the app and frame-png, not only the formats of Formats::standard()"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3808 — A picture in a format the game registers is drawn

## Context

[ADR-0007](../../docs/adr/0007-formats-are-plugins-standard-files-always-optimized-ones-optional.md)
makes formats plugins: a game registers its own (`Formats::register`),
and `docs/formats.md`'s *Writing a format plugin* shows a game's picture
format, `TxtImg`, read through the registry like a PNG. §6 plans a
picture plugin from another repository. Research 2901
([result](../../docs/research/2901-better-images.md)) found that none of
it reaches the screen:

- **The app.** `shuyi-app` gets a picture's pixels from `render::pixels`,
  which decodes a PNG with macroquad and any other file with a
  `Formats::standard()` built where it is used: the renderer
  (`crates/app/src/render.rs`, `Renderer::new`), the loading card
  (`backend.rs`) and the capture painter (`capture.rs`). `AppConfig` has
  no way to carry the game's formats, and `AppConfig::new` is a
  `const fn`.
- **frame-png.** A frame's pictures are decoded in
  `shuyi_cli::frame_png::Painter::new` (`crates/cli/src/frame_png.rs`),
  over `Formats::standard()`; `decode_image` there decodes only the font
  atlas. Each game's tools call `Painter::new`: `BasicTools::picture`
  (`crates/cli/src/basic.rs`), the examples' own tools
  (`examples/hello-grid/src/tools.rs`) and the toy game's.

So a picture in a format the game registered is drawn as the magenta
"no format reads it" rectangle, and `frame-png` paints the same. Nick
decided on 2026-12-02 that no picture plugin is built now
([decisions](../../docs/decisions.md#2026-12-02-better-images-with-machine-learning-failed-no-separate-repository));
the gap is the engine's either way, since a game's own `TxtImg` hits it
today.

**Either order with 4017:** if 4017 is done, add the formats to its painter cache's key when changing `Painter`'s constructor; if not, 4017 keys its cache on the formats too.

## Nick input

None.

## Scope

**In:**
- **The app:** a way for a game to give `shuyi-app` the formats its
  pictures are read with, defaulting to `Formats::standard()`, without
  a break: `AppConfig::new` stays a `const fn` (a `fn() -> Formats` field
  whose default is `Formats::standard` is one way; a builder method
  another). The registry is built once, at start, and every place that
  decodes a picture the game names uses it: the renderer, the loading
  card and the capture painter. The font atlas stays a PNG, and a PNG is
  still decoded by macroquad.
- **frame-png:** a constructor of `Painter` that takes the formats
  (`Painter::new` stays as it is, over `Formats::standard()`), so no
  game's tools break. A long-path game's own tools use it with their
  formats.
- **Either order with 2558:** if 2558 is done, `BasicTools::picture`
  paints with the game's own formats that `with_importers` gave it,
  through this ticket's constructor; if not, nothing to do there (2558
  does it, by its own clause).
- **Either order with 3811:** if 3811 is done, `basic_config`
  (`crates/app/src/lib.rs`) gives `AppConfig` the game's formats through
  this ticket's hook, and `BasicTools::picture` paints with the same ones,
  not with those of `with_importers`; if not, nothing to do (3811 does both
  when it lands).
- New public items follow ADR-0039 and ADR-0151. Say in the completion
  notes that nothing breaks, or give a `Breaking:` line.
- `docs/formats.md`'s *Writing a format plugin* says how a game's picture
  format reaches the screen and a captured frame.

**Out (do not do):**
- Any picture plugin, learned or not (the decision of 2026-12-02).
- GPU-compressed textures (miniquad uploads RGBA only).
- Changing what `Formats::standard()` registers.

**Estimated size:** about 1,000 lines (code 350, tests 450, docs 200).

**Split:** past 900 lines, split off frame-png (its constructor and the
2558 clause) into a new ticket.

## Implementation steps

1. Read `crates/app/src/render.rs` (`pixels`, `decode`, `upload`,
   `Renderer::new` and its `formats`), `backend.rs`'s loading card,
   `capture.rs`'s painter, `AppConfig` in `crates/app/src/lib.rs`, and
   `crates/cli/src/frame_png.rs`'s `Painter::new`.
2. Add the app's hook (Scope), build the registry once, and pass it to
   the renderer, the loading card and the capture painter instead of
   each building `Formats::standard()`.
3. Add `Painter`'s constructor that takes the formats; keep `Painter::new`
   calling it with `Formats::standard()`.
4. If 2558 is done, use it in `BasicTools::picture` (the clause above).
5. Write the docs.

## Acceptance criteria

- [ ] A test of the app's decoding with a registry handed in through the
  new hook: a toy picture format (a `TxtImg`-like one in the test) gives
  its pixels to `render::pixels`, and without the hook the same file is
  refused with the formats `Formats::standard()` has.
- [ ] The loading card and the capture painter decode through the same
  registry the hook gave (a test that reaches each, or one over the
  shared value they are handed).
- [ ] `frame-png`'s `Painter` built with the toy format paints its
  pixels; built with `Painter::new`, it paints the magenta rectangle as
  today.
- [ ] A game that gives no formats draws exactly as before: the existing
  render, capture and `frame-png` tests pass unchanged.
- [ ] `docs/formats.md` says how a game's picture format is drawn.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `render::pixels` with and without the toy format; `Painter`'s new
  constructor with it.
- Integration: the loading card's and the capture painter's decoding
  through the shared registry.

## Completion notes

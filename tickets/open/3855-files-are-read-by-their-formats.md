---
id: "3855"
title: "A file the game has is read by its registered formats, or is an error naming it"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3855 — A file the game has is read by its registered formats

## Context

The audit of 2026-12-21 found two ways the engine misreads a file that is
there. The first one hides a broken file.

**1. A file that can't be read is taken as empty.** Five places in
`crates/assets/src` read a bundle with
`bundle.bytes(path).unwrap_or_default()`: `Formats::read`
(`format.rs:1237`), `check_import_settings` (`format.rs:999`), the image
table (`image.rs:319` and 337) and the bake (`pack/bake.rs:532`). A pack
with a damaged file, or a web page whose file hasn't come yet, answers
`None`. The reader then decodes no bytes at all. An empty dialogue file is a valid
one, so the game starts and the dialogue is gone. A picture gives an error
about its format, not about the file. `load_versions`
(`format.rs:1205-1217`) already does it right: "a layer has it but can't
read it now".

**2. Some kinds only know PNG.** A game can register WebP or JPEG (2203)
and every picture loads. But a kind that names a picture reads its size
its own way:

- animation sets (`anim.rs:412-417`) use `read_info`: PNG and one-bit
  alone;
- proportional fonts (`font/proportional.rs:379`) use `png_size`;
- a RON atlas (`atlas.rs:451-491`) has a private registry of its own,
  which a game must fill a second time (`with_images`);
- `ImageTable::load` and `from_files` (`image.rs`) take only paths that
  end in `.png`, and leave out the rest without a word.

So a WebP picture draws, and an animation set over the same picture is
refused. The packed game (3810) would meet this in a shipped build alone.

## Nick input

None.

## Scope

**In:**
- **One way to read a bundle's file.** `load`, `load_under`, `load_each`
  and the image table give `load_versions`' error for a file that is
  listed and can't be read, with the path.
- **The size of a named picture, through the registry.** `DecodeCx`
  (`format.rs:373`) gets a call that reads a picture's size with the
  formats of the registry that is loading. Animation sets, proportional
  fonts, BMFont files and font atlases use it. `read_info` and `png_size`
  stay for the PNG format itself.
- **`AtlasRon` drops its private registry** and `with_images`.
- **`ImageTable::load` and `from_files` take the registry.** The `_with`
  names go. Nothing in the engine calls the PNG-only ones outside tests,
  but the game does (`crates/content/src/image.rs`), so write the
  `Breaking:` line with the new call. Fix the text and the error in
  `font/table.rs:84,111`, and `docs/formats.md`.
- **Either order with 3845** (a pack's index holds each picture's size):
  if 3845 is done, the new `DecodeCx` call asks its `Bundle::image_size`
  first and reads the file otherwise; if not, nothing to do (3845 makes
  the call ask it).
- `Behaviour:` lines: a broken pack is an error at start, and a set over a
  WebP picture loads.

**Out (do not do):**
- Turning formats on or off by default (2203's features stay).
- Waiting for a file that hasn't come yet on the web. The error says so,
  and the caller decides.
- New picture formats. The bake (3810).

**Estimated size:** about 750 lines (code 300, tests 350, docs 100).

## Implementation steps

1. Read ADR-0019 and ADR-0057, which name `load_with`, and amend them.
2. Fix the reads first, with a source that answers `None` for a listed
   file. This can be its own commit.
3. Add the size to `DecodeCx`, move the four kinds onto it, and delete
   what only served them.
4. Change the image table's two calls and every use
   (`crates/ui/src/basic.rs:221`, `hello-grid`, the docs).

## Acceptance criteria

- [ ] A pack with one changed byte in a `.dlg` file, and a source that
      answers "not yet" for it, each give an error that names the file,
      from `load`, `load_under`, `load_each` and the image table.
- [ ] **Guard:** a test in `crates/assets` fails when a bundle read there
      is followed by `unwrap_or_default`, outside tests.
- [ ] With WebP registered, an animation set, a proportional font, a
      BMFont file, a font atlas and a RON atlas each load over WebP bytes,
      at a `.webp` path and at a `.png` one. One test a kind.
- [ ] Without it, each gives an error that names the picture and the
      formats that are registered.
- [ ] `AtlasRon` has no registry of its own, and an image table leaves no
      registered picture out.
- [ ] The completion notes have the `Breaking:` and `Behaviour:` lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each reader over a source with an unreadable file, and the size
  through the registry for each registered format.
- Integration: a small packed game with one damaged file doesn't start
  with a part missing. It says which file.

## Completion notes

*(Filled in by the session that completes the ticket.)*

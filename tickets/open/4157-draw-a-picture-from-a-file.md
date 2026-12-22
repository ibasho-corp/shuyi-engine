---
id: "4157"
title: "One import and one call draw a picture from a file, and the docs show it"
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

# 4157 — One import and one call draw a picture from a file

## Context

Drawing a picture is the first thing most people try in a 2D engine. The
audit of 2026-12-21 looked for how it is done here, and found that
neither the docs nor the types help.

**The docs don't show it.** The how-do-I row for "draw a sprite" and
"show a picture" (`site/data/how-do-i.toml`) goes to the book's *A
picture the skin paints* (`site/content/learn/book/frame-and-skins.md`,
about line 299). That section paints its pixels in code and sets image
files aside. Of all the pages, skills and guides, only
`assets-and-formats.md:320` calls `images.id(` on a file.

**The types are scattered.** `shuyi::prelude`
(`crates/platform/src/lib.rs`) has no `Sprite`, `Overlay` or `PxRect`.
It does export a `Layer`, and that is the wrong one. Three public types
have the name: a bundle's (`crates/assets/src/bundle.rs:361`), a
tileset's (`crates/assets/src/tileset.rs:196`) and the frame's
(`crates/ui/src/frame/glyph_buffer.rs:261`). Trails renames the last on
import to get around it (`examples/trails/src/screens.rs:17-21`).

**The call is long.** `Sprite::new(image, src, dest, layer)`
(`glyph_buffer.rs:490`) needs the picture's id and its size, looked up in
two calls (`ImageTable::id` and `info`, `crates/assets/src/image.rs:397`),
and a rectangle worked out by hand. `Overlay` has a builder for its
opacity. `Sprite` has the field and no builder.

## Nick input

None.

## Scope

**In:**
- **`shuyi::prelude::draw`:** a module of the prelude, like `grid` and
  `text`, with `Sprite`, `Overlay`, `PxRect`, `Paint`, `Blend`, the masks,
  `SortKey` and the frame's layer.
- **One name, one thing.** The frame's `Layer` gets a name of its own (for
  example `DrawLayer`), so the prelude's two don't clash. The old name
  goes, with a `Breaking:` line that says what to write instead.
- **One call.** A path, a place in pixels and a layer draw a whole
  picture: `ImageTable` gives a path's whole `Picture` (`image.rs:287`),
  and a `Sprite` constructor takes a `Picture`, a place and a whole-number
  zoom. A path that isn't in the table is an error in the log naming the
  path, not nothing on the screen.
- **Builders on `Sprite`** for opacity, mirroring, brightness, clip and
  the base line, named as `Overlay`'s are. `Sprite::new` stays.
- **A book section, *A picture from your files*:** put a PNG in `files/`,
  draw it, and move it with the direction actions. Its code is tested in
  `site/snippets/`.
- **The how-do-I row** goes to that section, and "move a picture" gets a
  row.
- Trails, `hello-grid`, the book's snippets, and the skills `shuyi-screen`
  and `shuyi-animate` use the module and the call.
- **Either order with 2786** (the cookbook): if 2786 is done, its three
  picture recipes use the new call and get shorter. If not, 2786 writes
  them with it.
- **Either order with 2891** (the chapter on pictures): if 2891 is done,
  the section goes into its chapter,
  `site/content/learn/book/pictures-text-and-motion.md`, before the
  painted picture. If not, put it in `frame-and-skins.md`, and 2891 moves
  it with the others.

**Out (do not do):**
- Turning a sprite by an angle (2335). A sprite from an atlas page (1123).
- The search over the API's names (3439).
- Recipes in the cookbook (2786).
- Renaming the other two `Layer` types.

**Estimated size:** about 850 lines (code 300, tests 250, docs and
examples 300).

## Implementation steps

1. Name the layer, and move every use in the workspace. `grep` the open
   tickets that import it (2336, 2361, 2740, 3203, 3231 and 3483 name it)
   and fix their words.
2. Add the module, the constructor and the builders, with doc examples.
3. Write the snippet, then the book's section around it, then the row.
4. Move the examples and the skills onto it, and check that each got
   shorter.

## Acceptance criteria

- [ ] A game with `use shuyi::prelude::*; use shuyi::prelude::draw::*;`
      and no other engine import draws a PNG from its `files/` and moves
      it, in a tested snippet. The two imports don't clash.
- [ ] A path that isn't there logs one error with the path in debug and in
      release, and draws nothing. It doesn't log again each frame.
- [ ] A sprite made by the new constructor equals the one `Sprite::new`
      makes with the same picture, place and zoom.
- [ ] `docs` asked "draw a picture" and "show a sprite" answers with the
      new section first (the how-do-I table's test in
      `crates/cli/src/contract/docs/tests.rs`).
- [ ] No example, snippet or skill renames an engine type to draw.
- [ ] The completion notes have a `Breaking:` line for the layer's name.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the constructor and each builder, and the missing path's log.
- Integration: the snippet through the headless harness. The picture's
  place changes on a direction action.

## Completion notes

*(Filled in by the session that completes the ticket.)*

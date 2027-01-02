---
id: "2299"
title: "Sprites from a recipe: a .sprite.ron of shapes in the palette's colours, cut, outlined and shaded, rendered in integers to a picture, with cargo shuyi sprite"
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

# 2299 — Sprites from a recipe

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [8:50], [10:28] and [38:07–39:18]: a toothed mouth, then ten cars, ten colours each, and fifteen steps of growth. No artist drew them.

- **No new command and no new MCP tool.** `cargo shuyi import x.sprite.ron` answers the picture, as an image over MCP. Strike the `cargo shuyi sprite` bullet, steps 5 and 6 and their criteria.
- `Layer.from_stage: u8` (0 unless given): a layer is drawn from that stage on; `stages: u8`, 1 to 16.
- `schemes`, at most 16: each swaps palette names. The picture is then a sheet, a column a stage and a row a scheme. `stages` and `frames` can't both be given.
- A scheme swaps at least two names.
- One more effect, `Shadow(colour, Oval | Offset(dx, dy))`: a flat oval under the lowest row, or, for a game seen from above, a shifted copy.
- A `.sprite.ron` can be a part of a part set: `image:` in `parts.rs` takes a recipe as well as a PNG, its key colours as the greys. Check: three kinds, four haircuts and one hat give 12 heads from 8 files.

**Before building it**, draw ten sprites in this format and ten in canvas code with the same model (three of them a square, a triangle and a pentagon with a darker rim), and keep both sheets in the completion notes. If the format's are clearly worse, stop and say so.

**Done when**, besides the criteria below: one file gives a car with 15 stages in 10 colours, in two calls (write, look) and no compile. **Guard:** the golden row.

## Context

An agent can't draw pixel art, but it can write a dozen shapes. Competitors:

- **Arcane** has an "SDF-first" art policy (`docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.6 and §4). Terrain, collectibles and effects are SDF node trees: 8 primitives; CSG union, subtract and intersect; mirror, repeat and outline; solid, glow, gradient and outline fills. Only characters need images. A shared palette in `manifest.json` keeps them consistent. It also ships placeholder sprites (`placeholder.ts`).
- **ForgeAX** makes assets as build-time code (`.pack.ts`).
- **Unity's Sprite Generator** and **Wanaka** generate sprites with models (2922 compares the options for that, Nick's ask of 2026-11-28). That is a different track, not this ticket.

What Shuyi has today:

- `.sfx.ron` (2225, ADR-0144): a sound from a few numbers, rendered in integers at load, with presets and `shuyi sfx`. This ticket is the same idea for pictures.
- Recipe-made pictures that are narrow: corner sheets (`shuyi_assets::corners::recipe`, 2259, 2283; `cargo shuyi corners` in `crates/cli/src/corners.rs`, kept equal with `corners::check`), part sets (`shuyi_assets::parts`, 2260, 2284), whose parts someone still draws, and `glyph-tiles`.
- `Image { width, height, rgba }` (`crates/assets/src/image.rs`), `PaletteDef` (`crates/assets/src/palette.rs`, colours by name), and run-time pictures a skin paints (`Painted`, 2399).
- Planned: 2336 draws lines, circles and polygons as frame items at run time, with an integer pixel rule. Its scope (amended 2026-11-28) moves that rule to `crates/assets/src/raster.rs` so this ticket shares it.

A recipe is the source of truth, and the PNG is derived and tested equal (ADR-0007, rule 10), as corner sheets are.

## Nick input

None.

## Scope

**In:**
- **An ADR** (the `write-adr` skill): `.sprite.ron` as the `sprite-recipe` feature of `shuyi-assets`, off by default (ADR-0009 §4; rule 13: it adds nothing to a game that leaves it off). It covers the kinds, integers only (byte-equal on every target, `no_std`), colours by palette name, and the source-of-truth rule.
- `shuyi_assets::sprite` (`crates/assets/src/sprite.rs`, behind `sprite-recipe`, `no_std` + `alloc`, no float, no new dependency):
  - `SpriteRecipe` (kind `"sprite recipe"`), `deny_unknown_fields`, `#[non_exhaustive]`:
    - `size: (u16, u16)`, from 1 to 256 each;
    - `palette: String`, the palette file's path;
    - `layers: Vec<Layer>`, drawn in order.
  - A `Layer` has:
    - `shape: Shape`, one of `Rect(x, y, w, h)`, `RoundRect(x, y, w, h, r)`, `Circle(cx, cy, r)`, `Ellipse(cx, cy, rx, ry)`, `Polygon([(x, y)…])` (3 to 16 points) or `Line((x, y), (x, y), width)`;
    - `paint: Paint`: `Fill(colour)`, `Cut` (pixels become clear: CSG subtract), or `Keep` (keeps only the pixels of what is drawn below that this shape covers: CSG intersect);
    - `mirror: Mirror` (`None`, `X` or `Y`, about the sprite's centre).
  - `effects: Vec<Effect>`, applied after the layers:
    - `Outline(colour)`: every clear pixel that touches a shown one, 4- or 8-neighbour;
    - `Shade(dark: colour, light: colour, from: Dir8)`: a shown pixel whose neighbour towards `from` is clear becomes `light`, and one whose neighbour away from it is clear becomes `dark`;
    - `Dither(colour_a, colour_b, Rect)`: a 2 × 2 ordered checker inside a rectangle, for a two-tone gradient.
  - `frames: Option<Frames>`: `Bob(dy)` or `Blink(layer index)`. Two frames side by side in one sheet, for idle animation.
  - `sprite::from_source(file, source) -> Result<SpriteRecipe, Vec<ContentError>>`: every problem at its line (`error::line_of`). A shape outside the size, an unknown colour, 0 or too many points.
  - `SpriteRecipe::render(&self, palette: &PaletteDef) -> Result<Image, Vec<ContentError>>`, by the pixel rule of `crates/assets/src/raster.rs`.
- **The pixel rule.** **Either order with 2336:** if 2336 is done, use its runs from `crates/assets/src/raster.rs` and add `Rect`, `RoundRect` and `Ellipse` there. If not, write `raster.rs` here (lines, circles and polygons by 2336's rule as its ticket text specifies, over a plain half-open clip `x0, y0, x1, y1`, plus rectangles, rounded rectangles and ellipses), and 2336 moves `frame::shape`'s two runs onto it.
- **Two formats**, registered by `Formats::register_standard` under `#[cfg(feature = "sprite-recipe")]`:
  - `SpriteRecipeRon` (id `sprite`, extension `ron`, name ending `.sprite.ron`) reads the recipe, with `Encode`;
  - `SpritePictureRon` reads the `Image` kind: the recipe rendered with the palette it names, read through `DecodeCx`. A name not ending `.sprite.ron` is an error.
  - A golden row (`shuyi_assets::golden`, `sprite: sprite`): the `state_hash` of three recipes' images, checked on wasm32 by CI's `determinism` job.
- `docs/formats.md` rows for both kinds.
- **`cargo shuyi sprite <file.sprite.ron | preset> [--out <png>] [--scale N]`** and an MCP op `sprite` (`crates/cli/src/contract/sprite.rs`, after `contract/sfx.rs`). The answer holds:
  - the recipe's text as the engine writes it;
  - the size;
  - the colours used;
  - the problems;
  - the PNG, scaled by `--scale` (nearest, integer) as an image content block, so the agent sees what it wrote.

  `shuyi_cli::sprite::check(recipe_path, png_path)` keeps a written PNG equal to its recipe in a game's test, as `corners::check` does.
- New public types are `#[non_exhaustive]` with constructors (ADR-0039/0151).

- **Either order with 3494** (Does the art read? cargo shuyi art-sheet lays every picture at its shown size, on each palette background and baked one-bit for each target, in one PNG an agent looks at, and reports pictures that vanish, merge or crowd; written 2026-11-28 from the analysis of other engines): 3494 builds beside this ticket and its scope says what it takes from here. If 3494 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3494 does its part when it lands).

**Out (do not do):**
- Presets and the new-game kit: 2300.
- Fitting other pictures to the palette: 3801.
- Anti-aliasing, gradients beyond the checker, rotation at run time (2335) or shapes drawn at run time (2336).
- Any model-based generation (Q1).

**Estimated size:** about 1,400 lines (code 700, tests 450, docs and data 250).

**Split:** past 1,200 lines, split off the MCP op and `cargo shuyi sprite` (the CLI and contract steps 5–6) into a new ticket. The format, the renderer and the golden row stay here.

## Implementation steps

1. Read `crates/assets/src/sfx.rs` and its formats, `corners/recipe.rs`, `palette.rs`, `image.rs`, `format.rs` (`register_standard`), `golden.rs`, `crates/cli/src/corners.rs`, `crates/cli/src/contract/sfx.rs`, ADR-0144 and 2336's pixel rule.
2. `raster.rs`, as the Either-order clause says, with a test per shape.
3. `sprite.rs`: the types, `from_source` with lines, `render`, layers then effects then frames.
4. The two formats, the registry test's lists, the golden row, `docs/formats.md`.
5. `crates/cli/src/sprite.rs`: `make` and `check`, the PNG written with `codec::encode_png`.
6. `contract/sprite.rs`: the op, its schema, its problem codes (`codes`), and its MCP registration with the image block.
7. The ADR; `skills/shuyi-import-art/SKILL.md` gains a *Pictures from a recipe* section with a 12-line coin recipe; the book's assets chapter.

## Acceptance criteria

- [ ] A recipe `size: (8, 8)`, one `Circle(3, 3, 3)` filled `"gold"`, then `Outline("ink")`, renders to the pixels written out in the test, pixel for pixel.
- [ ] `Cut` and `Keep` give the subtract and intersect of two circles (a property test against a pixel-by-pixel set difference).
- [ ] `mirror: X` of a shape on the left half equals `Image` flipped and laid over (a property test).
- [ ] An unknown colour, a shape past the size and a 17-point polygon each give an error at their line, all reported in one call.
- [ ] The golden row's hashes are equal on native and wasm32.
- [ ] `cargo shuyi sprite coin.sprite.ron --out coin.png` writes a PNG that `sprite::check` accepts; one changed byte of the recipe makes `check` fail.
- [ ] The MCP `sprite` answer carries the PNG image block and the text.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each shape's coverage, each paint, each effect, the errors.
- Property: mirror twice is the picture; `Cut` with the same shape clears it; rendering is the same for the same recipe (hash).
- Snapshot / integration: the golden row; the CLI's `check`; the contract op's answer snapshot.

## Completion notes

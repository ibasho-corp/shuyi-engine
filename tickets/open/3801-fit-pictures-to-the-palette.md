---
id: "3801"
title: "Pictures fitted to the game's palette: nearest colour in integers, optional ordered dither, a palette pulled from a picture by median cut, and check naming pixels off the palette"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3801 — Pictures fitted to the game's palette

## Context

A game's art comes from many places: a person, CC0 packs (3495), recipes
(2299) and, if Nick allows it, a model (Q1). Mixed sources clash.
Competitors:

- **Vitric**'s `vitric assets` harmonizes PNG files onto one shared palette by a deterministic median cut (`docs/research/2924-agentic-engines.md` (Part 3, the field), Vitric *Content*).
- **Arcane**'s asset-gen MCP extracts and quantises palettes (`tools/asset-gen-mcp/src/palette.ts`).

What Shuyi has:

- `PaletteDef` (colours by name, `crates/assets/src/palette.rs`) and theme checks (`theme_problems`);
- one-bit role distinctness (3006, `onebit::check`);
- import settings beside any file (2229).
- 2287 (open) adds pixel edits, and says colour quantising is out (its amendment points here).

Nothing maps a picture's colours onto the palette, and nothing says a
picture is off it.

Fitting makes a new file; the bake never does it. The app draws a loose
PNG straight from its bytes (`render::pixels`, `crates/app/src/render.rs`)
and reads no import settings, so a picture fitted only in the pack would
look different in `shuyi run`, where nobody would see what ships. And
`Bake::check` (`crates/assets/src/pack/bake.rs`) reports a file kept raw
whose bytes changed.

Amended 2026-12-22 (audit): fitting left the import settings and the bake, and `fit` keeps a pixel that is already a palette colour.

## Nick input

None.

## Scope

**In:**
- `shuyi_assets::palette::fit` (`crates/assets/src/palette/fit.rs`, `no_std` + `alloc`, no float):
  - `nearest(&PaletteDef, [u8; 3]) -> (&str, [u8; 3])`: the smallest weighted squared distance (the "redmean" weights in integers, written out in the doc). Ties go to the first name in order;
  - `fit(&Image, &PaletteDef, Dither) -> Image`. `Dither` is `None` or `Ordered4`:
    - alpha below 128 becomes 0, and from 128 up 255. A pixel of alpha 0 keeps its colour;
    - a pixel whose colour is exactly a palette colour is kept, before any matrix is added. Without this, greys 100 and 104 and an offset of 7 would turn an on-palette 100 into 104;
    - `Ordered4` adds `2 * m - 15` to each channel of any other pixel (`m`, 0 to 15, from the 4 × 4 Bayer matrix; so -15 to 15 of 255), clamped, before choosing. The doc gives the matrix and this range;
  - `extract(&Image, colours: u8) -> PaletteDef`: a median cut in integers over opaque pixels, named `c0`…`cN` by count, most common first. Deterministic;
  - `off_palette(&Image, &PaletteDef) -> OffPalette`, a `#[non_exhaustive]` struct `{ first: Vec<(u32, u32)>, count: u32 }`: the places of the first 16 pixels whose colour is no palette colour, and how many there are. A pixel of alpha 0 is never one.
- An import-settings section `palette` (2229): `(file: "files/palette.ron", strict: bool)`. With `strict`, `cargo shuyi check` reports every picture under it with pixels off the palette, naming the first few with their places.
- `cargo shuyi palette fit <png…> --palette <file> [--dither ordered] [--out <dir>]` and `cargo shuyi palette extract <png> --colours N [--out palette.ron]`. One MCP op, `palette`, whose answer has the before and after images side by side as an image block.
- **Either order with 2287:** if 2287 is done, `fit` is built on `Image::map_pixels`. If not, it walks `rgba` itself, and 2287 needs nothing (its amendment).

- **Either order with 3494** (Does the art read? cargo shuyi art-sheet lays every picture at its shown size, on each palette background and baked one-bit for each target, in one PNG an agent looks at, and reports pictures that vanish, merge or crowd; written 2026-11-28 from the analysis of other engines): 3494 builds beside this ticket and its scope says what it takes from here. If 3494 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3494 does its part when it lands).

**Out (do not do):**
- Fitting a picture in the bake: what ships would then differ from the source a game draws in development (*Context*).
- Perceptual colour spaces in float, error-diffusion dithers, or resizing.
- Fitting one-bit pictures (2245's bake does that).
- Changing `PaletteDef`'s file format.

**Estimated size:** about 750 lines (code 330, tests 290, docs 130).

## Implementation steps

1. Read `palette.rs`, `image.rs`, `import_settings.rs`, `format.rs` (`DecodeCx::import_settings`), and `crates/cli/src/contract/import.rs`.
2. `nearest`, `fit`, `extract`, `off_palette`, with tests.
3. The `palette` section, registered beside `onebit`, and `check`'s report.
4. The CLI and the op.
5. Docs: `docs/formats.md` (the section), `skills/shuyi-import-art/SKILL.md` *Fit art to the palette*, the book's assets chapter.

## Acceptance criteria

- [ ] `nearest` of every palette colour is itself; of a colour at the same weighted distance from two it is the earlier name.
- [ ] With `None` and with `Ordered4`: `fit` of a picture whose colours are all on the palette and whose alphas are all 0 or 255 is the same picture, and `fit` twice equals `fit` once.
- [ ] `extract(_, 4)` of a picture of exactly 4 colours gives those 4, most common first.
- [ ] A PNG with one off-palette pixel under a `(palette: (file: …, strict: true))` `_folder.meta` fails `check` naming that pixel's place.
- [ ] `cargo shuyi palette fit --out <dir>` writes the fitted file there, and the source file's bytes are unchanged.
- [ ] Fitting is byte-equal on native and wasm32 (a golden row `image: palette-fit`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each function; ties; alpha cut.
- Property, for `None` and `Ordered4`, with palettes whose colours lie 1 to 8 apart: idempotence of `fit`; `off_palette(fit(x))` counts none.
- Snapshot / integration: the golden row; `check` on a fixture folder; the op's answer.

## Completion notes

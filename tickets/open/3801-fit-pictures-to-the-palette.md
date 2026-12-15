---
id: "3801"
title: "Pictures fitted to the game's palette: nearest colour in integers, optional ordered dither, a palette pulled from a picture by median cut, and check naming pixels off the palette"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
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

## Nick input

None.

## Scope

**In:**
- `shuyi_assets::palette::fit` (`crates/assets/src/palette/fit.rs`, `no_std` + `alloc`, no float):
  - `nearest(&PaletteDef, [u8; 3]) -> (&str, [u8; 3])`: the smallest weighted squared distance (the "redmean" weights in integers, written out in the doc). Ties go to the first name in order;
  - `fit(&Image, &PaletteDef, Dither) -> Image`. `Dither` is `None` or `Ordered4` (a 4 × 4 Bayer matrix added before choosing). Alpha below 128 becomes clear, and above it opaque;
  - `extract(&Image, colours: u8) -> PaletteDef`: a median cut in integers over opaque pixels, named `c0`…`cN` by count, most common first. Deterministic;
  - `off_palette(&Image, &PaletteDef) -> Vec<(u32, u32)>`: the first 16 pixels not exactly on it, and the count.
- An import-settings section `palette` (2229): `(file: "files/palette.ron", strict: bool, fit: Option<Dither>)`.
  - With `strict`, `cargo shuyi check` reports every picture under it with pixels off the palette, naming the first few with their places.
  - With `fit`, `shuyi bake` writes the fitted picture into the pack in place of the original, and the source stays untouched.
- `cargo shuyi palette fit <png…> --palette <file> [--dither ordered] [--out <dir>]` and `cargo shuyi palette extract <png> --colours N [--out palette.ron]`. One MCP op, `palette`, whose answer has the before and after images side by side as an image block.
- **Either order with 2287:** if 2287 is done, `fit` is built on `Image::map_pixels`. If not, it walks `rgba` itself, and 2287 needs nothing (its amendment).

- **Either order with 3494** (Does the art read? cargo shuyi art-sheet lays every picture at its shown size, on each palette background and baked one-bit for each target, in one PNG an agent looks at, and reports pictures that vanish, merge or crowd; written 2026-11-28 from the analysis of other engines): 3494 builds beside this ticket and its scope says what it takes from here. If 3494 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (3494 does its part when it lands).

**Out (do not do):**
- Perceptual colour spaces in float, error-diffusion dithers, or resizing.
- Fitting one-bit pictures (2245's bake does that).
- Changing `PaletteDef`'s file format.

**Estimated size:** about 900 lines (code 400, tests 350, docs 150).

## Implementation steps

1. Read `palette.rs`, `image.rs`, `import_settings.rs`, `format.rs` (`DecodeCx::import_settings`), `bitmap/dither.rs` (how the bake step reads a section), and `crates/cli/src/contract/import.rs`.
2. `nearest`, `fit`, `extract`, `off_palette`, with tests.
3. The `palette` section, registered beside `onebit`; `check`'s report; the bake step.
4. The CLI and the op.
5. Docs: `docs/formats.md` (the section), `skills/shuyi-import-art/SKILL.md` *Fit art to the palette*, the book's assets chapter.

## Acceptance criteria

- [ ] `nearest` of every palette colour is itself; of a colour midway between two it is the earlier name.
- [ ] `fit` of a picture already on the palette is the same picture; `fit` twice equals `fit` once.
- [ ] `extract(_, 4)` of a picture of exactly 4 colours gives those 4, most common first.
- [ ] A PNG with one off-palette pixel under a `(palette: (file: …, strict: true))` `_folder.meta` fails `check` naming that pixel's place.
- [ ] `shuyi bake` with `fit: Some(Ordered4)` writes the fitted picture; the source file's bytes are unchanged.
- [ ] Fitting is byte-equal on native and wasm32 (a golden row `image: palette-fit`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each function; ties; alpha cut.
- Property: idempotence of `fit`; `off_palette(fit(x)) ` is empty.
- Snapshot / integration: the golden row; `check` on a fixture folder; the op's answer.

## Completion notes

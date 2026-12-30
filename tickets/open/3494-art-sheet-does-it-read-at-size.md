---
id: "3494"
title: "Does the art read? cargo shuyi art-sheet lays every picture at its shown size, on each palette background and baked one-bit for each target, in one PNG an agent looks at, and reports pictures that vanish, merge or crowd"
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

# 3494 — Does the art read?

## Context

An agent that makes or picks art (2299, 2300, 3495, Q1) can't tell
whether a 16 × 16 coin reads on a dark floor or on a Playdate. Competitors:

- **VibeGame** checks visual layout with a vision model.
- **godot-ai** replaces images with text descriptions.
- **PICO-8**'s hard limits give agents a target to check against.
- **Arcane** returns cropped, downscaled frames.

What Shuyi has:

- `frame_png` (one game frame, or a time sheet);
- `frame-png --target playdate` (the device's picture, 3006);
- one-bit role distinctness for *palette roles* (`onebit::check`, 3006);
- the one-bit bake (`bitmap::dither::dither`, `OneBitSettings`; several
  styles by `ConvertSettings::make`);
- target profiles with `display.color`, `min_text_px` and sizes (`crates/assets/src/target.rs`).

Nothing looks at a game's *pictures* as a set: at their size, against the
backgrounds they will sit on, on each target.

## Nick input

None.

## Scope

**In:**
- **`cargo shuyi art-sheet [<folder>|<png>…] [--target <id>…] [--scale N] [--out sheet.png]`** (`crates/cli/src/art_sheet.rs`) and an MCP op `art_sheet`:
  - it takes the game's image table (or the files named), and `.sprite.ron` once 2299 is done;
  - one row per picture. The columns are the picture at 1× and at `--scale`, on each background colour of the game's palette (the colours named `bg*`, `floor*` or `background*`, or the darkest and the lightest), and, per one-bit target, baked as that target bakes it;
  - the answer: the PNG as an image block, and JSON with each cell's rectangle and the picture's path, so an agent can name what it sees. **Either order with 2580:** if 2580 is done, each row is labelled with `stamp_glyphs`; if not, the labels are only in the JSON.
- **Checks, reported as problems with codes:**
  - `vanishes`: on a background, fewer than 1 in 8 of a picture's edge pixels (opaque pixels touching clear ones) differ from the background by at least 48 in `bitmap::dither::brightness`;
  - `merges`: two pictures equal after a target's one-bit bake, or equal at 1× colour after 3801's `fit` (**either order with 3801:** if it is done, add the fitted check and `off_palette` as a third check; if not, nothing to do, and 3801's `check` covers off-palette pixels by its own section);
  - `crowded`: a picture whose one-bit bake has more than 60 % of its pixels flipping against their right or lower neighbour (noise at that size);
  - `tiny`: fewer than 4 opaque pixels.

  The thresholds are constants named in the docs, and may be set in an `art_sheet` part of `shuyi.ron`.
- `cargo shuyi check --target <id>` runs the checks as warnings when `shuyi.ron` has an `art_sheet` part.

**Out (do not do):**
- A vision model or any network call.
- Colour-blind simulation (2324, parked).
- Judging taste. The sheet is for the agent's own eyes; the checks catch only measurable failures.

**Estimated size:** about 900 lines (code 450, tests 300, docs 150).

## Implementation steps

1. Read `frame_png.rs` and `frame_png/sheet.rs`, `bitmap/dither.rs`, `onebit.rs` (`check`), `target.rs` (`Display`, `Color`), `image.rs` (`ImageTable`), and `contract/check.rs`.
2. The sheet layout and its JSON.
3. The four checks, with codes in the problem catalog (`explain` texts).
4. The op; the `art_sheet` part; `check --target` warnings.
5. Docs: `skills/shuyi-import-art/SKILL.md` *Check it reads*, `docs/contract.md`, the book.

## Acceptance criteria

- [ ] A dark-grey sprite on a black background is reported `vanishes`; the same sprite outlined white is not.
- [ ] Two sprites that differ only in two colours of equal brightness are reported `merges` for the Playdate target.
- [ ] A 16 × 16 checkerboard of single pixels is reported `crowded` on the Playdate target.
- [ ] The JSON's rectangles match the PNG's cells (a test crops each and compares with the picture).
- [ ] The sheet is byte-equal on two runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each check at and past its threshold.
- Property: a picture never `merges` with itself only; the layout's rectangles never overlap.
- Snapshot / integration: a fixture game's sheet and report.

## Completion notes

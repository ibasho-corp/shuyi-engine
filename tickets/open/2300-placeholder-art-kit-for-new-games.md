---
id: "2300"
title: "Placeholder art a jam game can ship: twenty sprite-recipe presets in one palette, tiles that join, shuyi sprite presets, and new games drawn with them"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2299", "4103"]
nick_input: sign-off
completed:
---

# 2300 — Placeholder art a jam game can ship

## For 0.3.0: what changes here (2027-01-01)

Nick, 2027-01-01 (`docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md). **Where this section and the text below differ, this section holds.**

Answers [12:42] and [49:01]: a new grid game is drawn, not typed.

- The presets use the bright look's palette (4103), one file for both.
- The template takes nine: hero, slime, wall, floor, grass, flag, tree, crate and coin. Draw them first and show Nick that sheet, before the other eleven.
- The other eleven hold at least five bodies (four-legged, crab, bird, humanoid, golem), each in three `schemes`, and plain item shapes in four: his island game got 157 creatures from 17 bodies. Check: 6 files give 18 creatures a test can tell apart.
- Two kinds of ground that differ in colour (grass and path), not floor and wall alone.
- Strike the one-bit check of each preset and its criterion, and put both in a later ticket.
- `stages/top-down-grid`: paint with `SpriteSkin` at 32-pixel tiles in place of `Letters`, and make `files/stage.map` 20 by 11, with grass, trees and crates as scenery.

**Done when**, besides the criteria below: in a new grid game's first stage picture, the largest colour covers at most 40 %, at least 12 colours cover 0.1 % each, at least 20 % of the pixels are colourful, in 3 families of colour of 1 % each, and no piece is a letter. **Guard:** 4103's picture test with these limits.

## Context

A new game made with `shuyi new` draws glyphs. An agent asked for "a
platformer with coins" has no picture of a coin unless a person gives one.
Competitors:

- **Arcane** ships placeholder sprites (`runtime/rendering/placeholder.ts`) and tells agents to draw collectibles and terrain procedurally.
- **Unity and Wanaka** generate sprites with models.
- **2225** fixed the same gap for sound with ten presets (`blip` … `laser`) and menu sounds in new games. This ticket does it for pictures, on 2299's `.sprite.ron`.

The model pair is Fable/Astra because the job is art direction: one
palette and one look across twenty pictures.

## Nick input

**Sign-off:** look at the sheet `cargo shuyi sprite --presets --sheet` writes (one PNG of every preset at 4×), and comment "ok" or what looks wrong. The presets ship in the engine, so they are its look.

## Scope

**In:**
- Twenty presets as `.sprite.ron` data in `crates/assets/src/sprite/presets/`, embedded with `include_str!`, on one palette, `crates/assets/src/sprite/presets/palette.ron`. They are 16 × 16 unless noted:
  - characters: `hero`, `slime`, `bat`, `ghost`;
  - pickups: `coin`, `gem`, `heart`, `key`, `potion`, `star`;
  - world: `wall`, `floor`, `grass`, `water`, `door`, `chest`, `crate`, `spike`, `flag`, `tree` (16 × 32).
- `sprite::PRESETS` and `sprite::preset(name) -> Option<SpriteRecipe>`. A preset may name `palette: "preset"` to mean the embedded palette, or the game's palette when the game's has the same names (`theme_problems` decides).
- **Tiles that join:** `wall`, `water` and `grass` each come with a `.corners.ron` recipe (2259) made from the preset's tile, so a map's edges are rounded.
- `cargo shuyi sprite --presets [--sheet <png>]` and the MCP op's `presets` field list them. `--sheet` draws all of them in one labelled PNG.
- **New games:** the minimal template's grid and arcade parts gain a `files/sprites/` with the presets their example screen uses (`hero`, `wall`, `floor`, `coin`) and the `sprite-recipe` feature turned on, within `cargo xtask template-lines --check` (the data files are not code).
- Each preset is credited as `Origin::Recipe` once 2223 and its amendment are done. **Either order with 2223:** if 2223 is done, the template's credits file lists them so; if not, nothing to do (2223's amendment covers recipe-made files).

- **Either order with 3615:** if 3615 is done, Snake has tiles of its own, so leave it as it is; if not, nothing to do (3615 may start from these presets).

**Out (do not do):**
- More than twenty presets, animation beyond 2299's two frames, fonts.
- Any picture from the game (rule 4) or from a bought pack.
- Model-made pictures (Q1).

## Implementation steps

1. Write the palette (at most 16 colours, with names a game can theme).
2. Write the twenty recipes. Check each at 1×, 2× and 4×, and on a one-bit target through 3494's sheet if it is done (else through `frame-png --target playdate`).
3. `PRESETS`, `preset`, the corner recipes.
4. The CLI's `--presets` and `--sheet`, and the op field.
5. The template parts' files; `skills/shuyi-new-game/SKILL.md` and `skills/shuyi-import-art/SKILL.md`: "start from a preset, change its colours, then its shapes".

## Acceptance criteria

- [ ] Every preset renders with no problem; the golden table has a row per preset.
- [ ] No two presets render to the same picture, and none does after the one-bit bake (`bitmap::dither::dither` with the default `OneBitSettings`).
- [ ] A new game from the grid part shows `hero`, `wall`, `floor` and `coin` in its first `frame_png`.
- [ ] Nick's sign-off comment is recorded in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `preset` of each name; an unknown name is `None`.
- Property: the distinctness of all pairs, in colour and in one-bit.
- Snapshot / integration: golden rows; the template's new-game test with `frame_png`.

## Completion notes

---
id: "4152"
title: "A material fills a painted picture's rectangle from numbers alone, and the picture is what a painter without shaders draws"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2327"]
nick_input: none
completed:
---

# 4152 — A material fills a painted picture's rectangle

## Context

A request from the game, and a low-priority one: **no game ticket waits
for it, and the game doesn't need it today.** It records what the game
found when it weighed a shader, and asks the engine to decide two
things 2327 leaves open.

1. **The game ticket:** game#1550
   ([its file](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/done/1550-cloud-shadows-over-the-battle-map.md),
   done in `ibasho-corp/visions-of-shuyi#1097`), and the game's
   [ADR-0147](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/docs/adr/0147-the-cloud-shadows-frames-are-made-while-the-game-runs.md),
   *Alternatives considered*. It is not a blocker.
2. **The job in one sentence:** fill a rectangle of the screen with a
   soft pattern worked out from a few numbers and the time, on the
   graphics card.
3. **The friction numbers:** no friction review for this: a missing
   feature the game weighed and went without. What it measured
   (game ADR-0147, on Nick's machine): a 256 × 256 picture worked out on
   the CPU in 0.34 ms, eight times a second, about 3 ms of CPU a
   second. The window already draws that picture tiled over the screen
   on the graphics card. So a shader would have saved about 3 ms a
   second, and the game shipped the CPU version as a `Painted` picture
   ([ADR-0078](../../docs/adr/0078-pictures-a-skin-paints-at-run-time-kept-in-the-frames-buffer-with-a-revision-rgba-indexed-or-one-bit-and-dithered-at-paint-time.md)).
   Its ADR says a shader is worth it "when an effect needs per-pixel
   work every frame (water, heat haze, light); not for this".
4. **The generic shape:** a material (2327) that has no picture file to
   start from. It fills its item's rectangle from its parameters and
   the frame's time. And a rule for what a painter that runs no shader
   draws in that rectangle.
5. **A game that isn't tactics:** a platformer's heat haze over a lava
   room, or a farming game's rain on a pond. Each is a rectangle whose
   every pixel is worked out at every frame, from a few numbers, with
   no picture file behind it.

**The hook itself is already ticketed.** This ticket doesn't ask for a
second one. Read at `origin/main` 1244908a7:

- **2327** (open, tier 2) gives a game its own WGSL shaders on the wgpu
  renderer: a `Custom` pass over the whole frame, and a **material** on
  a sprite, which "gets the sprite's texture region, its palette role's
  colour, its tint, the frame's time, and up to 4 `vec4<f32>`
  parameters". Its sprite items gain
  `material: Option<MaterialRef { id, params }>`.
- **3237** (open, tier 2) puts the data contract on today's backend
  with built-in materials only. There `MaterialRef` is a material's id
  alone. 2327 has a clause with it for either order, so 3237 is not a
  blocker here: when 2327 is done, `MaterialRef` exists in the form
  2327 left it, and that form is the one this ticket uses.
- **3017** (parked) lets a target say whether it has shaders, by its
  clause with 2327.

**What they leave open for a fill:**

- **Which item carries it.** In both tickets a material sits on a
  `Sprite`, a part of an image file. A fill has no image file. Neither
  ticket gives a material to an `Overlay` (a rectangle) or to a
  `PaintedSprite` (`crates/ui/src/frame/painted.rs`).
- **What is drawn without a shader.** 2327's rule: `frame-png` "draws
  the sprite or the frame without it and writes so in the snapshot",
  and a target without shaders skips the material, which "may name a
  `fallback` sprite". Under a material that changes a sprite, the
  sprite is still drawn. Under a fill there is nothing: the raster
  ([ADR-0052](../../docs/adr/0052-the-raster-is-the-reference-picture-backends-are-checked-against-it-in-ci-on-software-gl-through-a-capture-mode.md):
  the reference picture), the tests' frames, `frame-png`, the bench's
  software renderer and the Playdate would all show an empty
  rectangle. The gates are the review (`AGENTS.md` rule 6), and they
  would never see the effect.

**What the game found** is the second point. Its tests, its
`frame-png` pictures and its Playdate build all paint without a
graphics card. Whatever a shader drew, the game would have kept its CPU
code for them. A shader would have been a second way to draw the same
thing, not a replacement.

## Nick input

None. The questions below are technical: the session that works the
ticket settles them (`work-ticket` §0).

## Open questions

- Q1 [technical] Which item carries a fill's material? | default: `PaintedSprite` gains the `material` field `Sprite` has after 2327, of the same type; no new item, and `Overlay` gets none | open
- Q2 [technical] (needs Q1) What does a painter that runs no shader draw there? | default: the painted picture itself, as today, so a fill is never empty; its snapshot line says so in the words 2327 landed for a sprite whose material isn't drawn on the CPU | open
- Q3 [technical] (needs Q2) May a skin ask whether the shader runs, so it can skip painting a picture nobody sees? | default: no, and not in this ticket: the picture is always painted, and a fill that is costly on the CPU gets a coarse or still one | open
- Q4 [technical] Does a fill's shader need more inputs than a sprite's material gets? | default: no; it reads the item's `src` and `dest` rectangles where a sprite's material reads its texture region, so a pattern can tile and stay still under a camera | open
- Q5 [technical] (needs Q1) `PaintedSprite` derives `Copy`, `Eq` and `Hash` (`painted.rs`), as `Sprite` does. Does it keep them with a material? | default: it keeps exactly what `Sprite` kept in 2327, which had the same question for `MaterialRef`'s parameters | open
- Q6 [technical] (needs Q1) May a built-in material with a CPU reference (3237's palette swap) sit on a painted picture? | default: yes, drawn by its reference as on a sprite; the rule of Q2 is for a material without one | open
- Q7 [technical] (needs Q1) Does a material say which kind of item it is for? | default: no; one set of bindings, and one material may sit on a sprite or on a painted picture | open
- Q8 [technical] (needs Q4) Which texture does the material get from an indexed or a one-bit picture? | default: the RGBA the window uploads today (`Painted::rgba_into`) | open

## Scope

Written for the defaults above. A question settled another way changes
these lines with it.

**In:**
- **`PaintedSprite::material`**: an `Option` of 2327's `MaterialRef`,
  `None` from `PaintedSprite::new`, with a `#[must_use]` builder
  `PaintedSprite::with_material`. `PaintedSprite` is
  `#[non_exhaustive]` and built with `new`, so the field is additive:
  no `Breaking:` line, unless Q5 takes a derive away.
- **The interface** (`docs/shaders.md`, which 2327 writes; it doesn't
  exist today) says what a material on a painted picture gets: the
  picture as its texture, the item's `src` and `dest`, the frame's time
  and the material's parameters. One material may sit on a sprite or on
  a painted picture.
- **Where a shader runs** (the wgpu renderer), the material's output is
  drawn in the item's `dest`, clipped by its `clip`, at its sort key
  and layer, with its `brightness`.
- **Where none runs** (the raster, `frame-png` without `--gpu`, the
  one-bit renderer, a target without shaders), the painted picture is
  drawn exactly as it is without a material. The raster and the one-bit
  renderer take no new code, only a test each.
- **The snapshot line** of a painted picture with a material says the
  material and that it isn't drawn on the CPU, in the words 2327 landed
  for a sprite. Without a material the line doesn't change.
- **The rule, written down**: a new ADR (the `write-adr` skill) for
  "what a painter without shaders draws under a material": the item
  itself, always. It says why a material may never be the only thing
  that draws a rectangle.
- **The example** 2327 gave its pass and its material to gets one fill
  (a moving haze over part of a stage), with a coarse still picture
  under it.
- **Docs:** the book's section on painted pictures
  (`site/content/learn/book/frame-and-skins.md`) and `docs/shaders.md`.

**Out (do not do):**
- a game's own shader on today's backend. 2327 runs a game's WGSL on
  the wgpu renderer, and 3237 draws only built-in materials before it.
  Nothing here changes that order;
- running a game's shader on the CPU;
- a material on an `Overlay`, or an item with no picture at all;
- a way for a skin to ask whether shaders run (Q3), and anything in
  3017: a fill's material is optional by its nature, since the picture
  is always drawn, so no target's check fails for it;
- compute shaders, 3D materials, and everything else 2327 lists as out;
- anything in the game. It keeps its CPU picture.

**Estimated size:** about 450 lines (code 180, tests 170, docs 100).

## Implementation steps

1. Settle Q1 to Q8 (`work-ticket` §0). Read 2327's completion notes
   and `docs/shaders.md` for the names and the snapshot words it
   landed.
2. Write the ADR.
3. Add the field and `PaintedSprite::with_material`
   (`crates/ui/src/frame/painted.rs`), and the snapshot words
   (`crates/ui/src/frame/snapshot.rs`, `painted_line`).
4. In the wgpu renderer, draw a painted item that has a material through
   the material's pipeline, the picture bound as its texture.
5. Test that the raster and the one-bit renderer draw the item as
   before.
6. Add the example's fill, and the docs.
7. Run the gates (`run-gates`).

## Acceptance criteria

- [ ] A painted picture with a game's shader material and the same
      picture without one give the same raster picture, pixel for
      pixel, and the same one-bit picture.
- [ ] Its snapshot line names the material and says it isn't drawn on
      the CPU, and no existing snapshot changes.
- [ ] `frame-png --gpu`, where an adapter exists, shows the example's
      haze; `frame-png` without it shows the still picture.
- [ ] One material file, placed on a sprite and on a painted picture,
      loads once and passes 2327's check of its bindings.
- [ ] The ADR is in `docs/adr/` and in its index.
- [ ] `cargo xtask api` shows only additions, or the completion notes
      have the `Breaking:` line Q5 led to.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the builder and the default; the snapshot line with and without
  a material; the raster's and the one-bit renderer's pictures with and
  without one.
- Property: none.
- Snapshot / integration: the example's frames, CPU and GPU, as 2327's
  are reviewed.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

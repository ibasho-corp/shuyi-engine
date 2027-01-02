---
id: "4658"
title: "A painter every game can use: soft discs, glows, rings, turned boxes and labels, painted into one picture"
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

# 4658 — A painter every game can use: soft discs, glows, rings, turned boxes and labels, painted into one picture

> **For 0.3.0** (Nick, 2027-01-01, `docs/decisions.md`, D-2027-01-01.2). Times in brackets are the video's of [`docs/research/first-hour.md`](../../docs/research/first-hour.md).

## Context

The trial's agent got a good-looking car game out of Shuyi
(`docs/research/first-hour.md`), and none of the looks came from the engine's
drawing: it wrote 252 lines of painter by hand, because a picture can't be
turned (2335), nothing glows softly, and filled shapes don't exist (2336).
A page of three.js or a 2D canvas gives all of that from the first minute.

2336 draws shapes with hard pixel edges as frame items, by one rule in every
renderer. This is the other half: soft edges, glow and turning, painted by
the processor into one `Painted` picture.

The painter is view code. Its decimals never reach a game's rules.

## Nick input

`None.`

## Scope

**In:**
- `shuyi_ui::frame::paint`, behind a new feature `paint`, off by default, as
  `AGENTS.md` rule 13 asks. The completion notes say how many bytes it adds
  to a web build.
- `Canvas` over a picture's pixels, with `disc`, `glow`, `ring`, `boxy` (a
  rounded box, turned and stretched), `ngon` (a filled shape of 3 to 8 sides),
  `streak` (a tapered tail), `ribbon` (a thick line along points, with a hot
  core and a soft glow), `area` (each owner's cells filled flat, with a bright
  rim), `plate` and `text`, which uses the game's own font. The games in
  [`docs/research/first-hour.md`](../../docs/research/first-hour.md) draw
  their trails, shots and taken land with the last three.
- **Either order with 2336:** if 2336 is done, `Canvas` takes its filled
  polygons from `shuyi_assets::raster`; if not, nothing to do.

**Out (do not do):**
- Drawing on the graphics chip (3325 and after).
- The Playdate's renderers, and a picture format.

**Estimated size:** about 1,000 lines (code 500, tests 300, docs 200). **Split:** past 1,000, `ribbon` and `area` go to a new ticket.

## Implementation steps

1. `crates/ui/src/frame/paint.rs`: `Canvas`, `Pose` and the shapes, written new to the trial's design (the research page names its shapes). One picture test for each.
2. `Canvas::text` in the game's font, with an outline. One picture test.
3. `crates/ui/Cargo.toml` and `crates/shuyi/Cargo.toml`: the feature. `docs/modules.ron`: its row.
4. `skills/shuyi-screen/SKILL.md`, *Sprites or a painted picture*: "Something round, glowing or turned: `Canvas`", with a compiled car of 15 lines. Give the picture example there its missing line, `use shuyi::ui::frame::glyph_buffer::Layer;`, which cost the trial a 104-second rebuild.
5. `evals/discovery.ron`: "glow", "rotate a car" and "draw a circle" each find it.
6. A bench: a frame of 960 by 528 with 30 cars, 150 discs, 30 streaks, 25 polygons, 10 ribbons of 200 points and an area of 128 by 128 cells with 10 owners. The area is repainted only when its grid changes.

## Acceptance criteria

- [ ] That frame paints in at most 8 ms in a release build on CI's Linux runner (a first guess: calibrate it once, then only lower it).
- [ ] A game without the feature builds the same bytes as before.
- [ ] The three discovery words find the section.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: a picture test for each shape; a shape partly and wholly outside the picture.
- Bench: the frame above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

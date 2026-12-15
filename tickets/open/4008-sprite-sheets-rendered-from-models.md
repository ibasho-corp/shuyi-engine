---
id: "4008"
title: "Sprites rendered from models: a sheet of angles and clip frames from a Blender run or a glTF, cut to the palette in integers, as a deterministic route to sprites"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4007", "2299", "3801"]
nick_input: none
completed:
---

# 4008 — Sprites rendered from models

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Nick, 2026-12-14: no image models; sprites come from a deterministic
method. Two exist: recipes of shapes (2299), and rendering a model at
fixed angles into a sprite sheet, the way many studios turn 3D models
into 2D sprites. This is the second, on 4007's Blender runner.

## Nick input

`None.`

## Scope

**In:**
- `shuyi sprite render <model> --angles 8 --clip walk --size 32`:
  renders through 4007 (Blender, orthographic, no anti-aliasing) and
  writes a sheet and its `.sprite.ron` clips (2231).
- The palette fit in integers by 3801's `palette::fit` (nearest colour,
  optional ordered dither), with 2299's outline, so a sheet keeps to the game's palette.
- The same input gives the same bytes (cut and sheet; Blender's own
  render is checked by a hash where its version matches).

**Out (do not do):**
- A 3D renderer inside the engine for this (3103 is the 3D view).
- Image models.

**Estimated size:** about 800 lines (code 350, tests 250, docs 200).

## Implementation steps

1. Write the sheet layout and the `.sprite.ron` output.
2. Reuse 3801's palette fit and 2299's outline.
3. Add the CLI command, the MCP tool and the skill section.

## Acceptance criteria

- [ ] Rendering a checked-in fixture's frames gives a sheet whose bytes match a golden.
- [ ] Every pixel of the sheet is a palette colour or clear.
- [ ] The clips play in a template game (scene test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Golden sheet; a palette property test; a scene test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

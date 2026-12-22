---
id: "4008"
title: "Sprites from models: shuyi sprite sheet turns the frames a game's own Blender script rendered into a sheet and its clips, cut to the palette in integers"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4007", "2299", "3801"]
nick_input: none
completed:
---

# 4008 — Sprites from models

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

Nick, 2026-12-14: no image models; sprites come from a deterministic
method. Two exist: recipes of shapes (2299), and rendering a model at
fixed angles into a sprite sheet, the way many studios turn 3D models
into 2D sprites. This is the second, on 4007's Blender runner.

**Who owns what** ([ADR-0227](../../docs/adr/0227-blender-runs-outside-the-engine.md)
§5): no file of the engine imports Blender's `bpy`, and `cargo xtask
check-bpy` fails one that does. So the script that sets up the camera and
renders the frames is the game's own, run by `shuyi blender run`. The
engine owns what comes after: the frames to a sheet.

## Nick input

`None.`

## Scope

**In:**
- `shuyi sprite sheet <frames>`: reads a folder of PNG frames named by
  clip, angle and frame (the naming is this ticket's), cuts each to its
  size, and writes a sheet and its `.sprite.ron` clips (2231).
- The skill says how the game's script renders those frames, in prose and
  single calls, never a program: an orthographic camera, no
  anti-aliasing, 8 angles, one file a frame.
- The palette fit in integers by 3801's `palette::fit` (nearest colour,
  optional ordered dither), with 2299's outline, so a sheet keeps to the game's palette.
- The same frames give the same sheet, byte for byte. Blender's own
  render is the game's to pin (`shuyi.ron`'s `blender:`).

**Out (do not do):**
- Rendering with no Blender, through the engine's own 3D view in
  software (4101): a follow-up, waiting with the parked 3D slice.
- Any Blender script in the engine or the skill pack (ADR-0227 §5).
- Image models.

**Estimated size:** about 800 lines (code 350, tests 250, docs 200).

## Implementation steps

1. Read ADR-0227. Write the frames' naming, the sheet layout and the
   `.sprite.ron` output.
2. Reuse 3801's palette fit and 2299's outline.
3. Add the CLI command, the MCP tool and the skill section.

## Acceptance criteria

- [ ] `shuyi sprite sheet` on checked-in frames gives a sheet whose bytes match a golden, with no Blender installed.
- [ ] `cargo xtask check-bpy` passes: no engine file holds a Blender program.
- [ ] Every pixel of the sheet is a palette colour or clear.
- [ ] The clips play in a template game (scene test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Golden sheet; a palette property test; a scene test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

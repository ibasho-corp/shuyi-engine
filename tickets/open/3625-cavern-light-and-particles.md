---
id: "3625"
title: "cavern is dark where its design says so, lit by the lamps and what the player carries, with dust, drips and sparks in the air"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3623", "3624", "2328", "2103"]
nick_input: none
completed:
---

# 3625 — cavern is dark where its design says so, lit by the lamps and what the player carries, with dust, drips and sparks in the air

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

Nick moved 2D lights (2328) and particles (2103) into 0.3.0 for this game
(D-2026-12-31.8). This is the first game that uses either, so it also finds out
what they cost.

A light and a particle are looks (`AGENTS.md` rule 9): no rule reads
either, and the game plays the same with both off.

## Nick input

None.

## Scope

**In:** in `examples/cavern`.

- **Lights** (2328) in the rooms the design makes dark: a low ambient
  level, the lamps' lights placed as things in the maps, one the player
  carries, and a flicker. A lamp that is lit changes the state, and the
  light follows it.
- **Normal maps** for the cave's tiles and the player, if the contact sheet
  shows they are worth it at this size; if not, the notes say so.
- **Particles** (2103), each an emitter in a file: dust on landing, drips
  from the ceiling, sparks on a hit, and the glow round a resting place.
- **The player's settings hold:** with less motion or no flashing asked
  for, the flicker and the sparks follow.
- **What it costs:** draw calls and frame time in the busiest room, with
  both and with neither, on the desktop and on the web, in the notes.
- **Without shaders** the dark rooms are drawn unlit and can still be
  played: `frame-png --target` shows it.

**Out (do not do):**
- Shadows cast by walls (4137), particles that bounce (4308) or run on the
  graphics chip (4141), and a light that a rule reads.

**Estimated size:** about 700 lines (code 300, tests 200, data and docs 200).

## Implementation steps

1. One dark room with one lamp.
2. The light the player carries, and the other rooms.
3. The emitters, one by one.
4. The measurements.

## Acceptance criteria

- [ ] The recorded play's state hashes are the same with lights and
      particles on and off.
- [ ] No room asks for more lights than 2328 draws on a layer (a test over
      the maps).
- [ ] `frame-png` pictures of a dark room, a lamp being lit and a hit are
      committed.
- [ ] The notes give the draw calls and the frame times asked for above.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: equal hashes; the pictures; a run with motion reduced and
  flashing off.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

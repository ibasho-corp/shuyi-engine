---
id: "4149"
title: "Footsteps by surface: the ground under a character names a surface, and an animation's footstep event plays that surface's sound"
type: feature
milestone: "Engine: real time"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2104", "1124"]
nick_input: none
completed:
---

# 4149 — Footsteps by surface

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Footstep Surface Detection.

2104's frame events can say 'a footstep on frames 2 and 6', but nothing
looks up what was stepped on to choose the sound.

## Nick input

None.

## Scope

**In:**
- A `surface` property on tile kinds and collision shapes (Tiled and
  LDtk properties map to it), and `surface_at(pos)` on the stage.
- `surfaces` in the audio manifest: per surface, cues for step, land and
  slide, each with variations picked without an immediate repeat, from a
  named random stream.
- A helper that turns a clip's `footstep` event into the cue for the
  surface under the foot, at the foot's place (2363) when positional
  sound is there; a missing surface falls back to `default`.
- The same lookup may pick a particle puff (4104's presets).

**Out (do not do):**
- 3D surfaces beyond a `surface` on 3105's shapes (a line in its docs);
- recording sounds;
- rules that depend on the surface (a game's).

## Implementation steps

1. Read 2104, 1124 and 2363 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the property and the lookup.
3. Add the manifest section and the picker.
4. Wire the event and extend the side-view example.

## Acceptance criteria

- [ ] Walking from grass to stone changes the cue on the first step on
  stone.
- [ ] No variation plays twice in a row when a surface has more than
  one.
- [ ] The cues chosen over a replay are the same on every run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the lookup on a tile edge; the no-repeat picker.
- Snapshot / integration: the cue list of a walk.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

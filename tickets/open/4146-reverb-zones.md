---
id: "4146"
title: "Reverb zones: areas of a map that set a bus's reverb and filter as the listener walks in, blended at their edges"
type: feature
milestone: "Engine: real time"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3238", "2363"]
nick_input: none
completed:
---

# 4146 — Reverb zones

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Reverb Zones, Ambient Soundscapes (a place's sound).

3238 gives buses a reverb and a delay; its Out says 2363 and 2911 leave
reverb zones out themselves, and 2363's Out excludes them too. No ticket
owns them.

Amended 2026-12-22 (audit): zones work through 3238's effect levels, and
a change of room size on one bus passes through dry.

## Nick input

None.

## Scope

**In:**
- `ReverbZone { shape: Rect or Circle, preset, blend }` in a map's
  object layer (Tiled and LDtk objects of a named class) or given by a
  game.
- Presets as data: room, hall, cave, outdoors, underwater (reverb size,
  damping, wet, and a low-pass).
- The listener's place picks the zone; inside the `blend` band the zone
  sets its effects' levels with 3238's `Ctx::set_effect_level`; between
  two zones of other room sizes on one bus, the first fades to dry before
  the second rises, as a slot takes new settings only at a wet level of 0.
  Overlapping zones go by a priority.

**Out (do not do):**
- reverb traced from the room's shape (2911);
- convolution (2933);
- a reverb per sound source.

## Implementation steps

1. Read 3238, 2363 and 1124 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the zone and the presets.
3. Blend by the listener's place.
4. Add it to the maps page and an example cave.

## Acceptance criteria

- [ ] Outside every zone the bus is dry; in a zone's core it equals the
  preset.
- [ ] Half-way through the band, wet is the mid value.
- [ ] Two overlapping zones: the higher priority wins.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the blend at the band's two ends.
- Snapshot / integration: a walk's bus settings over time.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

---
id: "4145"
title: "Positional sound that moves: Doppler pitch from a source's speed toward the listener, and a low-pass filter that grows with distance"
type: feature
milestone: "Engine: real time"
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2363", "3238"]
nick_input: none
completed:
---

# 4145 — Positional sound that moves

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Doppler Effect, Spatial Audio, Occlusion / Obstruction (a manual muffle
a game sets).

2363's Out excludes Doppler and filters by distance and sends them
nowhere; 2911 takes only traced occlusion. So both land in no ticket.

## Nick input

None.

## Scope

**In:**
- A `velocity` on a positional play request and on the listener; pitch
  scaled by the closing speed over a `speed_of_sound` in world units,
  clamped, through the mixer's resampler (3239).
- `distance_filter: { start, end, cutoff }`: 3238's low-pass on the
  voice, opening near and closing far.
- `muffle: 0..=255` on a playing sound, for a game that knows a wall is
  between (its own line check).
- All in integers; off by default per cue.

**Out (do not do):**
- 3D positions (3167);
- occlusion found by tracing (2911);
- head-related filters (2933).

## Implementation steps

1. Read 2363, 3238 and 3239 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the velocity and the pitch.
3. Add the distance filter and `muffle`.
4. Extend the positional sound page.

## Acceptance criteria

- [ ] A source closing at a tenth of the speed of sound plays about 11
  percent higher, within one resampler step, and a test reaches each
  pitch clamp.
- [ ] At `end` the cutoff is `cutoff`; at `start` the filter is open.
- [ ] A fixture's mix is bit-equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pitch ratio at rest, closing and leaving.
- Snapshot / integration: the fixture's mix hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

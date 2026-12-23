---
id: "4145"
title: "Positional sound that moves: a playing sound follows a place, with Doppler pitch and a low-pass filter that grows with distance"
type: feature
milestone: "Engine: real time"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2363", "3238", "2296", "4182"]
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

2363 gives a sound a place once, when it starts, and leaves out Doppler
and filters by distance; 2911 takes only traced occlusion.

Doppler needs a playing sound whose place changes: with the place fixed
at the start, a passing car never falls in pitch. 4182 gives it that, with
`AudioQueue::set_sound_place`, its gain and pan each frame, and the pan of
a playing voice.

What is there to build on:

- **A placed handle** (4182): `AudioQueue::start_sound_from` and
  `set_sound_place`, resolved each frame by `Game::collect_audio`.
- **Rate of a playing sound:** 2296's `SoundRate`, by handle.
- **The filter:** 3238 puts it on a bus, one for each sound group. Used
  as it is, it would filter every sound of the group, so one voice needs
  a slot of its own.

Amended 2026-12-22 (audit): the moving place and its pan are 4182's, which
now blocks this ticket; the pitch goes through 2296's rate, and the filter
gets a slot per voice.

## Nick input

None.

## Scope

**In:**
- **Doppler**, on 4182's placed handle; add no second seam for the place.
  The source's velocity comes from the change of the handle's place, or as
  given on the request, and the listener may carry one too, in world units
  a second. The pitch follows the closing speed over a `speed_of_sound`,
  clamped, and goes out as 2296's rate, times the rate the game asked for.
  A one-shot's place is fixed at its play, so it takes only a velocity
  given on the request and keeps the rate of its first frame, and the docs
  say so.
- **A low-pass slot on each voice** in `shuyi-sound`, with 3238's filter
  arithmetic and its state taken in `Mixer::new`. An empty slot changes no
  sample. The notes give what it adds to a voice's memory and to a
  block's time.
  - `distance_filter: { start, end, cutoff }` on a cue: open at `start`,
    at `cutoff` from `end` on.
  - `set_sound_muffle(id, 0..=255)`, for a game that knows a wall is
    between (its own line check).
  - With both, the lower cutoff wins.
- All in integers; off by default per cue.

**Out (do not do):**
- 3D positions (3167);
- a listener per view in split screen (2387);
- occlusion found by tracing (2911);
- head-related filters (2933).

**Estimated size:** about 1,000 lines (code 450, tests 420, docs 130).

**Split:** past 900 lines, split off the voice's filter slot,
`distance_filter` and `muffle` (step 3) into a new ticket, and add that
ticket to 3167's `blocked_by`.

## Implementation steps

1. Read 2363, 3238, 2296 and 4182 and what they shipped (types, files,
   ADRs) before writing anything; where a name below differs from the
   shipped one, the shipped one wins.
2. Add the velocities and the pitch.
3. Add the filter slot, the distance filter and `muffle`.
4. Extend the positional sound page.

## Acceptance criteria

- [ ] A source closing at a tenth of the speed of sound plays at 1,111
  permille (1 / 0.9), and one leaving at a tenth at 909 (1 / 1.1). A test
  reaches each pitch clamp.
- [ ] A loop that passes the listener goes from above its recorded pitch
  to below it.
- [ ] At `end` the cutoff is `cutoff`; at `start` the filter is open.
- [ ] A filtered voice leaves another voice on the same bus the same,
  sample for sample. The mixer's golden rows without a filter don't move.
- [ ] A fixture's mix is bit-equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the pitch ratio at rest, closing and leaving; the two cutoffs
  together.
- Snapshot / integration: a Harness test of a moving loop, read from the
  audio log; the fixture's mix hash; `render` allocates nothing with a
  filter on every voice (`mix_alloc.rs`).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

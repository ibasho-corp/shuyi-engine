---
id: "4150"
title: "Ambient soundscapes: a place's bed plus one-shots at random times and places, in layers a game fades by time of day and weather"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3253"]
nick_input: none
completed:
---

# 4150 — Ambient soundscapes

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Ambient Soundscapes, Procedural Audio (a scene's sound from rules),
Dynamic Mixing (layers by state).

3253 gives one looping bed with cross-fades and 2370 a weather loop. A
forest is a bed, plus a bird now and then from the left, plus wind that
rises: nothing composes that.

## Nick input

None.

## Scope

**In:**
- A `soundscape` in the audio manifest: `layers: [{ bed, volume }]` and
  `shots: [{ cues, every: (min, max), pan: (min, max), volume: (min,
  max) }]`, timed and panned from a named random stream.
- Layer volumes follow named inputs a game sets (`night`, `rain`,
  `danger`), with 2369's clock and 2370's ambience feeding the first two
  when present.
- A map or a zone (4146's shapes, when there) names its soundscape, and
  moving between two cross-fades them.
- Stock soundscapes made with the `sfx` synth, so a new game has one
  with no files.

**Out (do not do):**
- positional one-shots placed in the world by hand (2363);
- music (4148);
- recorded libraries.

## Implementation steps

1. Read 3253, 2370 and 2225 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add the manifest section and its player.
3. Add the inputs.
4. Add the stock soundscapes and the docs.

## Acceptance criteria

- [ ] Over ten minutes each shot fires within its `every` bounds, and
  never overlaps itself.
- [ ] With `night` at 255 the day layer is silent and the night layer
  full.
- [ ] The schedule of shots is the same on every run of a replay.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the scheduler's bounds.
- Snapshot / integration: a schedule's golden.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

---
id: "4138"
title: "A 2D sky that follows the clock: a gradient, a sun and a moon on their arcs, stars from a seed and drifting clouds, driven by the light cycle"
type: feature
milestone: "Engine: 2D effects"
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2369"]
nick_input: none
completed:
---

# 4138 — A 2D sky that follows the clock

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Sky Dome (in 2D), Star Field / Night Sky, Moonlight, Time-of-Day
Lighting, Physical Sun & Sky (a 2D stand-in), God Rays / Light Shafts (a
2D overlay), Color Scripting (a day's colours as data).

2369 blends named lights over a game's clock; its Out says a sky, a sun,
a moon and stars are art the game draws. Every side-view and top-down
game with a day then draws the same backdrop by hand.

## Nick input

None.

## Scope

**In:**
- A `sky` file read with a light cycle: keys of a top and a horizon
  colour blended over the clock; a sun and a moon picture moved along
  arcs; `stars: { seed, count, twinkle }` shown by the night's weight;
  cloud strips that drift by 4313's wind when it is there.
- Drawn as the farthest world layer (1120), or as a plain frame backdrop
  where a game has none.
- `shafts`: an optional overlay of slanted light bands whose strength
  follows the sun.
- Stock skies: clear day, overcast, dusk, night.

**Out (do not do):**
- a 3D sky (3130);
- weather (2370);
- the sun casting 2D shadows (4137's directional light may follow the
  same clock).

**Estimated size:** about 650 lines (code 350, tests 200, docs 100).

## Implementation steps

1. Read 2369 and 1120 and what they shipped (types, files, ADRs) before
   writing anything; where a name below differs from the shipped one,
   the shipped one wins.
2. Write the file and its blend.
3. Draw the bodies and the stars.
4. Add the stock skies and the docs.

## Acceptance criteria

- [ ] At the noon key the gradient equals the key's colours exactly;
  half-way to the next key it is their mid blend.
- [ ] One seed gives the same stars; at day weight they are not drawn.
- [ ] The sun is below the horizon line at the night key.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the arc at its ends.
- Snapshot / integration: goldens at four times.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

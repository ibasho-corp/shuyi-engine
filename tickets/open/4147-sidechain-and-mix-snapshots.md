---
id: "4147"
title: "Dynamic mixing: a compressor on a bus keyed by another bus, and named mix snapshots a game blends between"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["3238"]
nick_input: none
completed:
---

# 4147 — Dynamic mixing

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Dynamic Mixing.

2343 (done) ducks by rules in the manifest. Its Out, and 3238's, exclude
sidechain compression and snapshots, each 'a ticket when a game asks',
and none was filed.

Amended 2026-12-22 (audit): a snapshot holds group gains and effect
levels, as 3238's buses carry no volume.

## Nick input

None.

## Scope

**In:**
- `Compressor { threshold, ratio, attack, release, key: Some(bus) }`
  among 3238's bus effects: an envelope follower in integers; with a
  key, the music breathes under gunfire or speech.
- `snapshots` in the audio manifest: named sets of group gains
  (multiplied with the player's volumes and ducking, as 3238's buses carry
  no volume) and of effect levels (3238's `Ctx::set_effect_level`), such
  as `combat`, `paused` and `underwater`; `mix.to(name, steps)` blends to
  one.
- A pause snapshot applied by the engine's pause, unless a game opts
  out.

**Out (do not do):**
- a mixing desk in a window;
- loudness metering to a standard (3239 has the limiter);
- per-sound effects.

**Estimated size:** about 750 lines (code 400, tests 250, docs 100).

## Implementation steps

1. Read 3238, 2343 and 3239 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Write the follower and the compressor.
3. Add snapshots and the blend.
4. Extend the mixer page.

## Acceptance criteria

- [ ] A key signal over the threshold lowers the other bus by the ratio
  within the attack, and it recovers within the release.
- [ ] Blending between two snapshots passes through the mid values at
  half time.
- [ ] A fixture's mix is bit-equal on two runs and on wasm32.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the follower's attack and release; the gain at threshold.
- Snapshot / integration: the fixture's mix hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

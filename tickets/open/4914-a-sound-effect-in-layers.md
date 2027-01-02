---
id: "4914"
title: "A sound effect from text may have up to four layers, and hits, kills and steps sound like themselves"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["4580", "4104"]
nick_input: none
completed:
---

# 4914 — A sound effect from text may have up to four layers, and hits, kills and steps sound like themselves

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1).

## Context

Hits that felt weak were the sound's fault more than the picture's on the
streams behind [`docs/research/first-hour.md`](../../docs/research/first-hour.md): what he kept was a click, a body and a tail together.
A `.sfx.ron` is one wave with one fade (`SfxDef`, `crates/assets/src/sfx.rs`),
so our `hit` can only be a beep.

## Nick input

`None.`

## Scope

**In:**
- `layers`: up to 4 voices in one file, each with its own wave, pitch,
  attack, hold, fade, `delay_ms` and `volume`.
- A fade that falls quickly and then slowly, and a low-pass for a dull voice.
  Integers only.
- New presets `thud`, `crack`, `kill` and `step`; `hit` and `explosion` rebuilt
  as click, body and tail.

**Out (do not do):**
- Filters on the mixer's buses (3238).
- Recorded or generated sounds, which stay better where a game has them.

**Estimated size:** about 600 lines (code 300, tests 200, docs 100).

## Implementation steps

1. `crates/assets/src/sfx.rs`: `layers`, the curve and the low-pass, with the checks' messages naming the layer.
2. The six presets in `crates/assets/src/sfx/presets/`.
3. 4580's levels for the new presets: 4,000 for `step`, 10,000 for `kill`, 8,000 for the rest.
4. 4104's impacts: `sound` may name several cues; `hit` and a new `kill` name different ones.
5. The schema, `docs/contract.md` and the format's page.

## Acceptance criteria

- [ ] A file of today renders byte for byte as before.
- [ ] `hit` has at least 25 % of its energy under 200 Hz.
- [ ] `step` is at most half as loud as `hit`.
- [ ] A fifth layer is refused with a message that says the limit.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Golden: a row for each preset; the old rows unchanged.
- Random bytes and the fuzz entry cover the new fields.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

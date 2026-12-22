---
id: "4148"
title: "Parked: Adaptive music in layers: stems of one song played in sync, each with a volume a game moves by its state, switching sections on the bar"
type: feature
milestone: "Engine: audio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: blocked
blocked_by: ["2365", "3239"]
nick_input: none
completed:
---

# 4148 — Adaptive music in layers

> **Parked** (Nick, 2026-12-20: "we need all of this ticketed", after
the MVP; 2365, which this needs, is parked): a follow-up of parked work
is parked too (`write-ticket`, *Parked work*). Nobody starts it until
Nick unparks it. Whoever unparks it sets `status: todo` and drops
`Parked:` from the title.

## Context

From the game-vocabulary list of 2026-12-13 (`docs/ROADMAP.md`, *A
game-vocabulary list*): a public list of about 400 terms that people
hand to an agent so a game looks and feels right. Nick, 2026-12-20: "we
need all of this ticketed", after the MVP. This ticket takes its terms:
Adaptive Music.

2341 (done) cross-fades songs, 2365 switches on the next beat or bar,
and 3253 rotates tracks. 2365's Out defers stems in sync to a follow-up
when a game asks, with no ticket.

## Nick input

None.

## Scope

**In:**
- A `song` entry in the audio manifest with `stems: [{ file, name }]` of
  equal length, started on one sample and kept aligned (checked at load
  and by a drift test).
- `music.layer(name, volume, steps)`, and `intensity` curves in the
  manifest: one game value (0 to 255) mapped to every stem's volume.
- `sections` with loop points and allowed moves; a move waits for 2365's
  next bar, with an optional transition stinger.
- The debug view shows the stems and their levels.

**Out (do not do):**
- music generated from notes (2205's MIDI);
- streaming stems from separate files on the weakest targets, listed in
  `limits`;
- a composer's tool.

**Estimated size:** about 900 lines (code 500, tests 300, docs 100).

## Implementation steps

1. Read 2365, 3239 and 2341 and what they shipped (types, files, ADRs)
   before writing anything; where a name below differs from the shipped
   one, the shipped one wins.
2. Add stems and the alignment check.
3. Add layers and the intensity map.
4. Add sections and moves.
5. Write the docs page.

## Acceptance criteria

- [ ] After ten minutes of play the stems' positions differ by zero
  samples.
- [ ] `intensity` at 0 and at 255 gives the manifest's end volumes
  exactly.
- [ ] A section move asked mid-bar happens on the next bar line, never
  before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the intensity curve at its ends; the bar wait.
- Snapshot / integration: a mix hash over a section move.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

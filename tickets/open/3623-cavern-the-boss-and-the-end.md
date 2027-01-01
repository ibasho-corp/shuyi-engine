---
id: "3623"
title: "cavern has a boss in three phases, and beating it ends the game"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3622", "2187"]
nick_input: none
completed:
---

# 3623 — cavern has a boss in three phases, and beating it ends the game

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

The end of `cavern` (3619): one boss, in the last room, that changes how
it fights as it is hurt. 2187 gives the phases (health thresholds, each
naming a 2186 emitter and a 2143 machine) and the events a scene reports;
this is its first boss.

## Nick input

None.

## Scope

**In:** in `examples/cavern`.

- **The boss:** three phases as data (2187's `BossPhases`), one attack
  each, each announced long enough to be read (the steps are in the
  design), and one moment to hit back.
- **Its room:** the exits shut when the fight starts and open when it
  ends. Falling opens them and gives the boss its health back.
- **The end:** a short closing scene, the time played and the rooms seen,
  then the title. The save says the game was finished.
- **The play guide** (`play.ron`): how the game is won, and that falling
  isn't a loss, so `shuyi verify` can judge both.

**Out (do not do):**
- A second boss, a harder second play, and achievements.

**Estimated size:** about 900 lines (code 350, tests 350, data and docs 200).

## Implementation steps

1. The room's doors and a boss of one phase.
2. The other phases, from data.
3. The end, the save's mark and the play guide.

## Acceptance criteria

- [ ] Phases 2 and 3 and the defeat are each reported once in a scripted
      fight, read from the scene through the contract.
- [ ] Falling in the fight opens the room and restores the boss.
- [ ] A recorded play from the first room to the end replays to the same
      hash natively and on wasm32.
- [ ] `cargo shuyi verify` passes on the play guide's scenario of a win.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the phases at their thresholds; the doors.
- Integration: the scripted fight, the whole recorded play, `verify`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

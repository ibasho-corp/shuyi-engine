---
id: "3622"
title: "cavern has three kinds of foe that walk, fly and shoot, and a player who can strike, be hurt and fall"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3621", "2186", "2143"]
nick_input: none
completed:
---

# 3622 — cavern has three kinds of foe that walk, fly and shoot, and a player who can strike, be hurt and fall

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

The cave (3620, 3621) has nothing in it to fear. This adds the design's
three kinds of foe (3619) on the engine's own pieces, so the example shows
them at work: 2185's hits (a strike hurts a target once), 2186's shots
from a `.volley.ron`, and 2143's state machines.

## Nick input

None.

## Scope

**In:** in `examples/cavern`.

- **The player's strike**, one attack with its box and steps in RON, and
  health, a push back and unhurt steps when hit (2185).
- **Three kinds of foe**, each a row in a RON file and a 2143 machine: one
  that walks and turns at a ledge or a wall (2124's `cast`), one that flies
  towards the player inside its room, and one that stays and shoots
  (2186). They come back when the room is entered again.
- **Falling:** at zero health the player returns to the last resting place,
  with the rooms seen and the abilities kept.
- **Health on the screen**, from the state: a row of marks, the example's
  own (4102's kit is not waited for).
- **A bot** for `playtest`: it walks the recorded way and strikes what is
  near, so a change of a number shows in the share of tries that arrive.

**Out (do not do):**
- The boss (3623). Items that foes drop, levels and stats (2142).

**Estimated size:** about 1,200 lines (code 500, tests 450, data and docs 250).

**Split:** past 1,000 lines, split off the foe that shoots into a new ticket.

## Implementation steps

1. The strike, health and falling, against a still dummy.
2. The foe that walks, then the one that flies, then the one that shoots.
3. The marks on the screen, the bot and its plan in `playtest.ron`.

## Acceptance criteria

- [ ] One strike over a foe for all its steps hurts it once.
- [ ] The foe that walks never leaves its ledge in 10,000 steps.
- [ ] A shot ends at a wall and on the player, and never leaves its room.
- [ ] Falling returns the player to the last rest with the abilities kept.
- [ ] `cargo shuyi playtest` runs the bot 100 times and reports the share
      that reach the boss's room, inside the band the plan gives.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each foe's machine; falling.
- Property: no foe ends inside a wall.
- Integration: the bot's plan; a recorded play replays to the same hash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

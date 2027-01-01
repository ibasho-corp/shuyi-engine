---
id: "3621"
title: "cavern's three abilities are found and open new ways, a map shows the rooms seen, and resting saves the game"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3620", "3276"]
nick_input: none
completed:
---

# 3621 — cavern's three abilities are found and open new ways, a map shows the rooms seen, and resting saves the game

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

What makes `cavern` an exploration game (3619): a way that is shut until
an ability is found, a map to remember it by, and a place to rest. 3620
made the rooms with every ability on.

A cave with gates can trap a player: an order of play that ends where no
exit opens. That is found by a search over the rooms, not by playing.

## Nick input

None.

## Scope

**In:** in `examples/cavern`.

- **The abilities:** each is a thing in a room. Taking it sets its field in
  the state, plays its cue, and shows its line from `en.ron` naming the
  action through the keymap, never a key. Each is the example's own code on
  3618's controller, with its numbers in a RON file.
- **The gates:** the exits and ledges the design gives each ability.
- **No trap:** the tools' `check` walks the graph of rooms, exits and
  abilities. From every room and set of abilities a player can reach, the
  boss's room can still be reached; it names the room when it can't.
- **The map screen:** the rooms seen, the one the player is in, the resting
  places, and the exits not yet taken, painted from a plain view.
- **Resting:** saves through 3276's slots, brings health back, and is where
  a player who falls returns.

**Out (do not do):**
- Foes, hits and health lost to them (3622).
- Marks a player sets on the map, and travel between resting places.

**Estimated size:** about 1,200 lines (code 500, tests 450, data and docs 250).

**Split:** past 1,000 lines, split off the map screen into a new ticket, which 3626 then waits for too.

## Implementation steps

1. The abilities as things, one at a time, each with its gate.
2. The search over rooms, exits and abilities in the tools' `check`.
3. The map's view, then its painter.
4. Resting, saving and loading.

## Acceptance criteria

- [ ] For each ability, a test shows that its way is shut without it and
      open with it.
- [ ] `check` fails on a cave with a one-way drop into a room that needs an
      ability the player may not have, naming the room (a test's cave).
- [ ] A game saved at a resting place loads to the same state and hash.
- [ ] The map's view lists exactly the rooms seen in a scripted walk.
- [ ] A recorded play finds all three abilities and reaches the boss's
      room, and replays to the same hash.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each ability at its limits; the search on small caves.
- Integration: the recorded play; saving and loading; the map's view.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

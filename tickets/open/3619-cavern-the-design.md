---
id: "3619"
title: "cavern: the cave, its rooms, abilities, foes and boss, and what each part shows, written as the design the code and the pictures follow"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: sign-off
completed:
---

# 3619 — cavern: the cave, its rooms, abilities, foes and boss, and what each part shows, written as the design the code and the pictures follow

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

Nick chose 0.3.0's demo on 2026-12-31 (`docs/decisions.md`, D-2026-12-31.8): a
small side-view exploration game, more advanced than delve in what it
shows, and a sample, not a product. What was described to him is the size
to keep:

- one connected cave of about 12 rooms;
- three abilities that open new paths;
- a few kinds of foe, and one boss;
- a map, and saves;
- about 20 to 30 minutes of play;
- playable in the browser from the website's Examples page, with touch
  controls on a phone.

`cavern` is a working title and the folder's name. This ticket writes
**what the game is**, before its code, as 3601 does for delve.

**Original, never a copy.** The kind of game (a joined-up map, abilities
that open doors, a boss, resting places that save) is old and common. No
name, place, creature, item, text, tune or look comes from an existing
game, Visions of Shuyi included (`AGENTS.md` rule 4).

**It grows out of 1127.** 1127 stays: it is a two-level platformer small
enough to read whole, it is the reference that grades the agent eval's
platformer task, and it proves the camera, the maps and the clips before
a larger game leans on them.

## Nick input

**Sign-off:** Nick reads the design's first page (the pitch, the map of
rooms and how a play goes from start to end) and says yes or what to
change. The rest is the agent's.

## Scope

**In:** `examples/cavern/DESIGN.md` and `examples/cavern/files/en.ron`
(every name and text as text keys). No code.

- **The pitch:** one paragraph for the site's card. A first idea to accept
  or replace: a lamp keeper goes down into a cave whose lamps have gone
  out, and lights them again. It gives the 2D lights a reason to be there.
- **The map:** about 12 rooms as a graph in text. For each room: its size
  in screens, its exits, the ability an exit asks for, its foes, what is
  in it, and whether one can rest there. No order of play may lead to a
  room one can't leave.
- **Three abilities**, each with its numbers as first guesses, what it
  opens, and where it is found. Default: a second jump, a wall climb and a
  dash. The controller (3618) has the wall-slide; the rest is the example's
  own code on it, and the design says so.
- **Three kinds of foe:** one that walks, one that flies, one that shoots.
  For each: what it does, its health, what it hurts, its size in pixels.
- **One boss** in three phases by health, each with one attack to read and
  one moment to hit back.
- **Health, falling and resting:** what a hit costs, what happens at zero
  (back to the last rest, nothing lost), and what resting saves.
- **The look:** the palette, the frame's size, the tile size, which layers
  scroll at what speed, which rooms are dark and what lights them, and
  where particles are (dust, drips, sparks, a landing). Say what a target
  without shaders shows.
- **Sounds:** a short list, each made as a `.sfx.ron` recipe (ADR-0144).
- **What each part of 0.3.0 shows here:** a table with a row each for
  movement and collision (1122, 3618), collision queries (2124), the
  camera's rooms (1120, 2362), rotated sprites (2335), sprite sheets
  (1123), Tiled maps (1124, 2232, 2360), lights (2328), particles (2103),
  the new renderer (3325 to 3333) and touch (2407): the room or moment
  that shows it. A row with no room is dropped, not forced in.
- **What is left out:** a shop, money, a quest log, difficulty levels,
  dialogue trees, a second boss, music, and the Playdate.

**Out (do not do):**
- Code, levels, pictures and sounds (3620 to 3627).
- An engine feature the table doesn't name: the design marks it "the
  example's own code", or leaves it out.

**Estimated size:** about 500 lines (the design 380, `en.ron` 120).

## Implementation steps

1. Read 3601, 1127, 3618 and the tickets in the table (their formats and
   limits).
2. Write the pitch, the map and the course of a play; ask Nick for the
   sign-off (`ask-nick`).
3. Write the rest, and `en.ron`.
4. Check each of 3620 to 3627 against the design, and correct their scope
   where the design settles it differently.

## Acceptance criteria

- [ ] `DESIGN.md` has every section of the Scope, and each number in a
      table is marked a first guess.
- [ ] The map has 10 to 14 rooms, and each exit names the ability it asks
      for or says none.
- [ ] Every name and player text is a key in `en.ron`.
- [ ] A fresh reader checks the names, the foes, the abilities and the
      look, and finds none taken from an existing game.
- [ ] Nick's sign-off is quoted in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

None (a design and a text file). `en.ron` parses, which 3620's tests check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

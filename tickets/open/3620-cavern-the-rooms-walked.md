---
id: "3620"
title: "cavern can be walked from its first room to its last: the rooms as Tiled maps in plain tiles, joined by their exits, with the camera held to each room"
type: feature
milestone: "Engine: examples"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3619", "1127", "2124"]
nick_input: none
completed:
---

# 3620 — cavern can be walked from its first room to its last: the rooms as Tiled maps in plain tiles, joined by their exits, with the camera held to each room

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.8): this release's demo is a side-view exploration game.

## Context

The second step of `cavern` (3619, `examples/cavern/DESIGN.md`): the whole
cave can be walked, in plain tiles and boxes, before anything is drawn or
fights back. A layout that is dull or broken is found while it is cheap to
change.

It builds on 1127, done first: its `camera.ron`, its use of 2360's tile
layers and its `Thing` enum read with 2232's `things::read` are copied
from there. Through 1127 it has 3618's controller, 1120, 1122, 1123, 1124
and 2362.

## Nick input

None.

## Scope

**In:** a workspace member `examples/cavern`, laid out as `examples/trails`
is (rules apart from screens).

- **The rules:** a `TickSim` with the player on 3618's controller, the room
  the player is in, and which rooms were seen. Every ability is on, behind
  one field of the state (3621 makes them found).
- **The rooms:** the design's rooms as Tiled maps in plain tiles. An exit
  is an object naming a room and an entrance there. A room is its own file,
  loaded when it is entered.
- **The camera:** 2362's `Rooms` from each map, sliding or cutting between
  rooms as the design says.
- **The tools' `check`:** every exit names a room and an entrance that
  exist, and the way back leads home; every room has an entrance; the
  things pass `things::check_under`.
- **A stage a person can play:** `cargo run -p cavern`, and the web build,
  which starts in the first room.

**Out (do not do):**
- Finding abilities, the map screen and saves (3621); foes (3622); the
  boss (3623); pictures and sounds (3624); lights and particles (3625); a
  title and the site's card (3626); touch (3627).

**Estimated size:** about 1,300 lines (code 550, tests 350, data and docs 400).

**Split:** past 1,000 lines, split off the rooms past the first six into a new ticket, which 3621 then waits for too.

## Implementation steps

1. The crate, the state and one room.
2. Exits, entrances and the camera between two rooms.
3. The rest of the rooms, and the tools' `check`.
4. The recorded walk and the web build.

## Acceptance criteria

- [ ] A recorded input walks from the first room to the boss's room and
      back, and replays to the same hash natively and on wasm32.
- [ ] `cargo shuyi check` fails on an exit to a room that isn't there,
      naming the map and the object (a test).
- [ ] The camera never shows outside the room the player is in, but while
      it slides (checked on `Camera::dump()` lines of the recorded walk).
- [ ] The web build plays in the browser pane.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: exits and entrances, entering a room at each side.
- Integration: the recorded walk and its replay; the tools' `check`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

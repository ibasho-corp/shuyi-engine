---
id: "3603"
title: "delve's world rules, part one: the town and the floors, moving through the labyrinth, characters, parties of players, what each player sees, and the loop that reshapes the deep floors"
type: feature
milestone: "Engine: examples"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3601", "2631", "2632", "2635", "2741", "2742", "2744", "2745", "2747"]
nick_input: none
completed:
---

# 3603 — delve's world rules, part one

## Context

- Nick's decision of 2026-11-28 (`docs/decisions.md`) and delve's design
  (3601, `examples/delve/DESIGN.md`).
- This ticket creates `examples/delve` and its pure rules: a
  `WorldRules` (2631) of a town and the floors under it, with players'
  characters, parties, moving, views (2632) and the loop. Battles,
  encounters, items, abilities and shops are part two (3604). The screens
  are 3605.
- What it builds on:
  - 2631 and 2632: `WorldRules` (`arrive`, `depart`, `check`, `apply`,
    `step`, `view`, `hash`), `PlayerId`, `Audience`, `Patchable`;
  - 2741: `CrawlMap` (cells, edges, doors, specials as data, the
    `crawl-ron` format), `Explorer { floor, pos, facing, effects }`, and
    `CrawlRules: TurnRules` for one explorer's moves; delve holds one
    `Explorer` per party and calls 2741's move functions for it;
  - 2742: `CrawlView::build(map, explorer, shape, things)`, whose
    `things` show other parties in seen cells;
  - 2744: the automap's `Seen`, which stands beside the `Explorer`: delve
    keeps one per character, calls `Seen::mark` for each party member
    after a move, and `Seen::forget` for each floor the loop reshapes;
  - 2745: `Party`, `PartyConfig { max }`, `Sheet`, `SheetDef`;
  - 2747: `MakeRules`, the making of a character from choices and the
    seed;
  - `shuyi-procgen`: 2119 adds rooms with corridors on a grid of cells,
    which the deep floors are made from (the clause in the Scope).
- Its nearest relatives are `examples/snake` and `examples/trails`
  (their layout, tests, `shuyi.ron`, goldens).

Amended 2026-12-22 (audit): the deep floors use 2119's rooms where they
are there, since 2119 is no longer parked.

## Nick input

None.

## Scope

**In:** a workspace member `examples/delve`, laid out as trails, with a
`world` feature (the rules, pure, built by the client and the server
alike) and `window` (the screens, 3605) as trails' `room` and `window`.

- **`files/`**: the fixed first floor as a `crawl-ron` map (hand-made to
  3601's design), `world.ron` (`delve::world::Tuning`: the cycle's
  length in steps, respawn timers, party size 6, the view's shape, steps
  a second), the callings as 2745's `SheetDef` and 2747's making
  choices, and `en.ron` from 3601.
- **`src/world.rs`**, pure, `#![deny(clippy::float_arithmetic)]`:
  - `struct Delve`, `impl WorldRules for Delve`, `STEPS_PER_SECOND = 4`
    (a test checks it equals `world.ron`'s);
  - **places:** `Town(TownPlace)` (the hall, the inn, the shop, the
    temple: menus) and `Floor(n)` (cells);
  - **characters:** a player's first visit makes no character; the hall
    makes one with 2747's rules (a name unique in the world, checked
    case-insensitively; refused `NameTaken`). One character per account
    (the decision's "one character"). `Player` (2631's kept state) is
    the character's sheet, place, automap and gold;
  - **parties:** `Invite(name)`, `Accept`, `Decline`, `Leave`, `Kick` (by
    the leader), `Lead(name)`; at most six; formed in town or in one
    cell; a blocked pair (2635's `blocked`) can't share a party. A party
    of one is every lone character. Only the leader's moves move the
    party; the others follow. A member who departs (2631's `depart`)
    leaves the party, and their character stays where it stood, out of
    the world until they come back (then they rejoin alone, in town if
    their party left the floor);
  - **moving:** the leader's `Step`, `Turn`, `Open`, `Search`, `Use
    stairs` through 2741's moves on the party's `Explorer`; stairs up
    from floor 1 return to town;
  - **seeing:** `View` (with `Patchable`, 2632): the place; on a floor,
    the `CrawlView` from the party's explorer with other parties as
    things; the party's members (names, pools, conditions); the
    character's own sheet; the automap of the current floor (only what
    this character has seen); the cycle's name and steps until it
    turns. Nothing of a cell the party can't see, of another party's
    numbers, or of a chest's contents;
  - **the loop:** every `cycle_steps`, the deep floors (2 to N) are made
    again from a seed drawn from the world's `SimRng`
    (`src/world/floors.rs`): a grid of open and solid cells with rooms
    and corridors, turned into a `CrawlMap` floor (an edge between an
    open and a solid cell is a wall), then doors, and stairs in the
    rooms. Every open cell of the finished floor is reachable from its
    stairs up, doors included (a property test). A party on a reshaping
    floor moves to the new floor's stairs up; the automaps of reshaped
    floors are cleared. The fixed floor never changes;
  - **events** with their audiences: a party member's steps to the
    party; someone entering or leaving the town to those in it; the
    cycle's turning to all.
- **Offline:** `delve::offline::Offline` runs a `World<Delve>` in the
  same process with one player and `bots` other characters that walk
  the fixed floor (a bot is a few lines of the example's own code over
  `legal` moves, as trails' bots are the game's), through
  `MemoryNetwork` and `WorldClient` (2632), so the client (3605) plays
  the same path offline as online.
- **Tests:** rules tests for each command and refusal, parties of one
  and six, the loop; goldens (`tests/golden/delve.ron`: 1,000 steps with
  20 bot characters; CI's `determinism` job on wasm32); a long run
  (`long/`, as trails').
- **Either order with 2119:** if 2119 is done, delve turns on the
  `shuyi-procgen` module and `floors.rs` calls its `rooms`, whose open
  cells are one region already (`repair` only if delve changes the cells
  after); if not, `floors.rs` makes the rooms and corridors itself, and
  2119 replaces that part with its `rooms`.

**Out (do not do):**
- Battles, encounters, monsters, items, gold earned, death, the town's
  services (3604).
- Screens and pictures (3605, 3602).
- The server binary (3606), chat (3606 wires 2635 in).

**Estimated size:** about 1,500 lines (code 800, tests 550, data 150).
With 2119 done, about 200 to 300 fewer (an estimate).

**Split:** past 1,000 lines, split off the loop (making the deep floors,
reshaping and its tests: `floors.rs`) into a new ticket that
3604 then also waits for; until then delve has the fixed floor only.

## Implementation steps

1. Read `examples/trails` (its features, `room.rs`, offline, tests) and
   the engine pieces listed above.
2. The crate, its features and `files/`.
3. Places, characters and the hall.
4. Parties.
5. Moving and seeing; the `View` and its patch.
6. The loop and `floors.rs`, on 2119's `rooms` if it is done.
7. `Offline` with bots; goldens, long run, README.

## Acceptance criteria

- [ ] A character is made in the hall; a second character of the same
      account and a taken name are refused.
- [ ] Six characters form a party; a seventh is refused; a blocked pair
      is refused; a party of one goes down and back up alone.
- [ ] Only the leader's moves move the party; a member's `Step` is
      refused `NotLeader`.
- [ ] A player's view bytes hold nothing of a cell out of sight nor of
      another party's sheets (a test reads them).
- [ ] After `cycle_steps`, floors 2 and deeper differ, every open cell
      of each is reachable, a party on one stands on its stairs up, and
      the fixed floor is byte-for-byte the same.
- [ ] A departed member's character is out of the world and comes back
      on their return, in town if their party left.
- [ ] `Offline` with 20 bots plays 1,000 steps to the golden hash, on
      wasm32 too.
- [ ] `cargo xtask check-layers` passes; `world.rs` denies float
      arithmetic.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not (2871).
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (2870).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `src/world/tests.rs`, `src/world/floors/tests.rs`.
- Property (proptest): random commands from 30 players over 500 steps
  never panic; every open cell of a finished floor, doors placed, is
  reachable.
- Golden and long run as above.

## Completion notes

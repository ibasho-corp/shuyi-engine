# Top-down grid, with turns

- **Covers:** `perspective/top-down-grid`, `kind/tactics`, `time/turns`
- **Status:** ready
- **Tickets:** 2787

A board seen from above, cut into square tiles, where the game waits for
the player: tactics, board games, puzzles, a roguelike's moves. The
player picks a piece and a tile, the rules answer, and nothing moves
between turns. It is the direction the engine builds first.

## What starts it

The engine's template, with the perspective `top-down-grid`, the
default, or its `grid` short name:

```bash
shuyi new my-game --no-input --perspective top-down-grid --name "My Game"
shuyi new my-game --template grid --name "My Game"
```

Both make the same game. The other answers it takes are the catalog's
defaults (`--kind tactics`, `--online none`, `--targets desktop,web`;
[`templates.md`](../templates.md#the-wizards-questions)).

It writes the game's rules in a crate of their own,
`crates/rules/src/lib.rs`, the stage's map,
`crates/game/files/stage.map`, and the stage's screen,
`crates/game/src/stages/top_down_grid.rs`, with a bot, records and the
tests that replay them. The `shuyi-new-game` skill walks through it, and
the `shuyi-stage-grid` skill grows the stage.

## What it uses

All of it is in the default engine: no module to turn on.

- **The rules**, in the game's rules crate over
  [`shuyi-core`](../../crates/core/): `TurnRules`, the state, the
  commands it takes and the events they make. The same seed and the same
  commands always play the same game, so tests, bots and replays rest on
  the rules alone.
- **The grid kit**, in `shuyi_core`: `Grid`, `Pos`, `Dir` and `TileSet`
  (`grid`); where a piece can go on a budget and the cheapest path there,
  `reachable`, and how far every tile is from a goal, `flow_field`
  (`path`); the tiles each piece can strike, and the danger at a tile
  (`threat`).
- **Four-way or eight-way.** Pieces step four ways by default. A game
  that moves eight ways, as a king does, passes `Topology::Square8` to
  `reachable_on` and `flow_field_on`, with its `Diagonals`: the weights
  of a straight and a diagonal step (`Diagonals::OCTILE`, 10 and 14, or
  `Diagonals::KING`, 1 and 1) and whether a diagonal may cut a wall's
  corner (`Corners`). `Topology::step_weight` checks a single move
  against the same rule. To walk from one tile to another in one call,
  `find_path` runs an A\* and stops at the goal; its `PathOptions` pick
  the topology, and with `with_partial(true)` a goal out of reach gives
  the path to the nearest tile instead of none. The grid kit's screen
  still draws and steers four-way steps (ticket 2374).
- **Zones of control.** `reachable_with_stops` takes which tiles end a
  move when entered, and `walk_cost` checks a path the player draws tile
  by tile: its cost, or the step where it goes wrong and why.
- **One-way steps.** A one-way passage or a ledge is a rule for each
  step, `(from, to)`, which the `_by` forms take (`reachable_by`,
  `flow_field_by`, `find_path_by`, `walk_cost_by`).
- **Who could strike here.** `ThreatPlanner` answers it for a piece on
  each tile the cursor visits, and `ThreatAreas` for every piece where it
  stands, with all the danger in one `union`. Each foe is searched once,
  and again only when the piece would be in its way. The game's own search
  says how a foe moves.
- **Timers in turns**, `Countdown` and `Every` (`timer`): a foe that waits
  two turns, a door that opens every third.
- **Bots** that play the rules to the end (`bots`): a random one, a
  rollout bot, a planner of a whole turn, playtests and an autobalance
  search. The `shuyi-balance-bots` skill uses them.
- **The map**, a `.map` text file, read by
  [`shuyi-assets`](../../crates/assets/)
  ([`docs/formats.md`](../formats.md)).
- **The screen**, in [`shuyi-ui`](../../crates/ui/): the grid
  kit's `MapScene`, which the rules' state builds and a skin paints, in
  glyphs or tiles.

The rules in a few lines: where a piece on the top-left tile can go with
eight steps to spend, around a wall, and a foe that waits two turns.

```rust
use shuyi::core::{Countdown, Pos, reachable};

// A 5 × 3 room; the wall stands on (2, 0) and (2, 1).
let wall = |p: Pos| p.x == 2 && p.y < 2;
let reach = reachable(5, 3, Pos::new(0, 0), 8, |p| (!wall(p)).then_some(1));

// Round the wall by the bottom row: eight steps, nine tiles.
assert_eq!(reach.cost(Pos::new(4, 0)), Some(8));
let path = reach.path_to(Pos::new(4, 0)).unwrap();
assert_eq!(path.len(), 9);
assert!(path.iter().all(|&p| !wall(p)));

// The foe waits two turns, then acts.
let mut wait = Countdown::new(2);
assert!(!wait.advance(1));
assert!(wait.advance(1));
```

## What looks related, and isn't for it

- **`TickSim` and fixed ticks** (`shuyi_core::tick`): a world that moves
  on its own, a fixed number of steps a second. A turn game never needs
  it; a grid in real time does: see *In real time* below.
- **The `shuyi-stage-field` skill**: a real-time stage. On a grid it is
  ready, and is the other way to run this board; off the grid it is
  parked.
- **`shuyi-physics`** (parked, ticket 1128), and the movers
  and collision kit: bodies that slide and bounce in a free world, for
  [top-down free](top-down-free.md) and [side view](side-view.md). A
  piece on a grid steps from tile to tile.
- **Floats and `dt`.** The rules never read the clock or a float: a turn
  is a command, and a timer counts turns.
- **The other grids.** [Isometric](isometric.md) draws a square grid at an
  angle, and [hex grids](hex-grid.md) have six neighbours; neither is
  built, and this kit's paths step in four directions.

## Which example to read first

[Hello, Grid](../../examples/hello-grid/README.md): a title menu, a
scene, and a 12 × 10 stage where you walk your piece to the goal while a
foe steps toward you, with its rules over `TurnRules` and `Sides`, a bot,
a playtest, an autobalance search and the tool contract. Then the book's
project, a box-pushing puzzle built step by step
([`site/tutorial/`](../../site/tutorial/)).

## In real time

A grid can also step in real time, and that is built: a snake, a
falling-block puzzle, a maze chase. One is [Snake](../../examples/snake/README.md)
([ADR-0148](../adr/0148-a-grid-stage-may-run-in-real-time.md)): its rules
are a `TickSim` timed in steps with `shuyi_core::timer`'s `Every`, never
with `dt`, stepped by `TickDriver` and drawn through `MapScene` as a turn
stage is. [Trails](../../examples/trails/README.md) steps eight seats,
seven of them bots, and moves its riders at a speed of its own: a
`TickSim` of one round moves every rider a cell a step, and another,
stepped 60 times a second, latches the player's turns, fills the bots'
seats and steps the round every few steps; its skin paints each cell in a
picture of 6 × 6 pixels. A turn game times its rules in turns, with the
same `Countdown` and `Every`.

Start one from the `blank` template, read Snake, and follow the
`shuyi-stage-field` skill's *Steps*:

```bash
shuyi new my-game --template blank --name "My Game"
```

A template part that writes the stage too is ticket 2787's.

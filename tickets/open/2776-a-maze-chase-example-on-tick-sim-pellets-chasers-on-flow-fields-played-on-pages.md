---
id: "2776"
title: "A maze chase example on TickSim: pellets, chasers on flow fields and power pellets, played on Pages"
type: feature
milestone: "Engine: real time"
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2739", "2787"]
nick_input: none
completed:
---

# 2776 — A maze chase example on TickSim

> **For 0.4.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.5): the tower-defense example (2796) needs it.

## Context

Nick asked on 2026-10-26 for an A/B against Bevy: how easily, and in how
many lines, an agent makes a Pac-Man-style game in each engine, hosted
on Pages ([`docs/decisions.md`](../../docs/decisions.md), 2026-10-26).
That is 2562. It needs, on Shuyi's side:

- **a reference solution**, this ticket, which proves the task can be
  done on the engine's tick path and gives the eval (2524) something to
  grade, as snake (2739) does for its task;
- **the task as data**, `evals/tasks/maze-chase.ron`, which 2562 runs
  through an agent in each engine: 2572.

On 2026-10-30 Nick unparked the demo chain ("we need better demos",
`docs/decisions.md`): this example is its second game, after snake. The
eval task was split out of this ticket then, so the game plays on Pages
without waiting for the eval (2524) and the tickets before it.

A maze chase is the next arcade game after snake on a real-time grid:
2739's ADR names "a maze chase on a grid" among the games a grid tick
stage serves. It adds what snake lacks: actors that chase the player
(`shuyi_core::path::flow_field`, `crates/core/src/path.rs:118`), modes on
a timer (scatter, chase, frightened), and a player who turns early at a
corner because the turn is held (the input rule of 2137's driver).

**Not Pac-Man** (the 2026-10-26 rule): the example takes no name,
character, maze layout, sound or art from it. Its maze is drawn for this
example, its chasers are named by colour, and it is called "Maze Chase".
Nothing comes from Visions of Shuyi either (`AGENTS.md` rule 4).

**A tick game can be playtested.** 2164 (done) added pilots for tick
games and `PlaytestPlan::ticks`. Snake uses them
(`examples/snake/src/tools.rs`, `playtest.ron`): over seeds 0 to 19 its
lookahead pilot eats a median of 15 and its random one 1.

Amended 2026-12-22 (audit): the maze chase gets a playtest as Snake's and a
test that every pellet can be reached, and it says how a chaser uses 4318's
next step without reversing.

## Nick input

None. When it unparks is his call (above).

## Scope

**In:**
- **`examples/maze-chase`**, a game made from the arcade template part
  (`cargo shuyi new --template arcade`, 2787),
  then changed, so its lines over the template are counted the same way.
  - **the rules**, a `TickSim` (2137) in tile coordinates
    (`shuyi_core::grid`):
    - the maze is `files/maze.map` (the grid template's map format):
      walls, pellets, four power pellets, a pen in the middle and a
      tunnel through both side walls;
    - the runner moves a tile every `runner_period` steps (`Every`,
      2115) while its direction is open, and keeps the last held
      direction until a wall stops it. A direction held before a corner
      turns there: the turn is kept until it can be taken;
    - eating a pellet scores 10, a power pellet 50 and turns the
      chasers frightened for `fright_steps`;
    - four chasers leave the pen one after another. In chase mode each
      steps along a `flow_field` toward its own target tile: the runner,
      a few tiles ahead of the runner, a tile mirrored from another
      chaser, or the runner when far and its home corner when near.
      Scatter mode sends each to its home corner. The modes follow a
      table of steps in `files/tuning.ron`. Chasers never reverse except
      when the mode changes. Frightened ones pick a free direction with
      `Rng::roll_below` from the run's seed; eaten ones return to the
      pen and score 200, 400, 800, 1600;
    - a chaser on the runner's tile, not frightened, costs a life;
      three lives; every pellet eaten clears the level, and the next
      level is faster by the tuning's table;
    - events: `Ate`, `Powered`, `Caught`, `ChaserEaten`, `Cleared`,
      `GameOver`; `hash` is `state_hash`;
    - the numbers (periods, fright steps, the mode table, scores) are a
      `Tuning` in `files/tuning.ron`, read with `shuyi_assets::ron::Ron`.
  - **the screens:** a title, the stage, a pause menu on `Cancel`, and a
    game-over screen with the score that starts again on `Confirm`,
    built as snake's are, through 2137's driver and a `MapScene`.
  - **the actions:** `Up`, `Down`, `Left`, `Right`, `Confirm`, `Cancel`,
    as snake's. Nothing names a key (the `input-actions` skill).
  - **the tools** (`src/tools.rs`): a `GameTools` as snake's, with a
    session whose scene has the runner, the chasers and their modes, the
    pellets left, the score, the lives and the step, and `replay`
    through `ticks`.
  - **the playtest**, as Snake's: a random pilot and a lookahead pilot,
    the pellets eaten and the score measured, and a `playtest.ron` whose
    check is that looking ahead eats a higher median of pellets than
    tapping at random. The numbers it checks are measured here, and its
    comment says over which seeds. **Either order with 4042:** if 4042 is
    done, build the entrants from its parts (`PilotEntrant`, `Measured`);
    if not, write them as Snake does (4042 moves them).
  - the targets snake lists, a frame the Playdate fits, the font copied
    as snake's is (with its `THIRD_PARTY_ASSETS.md` row), and a README
    in hello-grid's form with the lines of its own code.
- **Tests of the example** (`tests/it/`), as snake's:
  - a Harness playthrough of seed 1 through actions only: eat a pellet,
    eat a power pellet, eat a frightened chaser, lose a life, and start
    again from the game-over screen;
  - a turn held before a corner is taken at the corner, in frames of
    1/30 s as in frames of 1/60 s;
  - with no input for one second of play, every actor is on the same
    tile in frames of 1/30 s as in frames of 1/60 s;
  - replay: the playthrough's `TickRecord` through the contract's
    `replay`, with no difference, and a golden table in 2116's form
    checked in CI's `determinism` job;
  - a property test: random inputs for 3 000 steps never panic, no
    actor is ever inside a wall, and the pellets never grow;
  - every pellet of `files/maze.map` can be reached from the runner's
    start, by a flood fill over the steps the runner may take, the tunnel
    among them;
  - `frame-png` pictures: the start, and the first frightened chasers;
  - `cargo shuyi check`, `check --target all` and `check-keys` pass.
- **CI and Pages:** the `wasm` job and `pages.yml` loop over every
  example with a `web` section (2739), so the example plays beside snake
  on Pages with no workflow change: it needs its card,
  `site/content/examples/maze-chase.md`. **From 2739 (done):** CI's
  `export` job exports Hello, Grid alone; 3536 adds a job,
  `export-games`, for snake and trails and makes the checks take any
  game, after which this example can join that job.

- **Either order with 4318:** if 4318 is done, a chaser's next tile and
  its turns come from 4318's calls (`flow_steps_on`'s `next`), except
  where that tile would reverse it: there it takes the open neighbour
  with the least cost to enter plus distance; if not, write them here
  and 4318 moves them. (Chasers here never reverse except when the mode
  changes, and `next` knows no such rule.)
- **Either order with 2163** (Reach in a tick game; written 2026-11-28 from the analysis of other engines): 2163 builds beside this ticket and its scope says what it takes from here. If 2163 is done, build on what it added where the two touch the same code, and don't make a second copy of it; if not, nothing to do (2163 does its part when it lands).

**Out (do not do):**
- The eval task, `evals/tasks/maze-chase.ron`: 2572.
- The Bevy side and the comparison: 2562.
- A pilot that plays well: the engine's two are enough for the check.
- Sound: the A/B (2562) measures the game without it. A follow-up
  ticket may add it once the example lands.
- Any engine API the example finds missing: write it as a ticket
  (`write-ticket`), open if this example needs it and parked if not
  (2026-10-30), and note the lines it would
  save in the completion notes.

## Implementation steps

1. Make the game with `cargo shuyi new --template arcade --name
   maze-chase` into `examples/maze-chase`, and note its lines before any
   change.
2. Draw `files/maze.map` and write `files/tuning.ron`.
3. Write the rules (`src/rules.rs`) and their unit tests, the chasers'
   targets one function each.
4. Write the screens, the tools with the playtest, and the README.
5. Write the Harness tests, the golden record and the pictures.
6. Run the `run-gates` skill.

## Acceptance criteria

- [ ] `examples/maze-chase` builds for the desktop and the web and plays
      on Pages.
- [ ] The maze, the names and the art are the example's own (the
      2026-10-26 rule); the PR says so.
- [ ] Every test under *Tests required* passes, the golden record in the
      `determinism` job among them.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `cargo shuyi playtest` passes on the example, and `cargo shuyi
      replay` of a record it wrote agrees at every step.
- [ ] The README states the example's lines over the template.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: each chaser's target tile, the mode table, a held turn at a
  corner, the tunnel, scores, lives, every pellet reachable.
- Property: random inputs for 3 000 steps (above).
- Snapshot / integration: the Harness playthrough, the 1/30 s and
  1/60 s runs, the replay and its golden table, the `frame-png`
  pictures, `cargo shuyi check` and `check --target all`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

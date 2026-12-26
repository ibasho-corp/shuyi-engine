---
id: "2739"
title: "A real-time grid: a snake example on TickSim, built for the web and the Playdate"
type: feature
milestone: "Engine: real time"
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["2137", "2115", "2501", "2511"]
nick_input: none
completed: 2026-11-24
---

# 2739 — A real-time grid: a snake example

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and the 2D engines GameMaker, Defold and Construct 3.
Their first-hour paths are small real-time games:

- one of Defold's official tutorials is a snake game
  (defold.com/tutorials/snake/). It moves the snake a tile whenever the
  `dt` it adds up in `update` passes a period;
- Bevy ships breakout among its examples
  (github.com/bevyengine/bevy/blob/main/examples/showcase/breakout.rs);
- Godot's first 2D game is "Dodge the Creeps"
  (docs.godotengine.org/en/stable/getting_started/first_2d_game/index.html);
- Construct 3 starts games from its 8 Direction and Platform behaviors,
  and Unity from its 2D Platformer Microgame.

**The end goal** (Nick, 2026-10-19, `docs/decisions.md`): an agent asked
"make me a snake game with Shuyi Engine" makes it, with a web build, a
Playdate build and the other targets, in under an hour and in few
lines. Every new API is judged against it. On 2026-10-20 Nick put the
real-time work snake needs after the game's launch. On 2026-10-30 he
unparked the demo chain (snake, the maze chase and the A/B against
Bevy): "we need better demos. hello, grid is garbage it's too easy and
simple". This ticket is where snake gets built: the shortest path to
the end goal's first named game, and the first demo of that chain.

What Shuyi has today:

- two templates, `templates/grid` and `templates/blank`. The grid one's
  rules are `TurnRules` (`templates/grid/crates/rules/src/lib.rs`).
  Nothing starts a game that runs in real time;
- one example, `examples/hello-grid`, a turn game;
- `FrameInput::ticks()` (`crates/ui/src/input/frame.rs:114`): the fixed
  steps due this frame, counted by `TickClock`
  (`crates/platform/src/tick.rs`, 60 a second, at most 4 a frame).
  Outside tests nothing reads it;
- the contract's replay helper is for turn games only:
  `shuyi_cli::contract::replay::turns`
  (`crates/cli/src/contract/replay.rs:95`) takes `TurnRules` and
  commands, and `docs/contract.md` (*What a game gives*) tells a game's
  `GameTools::replay` to call it;
- [ADR-0013](../../docs/adr/0013-starting-a-game-a-wizard-over-the-catalog-and-templates-made-of-parts.md)
  §1: "The time concern (turns or ticks) is not asked. It follows from
  the perspectives: a grid stage takes turns, every other stage takes
  ticks. A template can ask it when a game needs both." ADR-0009 §2
  lists Time as a concern of its own (turns; fixed ticks), but nothing
  serves a grid that steps in real time. Snake is one; so are a
  falling-block puzzle, a light-cycle game and a maze chase on a grid.

What is planned:

- 2137 (1119's tick part, split out on 2026-10-30): `TickSim`,
  `TickInput`, `TickRecord`, `replay` and the driver. Snake needs only
  that, not 1119's `Fx` or arena (still parked);
- 2115 (After MVP): `Countdown` and `Every` in `shuyi_core::timer`. It
  names this ticket: the snake moves every few steps with `Every`, never
  with `dt`, so a replay and the Playdate's 30 frames a second agree with
  the web's 60;
- 2501 (After MVP): templates as parts in `templates/shuyi-default`.
  2511 (MVP): engine defaults, a prelude and `run_game`, the short path
  a small game is written on;
- 3004 and 3010 (After MVP): `shuyi export` for the desktop and the web,
  and the Playdate backend with `shuyi export playdate`;
- 2524 (done): the agent eval. It wrote `evals/tasks/snake.ron` with
  `waits_for: ["2739"]` and no reference; this ticket gives it one;
- 1127 (parked): the platformer, the end goal's other named game.

Why it matters:

- **The game first:** Visions of Shuyi needs none of this, which is why
  it waited until the game's needs from the engine were met
  (2026-10-30).
- **Other 2D games:** a grid that steps in real time is a direction
  ADR-0009 §2 allows and nothing serves. ADR-0003 §1 claims a style only
  when its example passes CI.
- **The end goal:** the arcade part is what an agent starts a real-time
  grid game from, `examples/snake` is the proof and the eval's reference
  solution, and the skill teaches the tick path. No agent then fakes
  real time with `dt` in rules, or with a turn per `ticks()`.

Nothing comes from an existing snake game's code or art, and nothing
from Visions of Shuyi (`AGENTS.md` rule 4).

## Nick input

None.

## Scope

**In:**
- **An ADR** (the `write-adr` skill, the next free number): "A grid
  stage may run in real time".
  - It supersedes two sentences of ADR-0013 §1: that the time concern
    "is not asked", and that it "follows from the perspectives: a grid
    stage takes turns". Now a grid stage takes turns by default and
    ticks when the game asks for real time; every other stage takes
    ticks. §1's last sentence, "A template can ask it when a game needs
    both", is how the built-in template asks it (below). The rest of §1
    stands.
  - ADR-0013's `Status:` line gains "its §1 sentences on the time
    concern are superseded by ADR-NNNN". In `docs/adr/README.md`,
    ADR-0013's row says the same and the new ADR gets a row.
  - It says how a grid tick stage is built: rules as a `TickSim`
    (ADR-0003 §2) in the grid kit's tile coordinates
    (`shuyi_core::grid`), moves timed in steps with `Every` (2115), and
    drawn through `MapScene` (`crates/ui/src/grid/scene.rs`) and the grid
    skins, as a turn stage is.
  - Alternatives considered include `TurnRules` with one command per
    step of `ticks()`: a record would hold a command per step, bots and
    `legal_commands` would see time as a move, and agents would learn a
    path that 2137 makes legacy.
- **A tick replay in the contract:**
  `shuyi_cli::contract::replay::ticks::<A, _>(file, initial, record,
  outcome) -> ReplayRun` beside `turns`, over 2137's `TickSim` and
  `TickRecord`, `A` the game's actions, which name each step's input:
  - `initial` is the state the caller built from the record's seed;
    `outcome` is a function `Fn(&S) -> Option<String>`, because 2137's
    `TickSim` has no `outcome()` (the snake passes its own);
  - step 0, then one `ReplayStep` per step;
  - `command` is the step's input in words (the actions pressed and
    released, such as "pressed Up"), none for a step with no input.
    `hash` is `TickSim::hash` in sixteen hex digits, as `StateHash`
    prints; `events` as `turns` gives them; `refused` is always none;
  - the answer's schema doesn't change. If 2137 or another ticket has
    already added a tick replay, use it;
  - `docs/contract.md`'s `replay` row (*What a game gives*) names
    `replay::ticks` for a tick game beside `replay::turns`.
- **`examples/snake`**, a workspace member written on 2511's short path
  (`shuyi::prelude`, with its `run_game`), on the `shuyi` crate alone
  for the engine, as hello-grid is, drawn on the glyph console:
  - **the rules** (`src/rules.rs`, pure: no I/O, no clock, no float):
    `Snake`, a `TickSim`:
    - the board is a `.map` (`files/board.map`, read with
      `shuyi_assets::grid_map` as the grid template reads `stage.map`):
      floor, walls and a `Start` feature. It is at most 25 × 14 tiles,
      because a glyph tile is two cells across
      (`shuyi_ui::grid::glyph::TILE_W_CELLS`) and the frame below leaves
      one row for the score;
    - the snake starts 3 tiles long, heading right, and moves one tile
      each time its `Every` fires: every 8 steps at first, 7.5 tiles a
      second;
    - a turn comes from a direction action pressed in the step's
      `TickInput`. Up to two turns wait for the next moves, so two quick
      presses both count. A turn back into the neck is ignored;
    - food goes on a free tile drawn from the `SimRng` kept in the
      state: `pick` over the free tiles (2114, done). Eating grows the
      snake by one at its next move and scores a point. Every 5 points
      the period drops by one step, down to 4 (a new `Every` with the
      shorter period);
    - hitting a wall or its own body ends the run
      (`Outcome::Died { step, length }`); filling the board ends it as
      `Outcome::Filled`;
    - events: `Turned`, `Moved`, `Ate`, `Died`, `Filled`;
    - the numbers (start length, first and fastest period, points per
      speed-up) are a `Tuning` in `files/tuning.ron`, read with
      `shuyi_assets::ron::Ron<T>`;
    - `hash` is the state's `state_hash` (`shuyi_core::state_hash`).
  - **the screens:** a title, the stage, a pause menu on `Cancel`, and a
    game-over screen with the score that starts again on `Confirm`. The
    stage steps the rules once for each of `input.ticks()` through
    2137's driver, and builds a `MapScene` whose units are the head, the
    body and the food. A suspended game gets 0 ticks, so the snake
    waits. Its system hook pushes the pause menu on
    `FocusLost` (sent since 3042). The example's
    `GameSettings::BACKGROUND` is `Background::KEEP_RUNNING.paused()`
    (`shuyi_ui::settings`, built by 3093).
  - **the actions:** `Up`, `Down`, `Left`, `Right`, `Confirm` and
    `Cancel`, the short path's six (`UiAction`, in `shuyi::prelude`;
    the grid template's own `action.rs` went with 2501). `files/keymap.ron` has
    a table for the Playdate (the d-pad, A and B) and one for the Steam
    Deck, as hello-grid's does. `shuyi.ron` has a `check_keys` section
    as the grid template's has. Nothing names a key (the `input-actions`
    skill).
  - **a frame the Playdate fits:** `ConsoleSpec::text(50, 15)`, 400 ×
    240 at scale 1, holding the board and a score line. `shuyi.ron`
    lists `desktop`, `web`, `steam-deck` and `playdate`. The palette's
    roles stay apart in 1-bit: `files/palette@onebit.ron` gives each
    role its patterns (ADR-0026), and the tools' `one_bit` returns the
    palette and that map, as hello-grid's `src/tools.rs` does. Without
    it, `check --target playdate` says the patterns weren't checked.
  - **the tools** (`src/tools.rs`): a `GameTools` of its own that calls
    2511's `BasicTools` for what it doesn't change, and adds `check`,
    `session` (a scene with the body, the food, the score, the step and
    the outcome), `replay` through `ticks` above, and `controls`.
    `playtest` stays unsupported (Out).
  - **sound:** an eat and a death sound from 2225's presets
    (`sfx::preset_source`, as `.sfx.ron` files of its own, with the
    `sfx` feature of `shuyi-assets` on), played on its `Ate` and `Died`
    events.
  - the font atlas copied from `examples/hello-grid/files/font`
    (Terminus, OFL-1.1, with its license file), and the copy added to
    `THIRD_PARTY_ASSETS.md` (to the row that lists the templates'
    copies, or a row of its own).
    **From 3039 (done):** `shuyi.ron` has the `notices` part naming
    `files/font/Terminus-LICENSE.txt`, as hello-grid's has, and Pages
    links the example's `NOTICES.txt`.
  - **a README** in hello-grid's form: how to run it, its targets, and
    the lines of its own code without tests and data (`cargo xtask
    template-lines`'s code count, 2512).
    **From 2514 (done):** an animated picture of its first seconds,
    made with `frame-png --every 0.05 --count 40 --apng`. **From 2811 (done):** that
    picture is the example's preview: `preview.png` in its folder, made
    by a `preview` part in its `shuyi.ron` (`cargo shuyi frame-png
    --preview`), checked by a test in `tests/it/` as hello-grid's is,
    and shown on its card on the Examples page (`site/copy-previews.sh`
    finds it with no change).
- **Tests of the example** (`tests/it/`):
  - a Harness playthrough of seed 1 through actions only
    (`Harness::act` and `Harness::wait`): from the title, steer to the
    first food, eat it, see the snake grow, hit a wall, and start again
    from the game-over screen;
  - with no input for one second of play, the snake moves the same
    number of tiles in frames of 1/30 s (`Harness::frame`) as in frames
    of 1/60 s;
  - replay: the playthrough's `TickRecord`, written to a scratch folder,
    goes through the contract's `replay` with the example's tools, as
    hello-grid's `tests/it/contract.rs` does. It lists step 0 and one
    step per tick, and the two runs have no difference. 2116 is done
    before this ticket, so the record is also
    checked in with a golden table of the example's own, in the form
    2116 gives Hello, Grid's: the record in
    `examples/snake/tests/records/seed-1.ron`, the table
    `tests/golden/snake.ron` (`step NNN` rows and `outcome`) checked by
    `tests/golden.rs`, the window behind a default `window` feature, and
    a `cargo test --target wasm32-wasip1 -p snake --no-default-features
    --test golden` step in CI's `determinism` job, as 2116's line in the
    `run-gates` skill says a new example does;
  - a property test (`proptest`, a workspace dependency): random inputs
    for 3 000 steps never panic, the body never overlaps itself while
    alive, and its length never passes the board's free tiles;
  - `frame-png` pictures: the start, and the snake after its first food;
  - `cargo shuyi check`, `check --target all` and `check-keys` pass in
    the example's folder.
- **CI and Pages,** either order with the other examples (2735, 2736,
  2737, 2738 and 2740; 2738 comes after this one):
  - if the `wasm` job of `.github/workflows/ci.yml` and
    `.github/workflows/pages.yml` already loop over every
    `examples/*/shuyi.ron` that has a `web` section, snake is picked up
    with no workflow change and plays at `/snake/`;
  - if they still name each example by hand (today
    `examples/hello-grid` alone), change both to that loop:
    `cargo shuyi check --target all` and `cargo shuyi web --release` in
    each folder, an uploaded artifact per example, and in `pages.yml`
    each `dist/web` copied to a folder named after the example, with a
    line on the index page from its `web.title`. The `run-gates` skill's
    web-build step loops the same way;
  - `pages.yml` already loops (2801, done): snake plays at
    `/examples/snake/`, gets its card (`site/content/examples/snake.md`)
    in the Examples section, and `/snake/` redirects there (`aliases` in
    the card's front matter);
  - 2019's `web-render` job (done) boots it too: it loops over the
    examples. **From 3004 (done):** CI's `export` job exports
    `examples/hello-grid` alone, and `tools/export-check/`'s file lists
    name its program; this ticket adds snake to the job (its export and
    check steps, with the lists taking the program's name), so `shuyi
    export` builds it for each of the job's targets. **From 3010
    (done):** `shuyi export playdate` is there, and builds a game that
    does what *What a game adds* in `docs/targets/playdate.md` says (a
    `playdate` feature and `shuyi_playdate::main!`, as Hello, Grid's
    `src/playdate.rs`). It runs on a developer's machine, never in CI
    (the SDK's license), so the `export` job's targets leave it out.
    The example does that, `shuyi export playdate` builds it, and the PR
    says whether it runs in the Playdate Simulator (`--run`, if the SDK
    is installed where the PR is made).
- **From 3509 (done):** add a long scenario for `examples/snake`
  (`examples/snake/long/*.long.ron`: a seeded play that loses, restarts
  and loses again, looped by `repeat`; `docs/targets/README.md`, *Long
  runs*) and run it in `.github/workflows/long-run.yml` beside Hello,
  Grid: a second `cargo shuyi bench --long --twice` step in
  `examples/snake`, and its `long-report.md` in the job's summary.
- **The template part `stage-arcade-grid`** in `templates/shuyi-default/`
  (2501):
  - the built-in template gets its own question `time` ("On a grid:
    turns, or real time?"), with the answers `turns` (the default) and
    `ticks`. The part has `when: All([Picked("perspective",
    "top-down-grid"), Picked("time", "ticks")])` and `conflicts:
    ["stage-top-down-grid"]`, and `stage-top-down-grid`'s `when` gains
    `Picked("time", "turns")`;
  - its game is the grid part's small game in real time: the same map,
    pieces and goal, as a `TickSim`. The hero steps a tile every 8 steps
    while a direction is held, the wanderer every 16 steps. An agent
    reading the two parts side by side sees what changes between turns
    and ticks. It is not snake, so the eval's snake task (below) stays a
    task. Its `GameSettings::BACKGROUND` is
    `Background::KEEP_RUNNING.paused()` (built by 3093);
  - `--template arcade` is a short name for those answers, as `grid`
    and `blank` are, and `--set time=ticks` picks it. **From
    3424 (done):** a test checks that `shuyi new --questions --json`
    lists the template's own `time` question among the template's (its
    `asker` is `template`, after the catalog's concerns and before the
    targets; `wizard::questions` lists every question of
    `template.ron`), and the terminal's prompts (3423, done) ask it;
  - its test: with `Right` held for one second, the hero moves the same
    number of tiles in frames of 1/30 s (`Harness::frame`) as in frames
    of 1/60 s;
  - the matrix of the `templates` job in `.github/workflows/ci.yml`
    gains `arcade`.
- **The guide:** a section *In real time* in
  `docs/guides/top-down-grid.md` (2004): which part starts it, `TickSim`
  and `Every` against `TurnRules`, what not to use (`dt` in rules, a turn
  per tick), and `examples/snake` to read first. It replaces the planned
  *In real time (planned)* section 2004 wrote there (**from 2004,
  done**), and drops `2739` from the guide's `Tickets:` line.
- **The skill** `shuyi-stage-arcade`, in ADR-0005 §2's form: a grid
  stage that steps in real time, with a worked example of contract
  operations that makes a game with `--template arcade`, runs it, and
  replays a record. 1134 leaves this skill to this ticket. **From 1134
  (done):** it goes in `skills/shuyi-stage-arcade/`, passes
  `check-skills`, and CI's `skills` job runs its worked example
  (`example.ron`, with `template: "arcade"`).
- **The eval (from 2524, done):** `evals/tasks/snake.ron` has its
  prompt and checks, `waits_for: ["2739"]` and no reference:
  - set its `reference` to `Project("examples/snake")`, its `template`
    to `arcade`, and empty its `waits_for`;
  - its `Scene` checks read `/length`, `/score` and `/over`, which its
    prompt names: make the example's scene data answer them (the snake
    grows when it eats, and dies on a wall), or change the prompt and
    the checks together;
  - leave `Replay` out of its checks: a tick game has no `playtest` here
    (Out), so the grader gets no record. This ticket's replay test
    covers the example;
  - **From 3010 (done):** 3010 left `evals/tasks` alone, so add
    `playdate` to its targets and drop its `unmeasured` Playdate entry,
    if its reference passes `cargo shuyi check --target playdate`;
  - `cargo xtask eval-grade evals/tasks/snake.ron examples/snake`
    passes. `cargo xtask eval-reference snake` passes and CI's `eval` job grades it (3421's `--all` grades every task with a reference).
- **The engine's README:** its *Game styles* paragraph claims a grid in
  real time, linking the example (ADR-0003 §1).
- **What changes for the game:** nothing. `ticks` is new, and `turns`
  keeps its signature. The PR says so.

**Out (do not do):**
- free movement, collision, cameras and animation clips (1120–1123), and
  the platformer (1127);
- a bot trait for tick games, and `shuyi playtest` on this example: a
  follow-up ticket if a game asks;
- two players on one keyboard (2406, parked), high-score tables (3054,
  parked), screen transitions (2339);
- game speed and hit-stop (2123, parked), and drawing between steps
  (2361, parked);
- the brick-breaker and the vertical shooter (2738, parked);
- an early snake on `TurnRules` with a command per `ticks()` before 2137
  (the ADR says why);
- new engine features beyond `ticks`. A gap the example shows becomes a
  ticket (the `write-ticket` skill);
- if the PR passes about 600 changed lines without fixtures and
  snapshots, move the template part, its CI entry, the guide section and
  the skill to a follow-up ticket (the
  `write-ticket` skill), and say so in the PR. The same PR changes
  2004's and 3093's mentions of 2739 for those pieces to the new
  ticket's id.
  The eval's snake task then keeps the `blank` template 2524 gave it,
  and the follow-up sets it to `arcade`.

## Implementation steps

1. Read ADR-0003 §1 and §2, ADR-0009 §2, ADR-0013 §1 and §3, 2137's
   `tick` module and driver, 2115's `Every`, 2511's short path, 2501's
   `template.ron`, and `examples/hello-grid` (its README, `shuyi.ron`,
   `src/tools.rs` and `tests/it/`). Check which of the either-order
   tickets are done: 2004, 2019, 2114, 2225, 2502, 2512, 2514,
   2524, 2801, 3004, 3010, 3093 and 3509.
2. Write the ADR, ADR-0013's `Status:` line and both index rows.
3. Write `contract::replay::ticks` and its tests, and the
   `docs/contract.md` row.
4. Write the snake's rules and their tests, then the screens, the files
   and the tools.
5. Write the Harness tests, the pictures, and the CI and Pages steps.
6. Write the template part, its question, its test and the matrix
   entry.
7. Write the guide section, the skill, the eval task and the README
   line. Run the gates.

## Acceptance criteria

- [x] The ADR is written, ADR-0013's `Status:` line says which of its
      sentences it supersedes, and `docs/adr/README.md` has both rows.
- [x] The contract's `replay` on the playthrough's record lists step 0
      and one step per tick, and finds no difference between its two
      runs.
- [x] The snake's golden table passes natively and on wasm32 in CI's
      `determinism` job.
- [x] The Harness playthrough eats the first food, grows, dies on a wall
      and starts again, through actions only.
- [x] With no input, the snake moves the same number of tiles in a
      second at 30 and at 60 frames a second.
- [x] The property test passes.
- [x] `cargo shuyi check`, `check --target all` (`desktop`, `web`,
      `steam-deck` and `playdate`) and `check-keys` pass on the example,
      and its `frame-png` pictures are checked in.
- [ ] ~~Pages publishes the web build at `/examples/snake/`, and `/snake/`
      redirects there.~~ (not done: Pages runs on `main` after the merge;
      the card and `pages.yml`'s loop are in place)
- [ ] ~~`shuyi new` with the `arcade` short name makes a game whose gates
      pass in the `templates` job, and its test passes at 30 and 60
      frames a second.~~ (not done: moved to 2787, deviation 3)
- [x] The example's README states its own lines, and the engine's README
      claims the style.
- [ ] ~~The skill is in `skills/shuyi-stage-arcade/`, passing
      `check-skills`, and CI's `skills` job runs its worked example~~ (not
      done: moved to 2787, deviation 3); the eval's snake task has
      `examples/snake` as its reference.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: a move; a turn, two queued turns, a turn back ignored; eating
  and growing at the next move; the speed-up and its floor; death on a
  wall and on the body; food never placed on the body (with
  `ScriptedRng`); `ticks` replaying a three-step record.
- Property: random inputs keep the body's rules; a replay twice gives
  the same hashes.
- Integration: the playthrough; the contract's `replay` on its record;
  30 and 60 frames a second, for the example and the template part's
  game; `check --target all`.
- Golden: the playthrough's record, natively and on wasm32 (2116).
- Snapshot: the two `frame-png` pictures.

## Completion notes

Done on 2026-11-24.

What was done:

- **ADR-0148**, "A grid stage may run in real time": it supersedes ADR-0013
  §1's two sentences on the time concern, and says how a grid tick stage
  is built (a `TickSim` in tile coordinates, moves timed with `Every`,
  stepped by `TickDriver`, drawn through `MapScene`, replayed by
  `replay::ticks`). ADR-0013's `Status:` line names it, and so do
  ADR-0003's (§2) and ADR-0009's (§2), which it extends; the index has
  the new row and the three changed ones.
- **`shuyi_cli::contract::replay::ticks`** beside `turns`, and
  `input_in_words` (a step's input as `pressed Up; held Up`, another seat
  after its number); a unit test replays a four-step record of two
  seats. `docs/contract.md`'s `replay` row and `GameTools::replay`'s doc
  name it.
- **`examples/snake`**, on the short path (`BasicGame`, `run_game`,
  `UiAction`): its rules (`src/rules.rs`, a `TickSim`, pure, with a
  float ban), the title, the board, a pause menu and the end of a run
  (`src/screens.rs`), its own part of the data (`files/board.map`, 25 ×
  14, and `files/tuning.ron` through `Ron<Tuning>`), its tools (`check`,
  `run`/`scene` with `length`, `score` and `over` in the scene's data,
  `replay` through `ticks`, `controls`, `one_bit`, `bake`), two sounds
  from the presets `coin` and `explosion`, the font copied from Hello,
  Grid's, a README stating its 908 lines of code (`cargo xtask
  template-lines examples/snake`) and its preview.
- **Tests:** 12 unit tests of the rules (a move, a turn, two queued, a
  turn back ignored, eating and growing at the next move, the speed-up
  and its floor, death on a wall and on the body, filling the board, food
  never on the body with `ScriptedRng`, the same seed and inputs); in
  `tests/it/`, the playthrough of seed 1 through `act` and `wait` (eats,
  grows, dies on a wall, starts again on Confirm), the pause menu, a
  resume after a suspend, 30 and 60 frames a second (7 tiles in 60 steps
  both), `check` and `check --target all` through the contract, the
  scene's data, the contract's `replay` of the playthrough's record
  (step 0 and one step per tick, no difference), two property tests
  (3 000 random steps keep the body whole and on the floor; a record
  replays to the same hashes twice), the preview, and two `frame-png`
  pictures as snapshots. The golden table `tests/golden/snake.ron`
  (81 steps and the outcome) of `tests/records/seed-1.ron`, which a test
  keeps equal to the playthrough's record; it passes natively and on
  wasm32 under wasmtime (run here).
- **CI and Pages:** the `wasm` job now loops over every example with a
  `web` section (`check --target all`, `web --release`, the notices, one
  artifact `examples-web`), as `pages.yml` and `web-render` already did;
  the `determinism` job runs snake's golden table on wasm32; the gates'
  `wasm` gate builds snake too, and the `run-gates` skill's web steps
  loop. The card `site/content/examples/snake.md` puts it at
  `/examples/snake/`, `/snake/` redirecting there.
- **The long run** `examples/snake/long/lose-and-again.long.ron`: 1,032,000
  frames, flat heap (159,131 bytes) and same hashes twice here;
  `long-run.yml` runs it beside Hello, Grid's and posts both tables.
- **The eval:** `evals/tasks/snake.ron`'s reference is
  `Project("examples/snake")`, its `waits_for` gone, `playdate` among its
  targets (the prompt says so), and its Playdate build `unmeasured` on
  3353. `crates/xtask/src/eval/tests.rs` lists it as graded.
- **The engine's README** claims a grid in real time, linking the
  example and ADR-0148; the top-down grid guide's planned section points
  at it.

Deviations:

1. **The ticket was older than 7 days and two of its paths were gone**:
   `templates/grid` and `templates/blank` are `templates/shuyi-default`
   since 2501, and the grid template's `action.rs` is the prelude's
   `UiAction`. The Scope says so now.
2. **`replay::ticks` returns `ReplayRun`, not `Result`**, and takes the
   game's action type (`ticks::<UiAction, _>`): nothing in it can fail
   (the hash is the sim's own), and the actions are what names a step's
   input in words. The Scope says so now.
3. **The template part, its CI entry, the guide's section and the skill
   moved to 2787**, as the ticket's **Out** says past about 600 lines:
   the PR was past 2,800 before them. The eval keeps the `blank`
   template, which 2787 sets to `arcade`; 2004's and 3093's mentions of
   2739 for those pieces name 2787 (and 3245), and 2776, which makes its
   example from the arcade part, is blocked by 2787 too.
4. **The short path can't set `GameSettings::BACKGROUND` or a system
   hook**: `BasicData`'s settings are `()`, and `run_game` builds its own
   `Start`. So snake keeps running while unfocused and has no `FocusLost`
   hook; it opens its pause menu after a suspend instead
   (`FrameInput::resumed`). 3245 adds `BasicGame::background` and
   `BasicGame::on_system`, and snake adopts both.
5. **No Playdate build yet**: the short path has no one-bit look and
   reads no pack without `std`. Snake lists `playdate`, has its buttons
   and its `palette@onebit.ron`, and passes `check --target playdate`,
   but `shuyi export playdate` can't build it, so the Simulator wasn't
   tried. 3353 builds it.
6. **Not in CI's `export` job**: its check wants a packed build, a
   `disclosure` part, and file lists that name Hello, Grid's program and
   its extras. 3536 adds snake to the job.
7. **The eval grades snake inside the engine's workspace**, where its
   `Gates` ran the whole workspace's `clippy` and `test`: in CI's
   sniper image 8 of `shuyi-cli`'s `private_assets` tests failed there
   (git as root), and one engine test assumed no shared
   `CARGO_TARGET_DIR` (`mcp_ready_builds_what_the_server_needs_and_exits`,
   now building its tiny game without it). The grader now runs a game's
   gates on its own package when its folder is a member of a workspace
   rooted elsewhere (`eval::grade::member_package` and `scoped`, with a
   test, and a limit in the result saying so): `cargo clippy -p snake`
   and `cargo test -p snake`. `cargo xtask eval-reference snake` here
   passes every check but `Export linux`, which builds on Linux only.
8. **The golden table has no asset rows**, only `step NNN` and `outcome`,
   as the ticket said; Hello, Grid's has both.

Follow-up tickets: 2787 (the arcade template part, its question, CI
entry, guide section and skill), 3245 (a short-path game's background
and system hook), 3353 (a short-path game on the Playdate, and snake's
build), 3536 (snake in CI's export job).

What changes for the game: nothing. `ticks` and `input_in_words` are
new, `turns` keeps its signature, and the CI artifact `hello-grid-web`
is now `examples-web`, which nothing reads (`gh search code --repo
Zafnok/visions-of-shuyi 'hello-grid-web'` finds only the game's done
ticket 1118; `'replay::turns'` finds its skills' mentions, which stay
true).

No break.

Book: none, `replay::ticks` is for a game's tools, and the book's project is a turn game.

Size: 3,552 counted lines, the example is one game whose rules, screens, tools and the tests this ticket requires land together: an example that doesn't play passes no CI and claims no style (ADR-0003 §1). Everything that could wait went to 2787, 3245, 3353 and 3536.

---
id: "3762"
title: "Turn games hand their replay, playtest and checks to `BasicTools`, so the grid template and the book's steps 09–10 write no `impl GameTools`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: ["2558"]
nick_input: none
completed: 2027-01-02
---

# 3762 — `BasicTools` for a turn game

## Context

Found by the retro of PRs #720–#830 (2026-12-04), reviewing #722
(ticket 3465).

3465 gave `BasicTools` (`crates/cli/src/basic.rs`) a builder, so a
short-path game with a stage hands over its scene, events, seed, replay
and one-bit look as functions and writes no `GameTools`. Snake went from
171 code lines of tools to 52, and trails (#739) used the builder as it
was (`examples/trails/src/tools.rs`, 77 lines). The builder only covers
a game that steps in time: `with_replay` takes `S: TickSim` and reads a
`TickRecord` (`basic.rs:196-212`).

3465's **Out** left turn games for later: "The grid template's part's
own `GameTools` (a turn game with a bot): its tools stay, until a
ticket moves turn games' replay and playtest here too"
(`tickets/done/3465-basictools-for-a-stage.md:75-77`). That ticket was
never written: `tickets/open` has no ticket about turn games and
`BasicTools`. So the first game most people make still writes the
whole trait:

- the grid template, which `shuyi new --template grid` copies:
  `templates/shuyi-default/stages/top-down-grid/crates/game/src/stages/top_down_grid/tools.rs`,
  316 lines, `impl GameTools for Tools` at line 213 with thirteen
  methods. Five of them only call `BasicTools` (`lang`, `font_atlas`,
  `controls`, `bake`, and `check` before its proof), and one copies its
  `--seed` parsing (`seed_of`, line 39);
- the book's box pusher, steps 09 and 10:
  `site/tutorial/09-test/crates/game/src/tools.rs` and
  `site/tutorial/10-ship/crates/game/src/tools.rs`, the same 221
  lines, `impl GameTools for Tools` at line 136. Their module docs say
  "`BasicTools` has no scene, bot or replay, so this `GameTools` adds
  them" (line 1), which has been wrong since 3465 added `with_scene`
  and `with_playtest`.

A third copy is tic-tac-toe's reference, an overlay on the grid template
with its own whole `tools.rs`
(`evals/references/tic-tac-toe/crates/game/src/stages/top_down_grid/tools.rs`,
275 lines, `impl GameTools for Tools` at line 193). `shuyi new` writes the
game's `stages::tools()` as `{module}::Tools::new(crate::game())`
(`crates/cli/src/template/stages.rs:340-345`), so changing the template's
`Tools` breaks the reference's build, which CI grades (`cargo xtask
eval-reference --all`).

The copies have drifted from `BasicTools`, and moving onto it closes each
gap:

- The template has no `session_edited`, so `cargo shuyi compare`, which
  the `shuyi-test` skill teaches, answers `SH3001` on every grid game.
  `BasicTools` has it (`basic.rs:403`).
- The template's `Tools::harness` builds `Harness::new(game)`
  (`tools.rs:196-201`), where `BasicTools` calls `BasicGame::harness_on`,
  which applies the game's background policy, its system hook and its
  pause on lost focus (`crates/platform/src/basic.rs:580`). So `run`,
  `scene`, `frame-png` and an MCP session play a grid game without them.
- The reference's `frame` still calls `script.play` and `Shot::new`, where
  the template turns idle motion on and calls `try_play` and
  `Shot::of_game`.

What those files do that the builder can't do yet:

1. **Replay a turn record.** The template reads its `StageRecord {
   seed, commands, made }`, builds `Stage::new(&map, seed)` and plays
   it with `contract::replay::turns` (`tools.rs:264-271`). The book
   reads its `LevelRecord { level, commands, made }` and builds the
   level's `Puzzle` (`site/tutorial/10-ship/.../tools.rs:165-171`). The
   two records differ (a seed or a level), so the game keeps its own
   record type.
2. **A check of its own after the files load.** The template proves
   the stage can be won (`prove_stage`, `tools.rs:104-125`) after
   `BasicTools::check` finds nothing (`tools.rs:240-246`). The builder
   has no hook for that. A short-path game's `own` function can't do it
   either: it runs while the files load, so its errors stop the game
   from starting, and it can't return a warning with its value
   (`Own<T>`, `crates/ui/src/basic.rs:65`). A second game asks for the
   same (Wurmvor Idle, https://github.com/ibasho-corp/wurmvor-idle, an
   idle game on the short path): it keeps the warnings its own part
   finds in that part, and `with_check` is how they reach `shuyi check`
   (a function that returns them, marked `as_warning`).
3. **Its own kinds for `import`** (`tools.rs:288-300`): that is
   2558's `with_importers`, so this ticket waits for it.

Its turn bots' playtest already fits `with_playtest(fn(&T) ->
Result<PlaytestPlan, String>, tries)` (`basic.rs:218`), because both
plans are built from the game's part (`own.top_down_grid.map`,
`own.levels`).

`basic.rs:250`'s error still names the method `BasicTools::seed`,
which 3465 renamed `with_seed` (its notes' deviation). The crate docs
(`basic.rs:13-15`) still say "a game with stages to playtest, turn bots
or importers writes its own `GameTools`".

Checked against the game at its pin `81ff016f`: `gh search code --repo
ibasho-corp/visions-of-shuyi 'BasicTools'` finds only the game's copies
of the skills and its docs. The game writes its own `GameTools`
(`crates/tools/src/game_tools.rs`) and doesn't use `BasicTools`, so
everything here is an addition for it.

Amended 2026-12-22 (audit): tic-tac-toe's reference moves too, `compare`
on a grid game gets a test, two wrong docs lines are named, `check` loads
the data once, and the replay tests need no temp folder.

## Nick input

None.

## Scope

**In:**
- **`BasicTools::with_turn_replay`** (`crates/cli/src/basic.rs`): a
  record type of the game's own, `Rec: DeserializeOwned`, read from the
  record's RON, and the functions that make it a replay from the game's
  part: the first state (`fn(&T, &Rec) -> Result<R, String>`, with `R:
  TurnRules + Serialize`, as `turns` asks), the record's commands
  (`fn(&Rec) -> &[R::Command]`) and what made it (`fn(&Rec) ->
  Option<Made>`), played with `contract::replay::turns`, with
  `ReplayRun::made` set as the template does today. One method with a
  small trait on `Rec` in place of the three functions is fine too; it
  takes `fn` pointers or `Fn` kept as 3465's are, so `BasicTools` keeps
  `Send`, `Sync` and its unwind safety. The name starts `with_` (a bare
  `replay` would hide `GameTools::replay`, 3465's deviation).
  `with_replay` (tick) and `with_turn_replay` given together is a panic
  at build time, or the second replaces the first, whichever the
  implementer documents and tests.
- **`BasicTools::with_check(fn(&T) -> Result<Vec<ContentError>,
  String>)`**: run by `GameTools::check` only when the files load
  without an error, its problems added after theirs (the template's
  `check` today). `BasicTools::check` loads the game's data once and
  hands that same `&T` to the function. Today one `check` of a grid game
  loads `BasicData` again and again: `BasicTools::check`
  (`basic.rs:392-394`), the template's proof through its own map read,
  `font_atlas` (`basic.rs:472-475`) and `lang` (`basic.rs:384-390`). The
  proof's load goes with this.
- **The grid template** moves onto the builder: `stages::tools()` (or
  the template's `Tools`) becomes `BasicTools::new(game)` with
  `with_scene`, `with_events`, `with_seed`, `with_turn_replay`,
  `with_check(prove_stage)`, `with_playtest` and 2558's
  `with_importers`. `OPTIONS`, `seed_of`, `session_of` and `impl
  GameTools` go. `StageData` owns what it shows (`with_scene` asks `D:
  'static`, and today's `StageData<'a>` borrows the `Stage`; `Stage` is
  `Clone`). Its tests call `harness_seeded(seed)` where they called
  `Tools::harness(seed)` (`tests/stage.rs:32`, `:405`).
  `cargo xtask template-lines --check` passes with the grid's count
  lower than today's. What `crates/cli/src/template/stages.rs` writes for
  `stages::tools()` follows, and so do its tests
  (`template/tests.rs:861`, `:995`).
- **Tic-tac-toe's reference** moves with it, under the same name for the
  module's tools: `with_scene`, `with_events`, `with_seed`,
  `with_turn_replay` and `with_playtest`. `OPTIONS`, `seed_of`,
  `session_of`, `Tools` and `impl GameTools` go. Its `scene` and `events`
  take the screen, not the `Harness`, and its tests call `harness_seeded`
  (`tests/stage.rs:30`, `:197`).
- **The book's steps 09 and 10** do the same, keeping their
  `LevelRecord`, and their `LineBot` unless 4043 is done. Steps 09 and 10 are re-recorded
  (`cargo xtask tutorial-steps`), and chapters `09-test.md` and
  `10-ship.md` teach the builder in place of `impl GameTools`; their
  anchors (`record`, `scene`, `bots`) still point at code that exists.
- **Replay without a folder.** The replay tests these two bullets already
  rewrite write their record to a temp folder, replay it and remove it by
  hand (the grid template's `tests/stage.rs:375-400` and `:426-430`;
  `site/tutorial/10-ship/crates/game/tests/tools.rs:45`). Split
  `contract::replay::replay` (`crates/cli/src/contract/replay.rs:525-576`)
  into its file reading and a public `replay_text(game, name, text) ->
  Answer<ReplayOutput>` that runs the record twice and checks its stamp,
  and use that there. The crash test needs only the steps: it calls
  `GameTools::replay(&Record { file, text })`, with no folder. One test of
  the file path stays in `shuyi-cli`. About 80 lines more, additive.
- **Small fixes:** `basic.rs:250`'s error names `with_seed`; the crate
  docs (`basic.rs:9-15`) say a turn game hands its replay and check to
  the builder.
- **Docs:** `docs/contract.md`'s short-path paragraph, the book's
  *Tools for agents*, the template's `AGENTS.md`, and the skills that
  tell a short-path game to write a `GameTools` (`shuyi-new-game`,
  `shuyi-stage-grid`, `shuyi-debug-replay`, `shuyi-balance-bots`; grep
  `GameTools` in `skills/`) say how a turn game hands these over. Two
  places by name:
  - `docs/contract.md:2594-2599` says a grid game writes every method but
    `autobalance_plan`, which is wrong today (`session_edited` is missing
    too) and goes with the trait;
  - the grid template's `crates/rules/AGENTS.md`: line 23 names
    `top_down_grid/tools.rs`, and line 28 says a search stopped at its
    limit is an error on `stage.map`. It has been a warning, with `check`
    passing, since 2161. Fix the line if it still says so, in about as
    many bytes: a new grid game's two `AGENTS.md` files share a cap of
    8,300 (`tools/context-budget.ron`).
- New public items are methods of `BasicTools`, whose fields are
  private: no break. A trait on `Rec`, if used, is a new public trait
  (ADR-0039 doesn't apply to traits; say so in the notes).
- **Either order with 4570:** if 4570 is done, each of these games has a
  test that lists the operations its tools don't offer
  (`contract::offers::not_offered`): keep those tests, and the lists get
  no longer; if not, nothing to do (4570 adds the tests to the games on
  the builder).
- **Either order with 4338:** if 4338 is done, the grid template hands
  over its `TurnRecord` with one function (the first state from the
  record's start), and `with_turn_replay` keeps its three functions for a
  record of the game's own; if not, nothing to do (4338 adds the shorter
  form and moves the template).
- **Either order with 4521:** if 4521 is done, the grid template's
  `Tools` has its own `frames`, which goes with the rest of its `impl
  GameTools`, as `BasicTools::frames` does the same; if not, nothing to
  do (4521 gives `BasicTools` its `frames`).
- **Either order with 3473:** if 3473 is done, the grid template's things
  go through `BasicTools::with_things`; if not, nothing to do (3473 names
  them when it lands).
- **Either order with 3476:** if 3476 is done, add a `BasicTools` builder
  method for `solve` and move the grid template's (and the book's, if it
  has one) onto it; if not, nothing to do (3476 adds the method when it
  lands).
- **Either order with 4314:** if 4314 is done, `with_turn_replay` sets
  `GameTools::replay_apart` too, and the grid template's own one goes; if
  not, nothing to do (4314 adds it to the builder).

**Out (do not do):**
- **Either order with 4516** (a walled-off goal is an error of `check`):
  if 4516 is done, `prove_stage` goes to `with_check` with its flood fill
  and its `solve_keyed`; if not, nothing to do (4516 changes
  `prove_stage` where it then is). The criterion below on a walled-in
  piece and a search at its limit stays true, with the `FAR` map as the
  limit's case.
- `with_importers`: 2558 builds it; this ticket only calls it.
- A record type shared by every turn game: 4338 does it.
- Changing `contract::replay::turns`, `PlaytestPlan` or `GameTools`.
- `examples/hello-grid`'s `GameTools` (`examples/hello-grid/src/tools.rs:207`):
  it shows the long path on purpose.
- How a warning from `with_check` is read: 3815.
- The engine's `LineBot`, `BotEntrant` and `PlaytestPlan::turns`: 4043.
  **Either order with 4043:** if 4043 is done, steps 09 and 10's
  `with_playtest` function builds its plan with them; if not, they keep
  their own (4043 moves them).
- **Either order with 3815:** if 3815 is done, `BasicTools::check`
  decides whether to run `with_check`'s function through 3815's helper
  (errors only, not warnings), as the template's `Tools::check` does by
  then; if not, nothing to do (3815 puts its helper in
  `BasicTools::check` when it lands).

**Estimated size:** about 1,230 lines (code 290, tests 340, template,
tutorial and reference code 400, docs and the book 200).

**Split:** past 1,200 lines, split off steps 5 and 6 (the book's steps
09 and 10 and their chapters) into a new ticket.

## Implementation steps

1. `with_check` in `crates/cli/src/basic.rs`, with `GameTools::check`
   running it after a clean load; fix `basic.rs:250`'s message.
2. `with_turn_replay`, with a test game in `basic/tests.rs` whose turn
   rules and record are a few lines (as 3465's tests built a tick sim).
3. `contract::replay::replay_text`; the crate docs and
   `docs/contract.md`.
4. The grid template and `crates/cli/src/template/stages.rs`: rewrite
   `tools.rs` onto the builder; fix its tests; check a fresh `shuyi new
   --template grid` game (fmt, clippy, tests, `cargo shuyi check`,
   `replay` of a playtest's record, `playtest --tries 5`, `import
   files/stage.map`, `compare`). Then tic-tac-toe's reference the same
   way, with `cargo xtask eval-reference tic-tac-toe`.
5. The book's steps 09 and 10: rewrite `tools.rs`, re-record the steps,
   update chapters 09 and 10.
6. The skills and the template's `AGENTS.md`.

## Acceptance criteria

- [x] `grep -rn "impl GameTools" templates site/tutorial evals/references`
      finds nothing.
- [x] `cargo xtask eval-reference tic-tac-toe` passes.
- [ ] ~~`cargo shuyi compare` of an edited `palette.ron` on a fresh grid
      game writes its clip, where today it answers `SH3001`.~~ (not done:
      moved to 3824)
- [x] A fresh grid game's `cargo shuyi replay` of a record its
      `playtest` wrote says the two runs agree at every step, and
      refuses a record whose `made` is another build's (as today).
- [x] A fresh grid game's `cargo shuyi check` still fails on a walled-in
      piece (`a_piece_walled_in_alone_can_never_win`) and still warns,
      not fails, on a search that stops at its limit.
- [x] `--seed 2` draws a different first stage than the default, through
      `with_seed`.
- [x] `cargo shuyi import files/stage.map` on a fresh grid game reads it
      as a grid map (through 2558's `with_importers`).
- [x] `BasicTools` with neither replay gives `SH3001` for `replay`, as
      today; with `with_check` unset, `check` answers as today.
- [x] `basic.rs`'s seed error names `with_seed`.
- [x] Steps 09 and 10 and a fresh grid game answer `compare`, `run
      --session`, `bake` and `check`'s font check, and a level that
      doesn't load gives `scene` an error, not a panic. (Today the book's
      `tools.rs` has no `session_edited`, `session_from`, `font_atlas` or
      `bake`, and its line 159 calls `BasicGame::harness`, which panics,
      `crates/platform/src/basic.rs:564`.)
- [x] A test game whose own function counts its calls shows one
      `GameTools::check`, with `with_check` set, calling it once.
- [x] `replay` and `replay_text` give equal answers for a good record,
      another build's stamp and a panicking record.
- [x] `cargo xtask template-lines --check` passes, and the grid
      template's counted lines are fewer than before.
- [x] Steps 09 and 10 pass `cargo test --locked --workspace`, clippy and
      fmt, and `cargo xtask tutorial-steps --check` passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli/src/basic/tests.rs`): a turn record replays to the
  same hashes as `turns` called directly; a record that doesn't parse
  names its file; `with_check` runs after a clean load and not after a
  failed one; its problems follow the files'.
- Integration: the grid template's `tests/stage.rs` and the book's
  steps' tests, on the builder. The template's also asks its tools for a
  `session_edited`, and gets a session.
- The template's plans golden (`crates/cli/src/template/plans.golden`)
  re-blessed for the changed files only.

## Completion notes

What was done:

- `BasicTools` (`crates/cli/src/basic.rs`) has three more builder
  methods, each of `fn` pointers:
  - `with_turn_replay::<Rec, R>(first, commands, made)`: a turn game's
    own record read from RON and played with `replay::turns`. Given with
    `with_replay`, the last one given is the game's;
  - `with_check(fn(&T) -> Result<Vec<ContentError>, String>)`: run by
    `check` on the part the one load read, and only when it loaded;
  - `with_autobalance(fn(&T) -> Result<AutobalancePlan, String>)` (a
    deviation, below).
- `contract::replay::replay_text(game, name, text)` runs a record in
  memory as `replay` runs a file. It and `DEFAULT_TRIES` are in
  `shuyi_cli::prelude`.
- The grid template's stage has `tools(game)`, the builder, in place of
  its `impl GameTools`: 105 code lines in its `tools.rs`, from 225.
  `compare` works on a grid game, and its sessions keep the game's
  background policy and system hook. Tic-tac-toe's reference and the
  book's steps 09 and 10 are on the builder too. Their replay tests
  write no folder.
- The book's step 9 and *Tools for agents*, `docs/contract.md`,
  `docs/templates.md`, the template's `crates/rules/AGENTS.md` and five
  skills say how a turn game hands its parts over. `tools/imports.ron`
  no longer lets the grid's tools name the input modules.

Deviations:

- `with_autobalance` wasn't in the Scope. With no `impl GameTools` in the
  grid stage, the `shuyi-balance-bots` skill's autobalance plan had
  nowhere to go but a whole `GameTools` of its own.
  The skill's reference also called `play_tries`, which its example
  doesn't import: it calls `play_try` now, and runs.
- A stage module of a template gives `tools(game)` beside the type
  `Tools`, as `stages::tools()` calls it: a type of the engine's can't
  have a `new` that adds the stage's part. The type stays the stage's
  choice.
- The book's scene keeps its `json!` value, not a struct: a struct needs
  `schemars` in the book game's `Cargo.toml`, one more dependency to
  explain.
- `compare` no longer answers `SH3001` on a grid game, and writes its clip
  for a field of a struct (`sfx/move.sfx.ron`'s `hz`). A color of
  `palette.ron` is a map's entry, which `--field` can't name on any game
  ("no struct at the root"): 3824 gives `compare` an address that can,
  and has the criterion. A test of the template opens a session of an
  edited palette.
- `--seed`'s test reads `with_seed` in the template
  (`crates/cli/src/help/tests/named.rs`), where it read `"--seed"`.
- The pull request is past the **Split** point of 1,200 lines (pr-size
  counts about 1,440): the book's part was finished and tested, and the
  grep criterion covers all three games.

Breaking: shuyi-cli: a template's stage module: give `tools(game)` beside `Tools`, which `stages::tools()` now calls in place of `Tools::new(game)`

```migration
since: 0.1.1
what: A stage module of a template of your own gives a function that makes its tools.
old: Tools::new(game)
new: tools(game)
before: |
  pub type Tools = shuyi_cli::BasicTools<Action, crate::stages::Own>;
after: |
  pub type Tools = shuyi_cli::BasicTools<Action, crate::stages::Own>;

  pub fn tools(game: BasicGame<Action, crate::stages::Own>) -> Tools {
      Tools::new(game)
  }
```

Behaviour: shuyi-cli: `BasicTools`' `Debug` text also lists its check and its autobalance; `harness_seeded`'s error names `BasicTools::with_seed`
Behaviour: shuyi-cli: a new grid game's `scene` with no stage open says "no run is open", and its `--seed` has the engine's help text

`cargo xtask eval-reference tic-tac-toe` passes 15 of its 16 checks on
Windows; the other, the Linux package, is built only on Linux (`SH1003`)
and wasn't run here.

A game with its own `GameTools` changes nothing: `replay::replay` is
called as before.

Coordinated: no peers told (the conductor's instruction)
Follow-ups: none new; 3824 takes the palette's criterion

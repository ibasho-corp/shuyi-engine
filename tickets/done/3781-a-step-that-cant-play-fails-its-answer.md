---
id: "3781"
title: "A step that can't play fails its answer in run, scene, clip and the session's step, and a dropped file is the project's wherever the tools run"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3781 — A step that can't play fails its answer

## Context

Found in the review of 3475 (#908). A script's steps are checked before
they play (`frame_png::check`, `run::check_actions`), but two can still
fail while playing, and then the Harness panics
(`crates/platform/src/script.rs`, where `Script::play` reads a dropped
file and looks each action up):

- a `drop` of a file that is there but can't be read (no permission);
- an `act` of an action that the layout a step switched to doesn't bind
  (the check saw the first layout's keymap).

`run`, `scene`, `clip`, `compare` and MCP's `step` then panic out of the
operation, with no answer. And a `drop` path is read from the process's
folder, not the project's: a game's tool program run in a folder below
the project's (the CLI runs some operations in process) finds the
project's `shuyi.ron` but refuses a good `drop("levels/one.txt")`.

3475's `verify` guards its own scenarios: it catches a panic as the
scenario's failure (`contract::replay::caught`) and roots each `drop`
path at the project (`verify::rooted`). This ticket makes the playing
itself fallible and gives every operation that plays a script the same
root.

## Nick input

None.

## Scope

**In:**
- `Script::play` (or a new `try_play`) answers an error naming the step
  (`step 3: drop: levels/one.txt: permission denied`, `step 2: act: no
  key for Jump in the layout now in use`) instead of panicking; the
  Harness keeps its panicking form for tests, if any test needs it.
- `Session::play` passes it on, and `run`, `scene`, `clip`, `compare`
  and MCP's `step` answer it as `SH0001` with the frame it stopped on
  in the limits. `verify` reports it as its scenario's failure and drops
  its `caught` around the play.
- Every operation that plays a script roots a relative `drop` path at
  the project's folder (move `verify::rooted` to `frame_png`, and call
  it where `frame_png::check` is called with a root at hand), and
  refuses one that leads outside it through a link, as `verify` does
  (`verify::inside`, by the path's real place).
- The guard: a test per operation with an unreadable dropped file and
  with an action a layout switch unbinds, and one from a folder below
  the project's.

**Out (do not do):**
- New steps (3472).

**Estimated size:** about 350 lines (code 150, tests 200).

## Implementation steps

1. Read `crates/platform/src/script.rs` (`Script::play`, `read_dropped`,
   the action lookup), `crates/cli/src/contract/session.rs` (`Headless`),
   `contract/run.rs` (`played`), `contract/clip.rs`, `mcp/host.rs`
   (`step`) and `contract/verify.rs` (`play`, `rooted`).
2. The fallible play and its errors; then each operation's answer.
3. The rooted drop path everywhere.
4. Tests; docs (`docs/contract.md`'s *Steps*).

## Acceptance criteria

- [x] `run` with a `drop` of an unreadable file answers `SH0001` naming
      the step, and doesn't panic; the same for `scene`, `clip`,
      `compare` and MCP's `step`.
- [x] A script that switches layouts and then acts on an action the new
      layout doesn't bind answers the same way.
- [x] `run` from a folder below the project's plays
      `drop("levels/one.txt")` from the project's folder.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the fallible play's errors per step kind.
- Integration: each operation's answer on the two failures, and the
  rooted drop.

## Completion notes

- `Script::try_play` and `try_play_each` (`shuyi-platform`) answer a step
  that can't play as it comes, named (`step 2: drop: levels/one.txt: …`),
  with the steps before it played: a file to drop that can't be read, an
  action the keymap in use then binds to nothing, and a wait too long
  (checked before any step plays, so the Harness's own wait panic is never
  reached). `Script::play` and `play_each` keep the panicking form, as
  `Harness: <the error>`, for tests and for a game's own frame hook.
- `Session::play` returns that error, and `Session::play_painting` answers
  its problem code with its error (`SH0001` for a step, the game's code
  for a picture). `run`, `scene`, `clip`, `compare` and MCP's `step`
  answer `SH0001` with `the script stopped on frame N: …` in `limits`
  (`run::stopped_on`); over MCP the session's game stands on that frame.
  `verify` fails the scenario with the step and the frame. `bench` and
  `bench --long` fail with the scenario's file and the step, and the
  preview refuses the action.
- `frame_png::{rooted, inside, check_at}` (moved from `verify`): every
  operation that plays a script roots a relative `drop` path at the
  project's folder and refuses one outside it, through a link or as an
  absolute path: `run`, `scene`, `clip`, `compare`, MCP's `step`,
  `verify`, `bench`, `bench --long`, `frame-png` (its CLI, `--shot` and
  `--shots`, checked as it runs rather than as its arguments parse). The
  engine's own frame hooks (the toy's, `BasicTools`'), the template's and
  Hello, Grid's play with `try_play`, so `frame-png` answers too.
- Deviations:
  - `verify` keeps `contract::replay::caught` around the play: a step's
    failure no longer goes through it, but the game's own panic still
    must fail its scenario (`a_game_that_panics_fails_its_scenario_with_the_panic`).
  - The toy's two layouts bind the same actions, and every engine test
    game binds its actions on the pad in every layout, so no real layout
    switch unbinds one. The unit test plays an action the keymap in use
    binds to nothing, the one lookup a switch reaches as it plays
    (`press_for` on the keymap then in use); the operations' tests use
    the fake session's `fails`.
  - A test can't change the process's folder (it is the whole test
    run's): "from a folder below the project's" is tested as the tests
    run, in the crate's folder, with the project in a scratch folder.
  - The unreadable file is held by a handle with no sharing on Windows and
    mode 000 on Unix (`contract::fake::unreadable`); a superuser on Unix
    reads it anyway, and that test then has nothing to check.
- Follow-ups: 3794
- Guard: `a_step_that_cant_play_is_answered_by_its_number_after_the_steps_before_it`
  and `a_dropped_file_that_cant_be_read_is_answered_not_panicked` play
  each step kind's failure through `try_play`;
  `a_dropped_file_that_cant_be_read_is_each_operations_answer_not_a_panic`
  holds a real file unreadable under `run`, `scene`, `clip`, `compare` and
  MCP's `step`; `an_action_a_layout_switch_unbound_is_answered_by_run_and_scene`,
  `a_step_that_cant_play_is_steps_answer_and_the_game_stands_where_it_stopped`
  and `a_step_that_cant_play_fails_its_scenario_with_the_step_and_the_frame`
  for the action; `a_dropped_file_is_the_projects_wherever_the_tools_run`
  and `a_dropped_file_is_the_projects_wherever_frame_png_runs` for the
  root. A new `Session` can't forget the error: `play` returns it.
- Breaking: shuyi-cli: `Session::play` returns `Result<(), String>`, and `Session::play_painting` answers `Result<Vec<(u32, Image)>, (Code, String)>`: a game's own `Session` returns the step's error, and a caller answers or passes it on.

  ```migration
  since: 0.1.0
  what: 'A session''s play answers a step that can''t play instead of panicking.'
  old: 'fn play(&mut self, script: &Script)'
  new: 'fn play(&mut self, script: &Script) -> Result<(), String>'
  before: |
    fn play(&mut self, script: &Script) {
        script.play(&mut self.harness);
    }
  after: |
    fn play(&mut self, script: &Script) -> Result<(), String> {
        script.try_play(&mut self.harness)
    }
  find: ["fn play(&mut self, script: &Script) {"]
  ```

  ```migration
  since: 0.1.0
  what: 'A session''s painting play answers its problem code with its error.'
  old: 'fn play_painting(&mut self, script: &Script, scale: Option<u32>, wants: &mut dyn FnMut(u32) -> bool) -> Result<Vec<(u32, Image)>, String>'
  new: 'fn play_painting(&mut self, script: &Script, scale: Option<u32>, wants: &mut dyn FnMut(u32) -> bool) -> Result<Vec<(u32, Image)>, (Code, String)>'
  before: |
    ) -> Result<Vec<(u32, Image)>, String> {
        picture(h).map_err(|e| e)
  after: |
    ) -> Result<Vec<(u32, Image)>, (Code, String)> {
        picture(h).map_err(|e| (code_of(&e), e))
  find: ["Result<Vec<(u32, Image)>, String>"]
  ```

- Behaviour: shuyi-cli: `run`, `scene`, `clip`, `compare`, MCP's `step`, `verify`, `bench` and `frame-png` read a relative `drop` path from the project's folder, not the folder the tools run in, and refuse one outside it (through a link, or an absolute path) with `SH0001`.
- Behaviour: shuyi-cli: a dropped file that can't be read, or an action the keymap then in use doesn't bind, is `SH0001` naming the step with `the script stopped on frame N: …` in `limits`, where the tool program panicked.
- Behaviour: shuyi-cli: the parsers (`frame_png::parse_args`, `clip`'s and `compare`'s) and `RunInput::check`/`ClipInput::check` no longer look for a dropped file (`frame_png::check_steps`); the operation does, from the project's folder (`frame_png::check_at`), and refuses a project folder whose path isn't UTF-8 text, naming the step.
- Behaviour: shuyi-platform: `Script::play` panics on a wait too long with `Harness: step N: wait: at most 33.3 seconds in one step, not …`, not the Harness's `more than 2000 frames in one wait`. The game's frame hook (`crates/tools/src/game_tools.rs`, found with `gh search code --repo ibasho-corp/visions-of-shuyi "script.play"`) still builds; it may switch to `try_play` to answer such a step.
- Book: none, the book's one line on `drop` already says the file is the game's folder's (`targets-and-export.md`), now true wherever the tools run; the step errors are the contract's (`docs/contract.md`'s *Steps*).
- Skills: none, the template's frame hook plays with `try_play`, and no skill names `Script::play` or shows a frame hook's body.
- Guides: none, no direction, module or move.
- Coordinated: 3773 (#919 and this PR both edit mcp/host.rs and docs/contract.md on other lines; whoever lands second merges main and keeps both)
- Coordinated: 3952 (#930 and this PR both move crates/cli/src/template/plans.golden; whoever lands second merges main and re-blesses it with `SHUYI_BLESS=1 cargo test -p shuyi-cli --lib template`)
- Coordinated: 3790 (#929 lands first; on merging main, `step` answers a `play` error before `until` runs)
- Coordinated: 3297 (#931 adds a test at the end of frame_png/tests.rs; whoever lands second keeps both)
- Coordinated: 3785 (this PR lands first; 3785 writes against `Session::play -> Result`, `step(live, &root, …)` and verify's `check_at`)
- Coordinated: 3795 (it and this PR both edit docs/contract.md, on other paragraphs: its MCP server Tasks sentence; whoever lands second merges main and keeps both)

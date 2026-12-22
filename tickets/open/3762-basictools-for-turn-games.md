---
id: "3762"
title: "Turn games hand their replay, playtest and checks to `BasicTools`, so the grid template and the book's steps 09–10 write no `impl GameTools`"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2558"]
nick_input: none
completed:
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
  `--seed` parsing (`seed_of`, line 37);
- the book's box pusher, steps 09 and 10:
  `site/tutorial/09-test/crates/game/src/tools.rs` and
  `site/tutorial/10-ship/crates/game/src/tools.rs`, the same 221
  lines, `impl GameTools for Tools` at line 136. Their module docs say
  "`BasicTools` has no scene, bot or replay, so this `GameTools` adds
  them" (line 1), which has been wrong since 3465 added `with_scene`
  and `with_playtest`.

What those files do that the builder can't do yet:

1. **Replay a turn record.** The template reads its `StageRecord {
   seed, commands, made }`, builds `Stage::new(&map, seed)` and plays
   it with `contract::replay::turns` (`tools.rs:267-273`). The book
   reads its `LevelRecord { level, commands, made }` and builds the
   level's `Puzzle` (`site/tutorial/10-ship/.../tools.rs:165-171`). The
   two records differ (a seed or a level), so the game keeps its own
   record type.
2. **A check of its own after the files load.** The template proves
   the stage can be won (`prove_stage`, `tools.rs:103-127`) after
   `BasicTools::check` finds nothing (`tools.rs:255-261`). The builder
   has no hook for that. A short-path game's `own` function can't do it
   either: it runs while the files load, so its errors stop the game
   from starting, and it can't return a warning with its value
   (`Own<T>`, `crates/ui/src/basic.rs:65`). A second game asks for the
   same (Wurmvor Idle, https://github.com/ibasho-corp/wurmvor-idle, an
   idle game on the short path): it keeps the warnings its own part
   finds in that part, and `with_check` is how they reach `shuyi check`
   (a function that returns them, marked `as_warning`).
3. **Its own kinds for `import`** (`tools.rs:290-304`): that is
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
  `check` today).
- **The grid template** moves onto the builder: `stages::tools()` (or
  the template's `Tools`) becomes `BasicTools::new(game)` with
  `with_scene`, `with_events`, `with_seed`, `with_turn_replay`,
  `with_check(prove_stage)`, `with_playtest` and 2558's
  `with_importers`. `OPTIONS`, `seed_of`, `session_of` and `impl
  GameTools` go. `StageData` owns what it shows (`with_scene` asks `D:
  'static`, and today's `StageData<'a>` borrows the `Stage`; `Stage` is
  `Clone`). Its tests call `harness_seeded(seed)` where they called
  `Tools::harness(seed)` (`tests/stage.rs:32`, `:380`).
  `cargo xtask template-lines --check` passes with the grid's count
  lower than today's.
- **The book's steps 09 and 10** do the same, keeping their
  `LevelRecord`, and their `LineBot` unless 4043 is done. Steps 09 and 10 are re-recorded
  (`cargo xtask tutorial-steps`), and chapters `09-test.md` and
  `10-ship.md` teach the builder in place of `impl GameTools`; their
  anchors (`record`, `scene`, `bots`) still point at code that exists.
- **Small fixes:** `basic.rs:250`'s error names `with_seed`; the crate
  docs (`basic.rs:9-15`) say a turn game hands its replay and check to
  the builder.
- **Docs:** `docs/contract.md`'s short-path paragraph, the book's
  *Tools for agents*, the template's `AGENTS.md`, and the skills that
  tell a short-path game to write a `GameTools` (`shuyi-new-game`,
  `shuyi-stage-grid`, `shuyi-debug-replay`, `shuyi-balance-bots`; grep
  `GameTools` in `skills/`) say how a turn game hands these over.
- New public items are methods of `BasicTools`, whose fields are
  private: no break. A trait on `Rec`, if used, is a new public trait
  (ADR-0039 doesn't apply to traits; say so in the notes).

**Out (do not do):**
- `with_importers`: 2558 builds it; this ticket only calls it.
- A record type shared by every turn game: the game keeps its own.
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

**Estimated size:** about 1,000 lines (code 250, tests 300, template
and tutorial code 250, docs and the book 200).

**Split:** past 1,200 lines, split off steps 5 and 6 (the book's steps
09 and 10 and their chapters) into a new ticket.

## Implementation steps

1. `with_check` in `crates/cli/src/basic.rs`, with `GameTools::check`
   running it after a clean load; fix `basic.rs:250`'s message.
2. `with_turn_replay`, with a test game in `basic/tests.rs` whose turn
   rules and record are a few lines (as 3465's tests built a tick sim).
3. The crate docs and `docs/contract.md`.
4. The grid template: rewrite `tools.rs` onto the builder; fix its
   tests; check a fresh `shuyi new --template grid` game (fmt, clippy,
   tests, `cargo shuyi check`, `replay` of a playtest's record,
   `playtest --tries 5`, `import files/stage.map`).
5. The book's steps 09 and 10: rewrite `tools.rs`, re-record the steps,
   update chapters 09 and 10.
6. The skills and the template's `AGENTS.md`.

## Acceptance criteria

- [ ] `grep -rn "impl GameTools" templates site/tutorial` finds nothing.
- [ ] A fresh grid game's `cargo shuyi replay` of a record its
      `playtest` wrote says the two runs agree at every step, and
      refuses a record whose `made` is another build's (as today).
- [ ] A fresh grid game's `cargo shuyi check` still fails on a walled-in
      piece (`a_piece_walled_in_alone_can_never_win`) and still warns,
      not fails, on a search that stops at its limit.
- [ ] `--seed 2` draws a different first stage than the default, through
      `with_seed`.
- [ ] `cargo shuyi import files/stage.map` on a fresh grid game reads it
      as a grid map (through 2558's `with_importers`).
- [ ] `BasicTools` with neither replay gives `SH3001` for `replay`, as
      today; with `with_check` unset, `check` answers as today.
- [ ] `basic.rs`'s seed error names `with_seed`.
- [ ] `cargo xtask template-lines --check` passes, and the grid
      template's counted lines are fewer than before.
- [ ] Steps 09 and 10 pass `cargo test --locked --workspace`, clippy and
      fmt, and `cargo xtask tutorial-steps --check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/cli/src/basic/tests.rs`): a turn record replays to the
  same hashes as `turns` called directly; a record that doesn't parse
  names its file; `with_check` runs after a clean load and not after a
  failed one; its problems follow the files'.
- Integration: the grid template's `tests/stage.rs` and the book's
  steps' tests, on the builder.
- The template's plans golden (`crates/cli/src/template/plans.golden`)
  re-blessed for the changed files only.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4584"
title: "The grid stage's own tests and scenarios pass beside another stage, in either order, and CI builds both orders"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["templates/shuyi-default/stages/top-down-grid/**", "crates/cli/src/template/stages.rs", "crates/cli/tests/it/perspectives.rs"]
---

# 4584 — The grid part works beside another stage

## Context

Found by the audit of 2026-12-22, by reading. Nothing was run.

ADR-0186 lets a new game have several stages, in the order they were
picked, and says that a part can't know which stages sit beside it. The
grid part assumes that it is the only one, or the first:

1. **Its list of screens.** `tests/stage.rs:464` wants exactly `["title",
   "stage"]`. With two stages, `screens_rs`
   (`crates/cli/src/template/stages.rs:288`) gives the flow in each stage,
   then each stage's screens. The test fails in every game with two.
2. **Its tools.** `tests/stage.rs:26` returns `game::stages::tools()` as
   the grid's `Tools`. `tools_rs` (`stages.rs:323`) gives the first
   stage's, so with the grid second the file doesn't compile.
3. **Its way in.** `on_stage` and all three scenarios of the part's
   `play.ron` press Confirm and expect the grid. The title opens the first
   stage.
4. **The generated `tests/moves.rs`** compares only `h.top_screen()`, and
   the flow answers with its stage's name. The grid's screen is called
   `stage`: beside another stage of that name, the test passes even if
   the action `Travel` does nothing.

CI shows none of it. While the template has one ready perspective, the
`perspectives` job builds three fixture stages and never the grid
(`crates/cli/tests/it/perspectives.rs:269`). When a second is ready, the
job makes each pair in the catalog's order, where `top-down-grid` is
first: 1 fails then, and 2 and 3 reach only a developer who picks the grid
second. The job doesn't run `verify` either, so it never sees 3.

No one can pick two ready perspectives today, so nobody meets this yet.
The next stage part to land would find it in the middle of its own work.

## Nick input

None.

## Scope

**In:**
- The grid's tests build the tools of their own module, not
  `stages::tools()`, and reach the stage by its own `first(ctx)`, not
  through the title. That the title leads to the first stage is the
  base's test, `confirm_starts_the_first_stage_if_there_is_one`.
- The test of the screens' names asks that the grid's is among them.
- The grid's screen takes the name of its stage, `top-down-grid`. The part
  uses the name in `top_down_grid.rs:345`, `top_down_grid/tools.rs:76`,
  `play.ron` and its tests. The skills `shuyi-screen`, `shuyi-test` (its
  worked examples too), `shuyi-stage-grid` and the tic-tac-toe reference
  use it as well: search `"stage"` in `skills/` and `evals/`.
- `moves_rs` checks which stage the flow is in, not only the name. The
  flow knows it (`Flow::at`), but `Flow::as_any` gives the stage's screen:
  find the way, or have the test fail to be made when two stages share a
  name.
- **The scenarios.** For a stage that isn't first, the composer puts the
  steps that lead to it after `act("Confirm")` in that part's scenarios
  and its `ship.play`: `act("Travel")` for each door. A declared move on
  the way has no script today, so the composer then says in the game's
  `limits` which scenarios it left out.
- **The guard.** `perspectives.rs` always writes two more games, the
  built-in grid part with one fixture stage, in both orders. The job runs
  `cargo shuyi verify` in every game it builds.

**Out (do not do):**
- A second stage part (2771, 2787, 3610, 1126 and 1127 do them).
- Tools that show, prove and playtest every stage: ADR-0186's consequences
  and `docs/templates.md` say that a game has the first stage's.
- Moving the grid's tools onto `BasicTools` (3762 does it).
- The tests' own map (4557 does it).
- An engine type for the flow (3294 does it).

## Implementation steps

1. Write the two games in `perspectives.rs`, run CI's steps on them by
   hand, and list what fails. Fixture stages must take part in a template
   that also has the built-in stages: extend `fixture()`.
2. The tests, then the screen's name with every place that reads it.
3. `moves_rs`, then the composer's steps for the scenarios.
4. `docs/templates.md`'s *Stages* and *The flow and its moves*.

## Acceptance criteria

- [ ] In CI's `perspectives` job, the grid with a fixture stage, in both
      orders, passes fmt, clippy, its tests, `check`, `lint` and `verify`.
- [ ] With `travel` in the flow made to do nothing, `tests/moves.rs` fails
      for two stages whose screens share a name (tried by hand, said in
      the notes), or such a game can't be made.
- [ ] A game with the grid alone has the same scenarios as before but for
      the screen's name.
- [ ] The completion notes have a `Behaviour:` line for the name, and a
      `Guard:` line naming the job.
- [ ] The job's time before and after is in the notes. If the two games add
      more than 3 minutes, one order runs on a PR and both on `main`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`template/stages/` tests): a scenario's steps for a stage that is
  first, second behind a door, and second behind a declared move.
- Integration: the `perspectives` job, `cargo xtask skill-examples` for the
  skills changed, and the `eval` job's tic-tac-toe.

## Completion notes

*(Filled in by the session that completes the ticket.)*

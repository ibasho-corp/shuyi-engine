---
id: "4567"
title: "The eval plays a graded game's own scenarios with `cargo shuyi verify`, and the tic-tac-toe reference's play guide is about tic-tac-toe"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4567 — The eval plays a graded game's own scenarios

## Context

From the audit of 2026-12-22, read from the code. Every eval prompt says
"Done means: the gates in `AGENTS.md` pass". Since 3475 and 3774 (done), a
new game's `AGENTS.md` lists `cargo shuyi verify` among them, and its CI
runs it. It plays the scenarios of the game's `play.ron`. The grader
doesn't: `GATES` in `crates/xtask/src/eval/task.rs` has five commands (fmt,
clippy, test, check-keys, lint), and a test pins the count at five.

Two results follow:

- **An agent's game gets full marks with a play guide for another game.** It
  can leave the grid template's `play.ron` untouched, and nothing says so.
- **Our own reference does exactly that.** `evals/references/tic-tac-toe` is
  laid over a fresh `grid` game and has no `play.ron`, so the graded game
  keeps the template's. That file expects `/scene/data/turn` to be `1`,
  `/scene/data/hero/x` to be `1` and an outcome `Won`. The reference's
  `StageData` has a turn of `x` or `o`, no hero and no outcome. So `cargo
  shuyi verify` must fail on the solution CI grades green on every code PR.

The box pusher's reference is `site/tutorial/10-ship`, which has no
`play.ron` at all. `verify` passes a game without one, with a limit saying
that nothing was played (`crates/cli/src/contract/verify.rs`). 2881 writes
that guide.

## Nick input

None.

## Scope

**In:**
- **A check of its own, `Verify`**, in `eval/task.rs`'s `Kind`: `cargo shuyi
  verify --json` passes, and its answer holds at least one scenario
  (`Exists("/result/scenarios/0")`). So a game with no `play.ron`, or one
  with no scenario, fails, where `verify` alone would pass it.
- **`Verify` in `tic-tac-toe.ron` and `snake.ron`.** `examples/snake` has a
  `play.ron`: run it first, and fix the guide if a scenario fails.
- **`box-pushing.ron`** lists `("its play guide's scenarios", ["2881"])`
  under `unmeasured`. The eval's tests already fail when a ticket named
  there is done, so 2881's PR is told to swap the line for `Verify`.
- **`evals/references/tic-tac-toe/play.ron`**, laid over the template's:
  its `about` (no `TODO` left), `win` and `lose` on `/scene/data/winner`,
  the base's scenario that the title opens, and scenarios for a first mark,
  a mark on a taken cell, a win for X and a draw. The task's own `Scene`
  checks give their steps. Its `ship:` part names this game's `play` steps
  and HUD values, in place of the template's.
- **`evals/README.md`:** the list of checks, and that a prompt's gates
  include the game's scenarios.

**Out (do not do):**
- `GATES` and its test against the template's list: 2033 makes them one
  list. `Verify` is not in `GATES`, as `Check` and `Targets` aren't.
- `verify --complete`, the ship bar: no reference is asked to meet it, and
  4081 is still making the bar hard to pass without a play.
- The box pusher's play guide: 2881.
- Judging whether an agent's scenarios are good ones. A scenario that plays
  and holds is what this can check.
- The prompts: they ask for the gates already.

## Implementation steps

1. Lay the reference over a fresh `grid` game (`cargo xtask eval-reference
   tic-tac-toe` makes it in `target/eval/grade/tic-tac-toe`) and run `cargo
   shuyi verify` there. Put its failure in the notes: this ticket's claim is
   read, not run.
2. Add the check, its step in `Task::plan`, and its name to
   `every_check_plans_its_steps_through_the_contract_with_actions_never_keys`.
3. Write the play guide. `cargo shuyi verify --guide` says the format.
4. The three task files and the README.
5. Run `cargo xtask eval-reference tic-tac-toe` and the same for `snake`,
   and note the seconds the new check adds.

## Acceptance criteria

- [ ] `cargo shuyi verify` fails on the reference before this change and
      passes after it (the notes hold both answers).
- [ ] **Guard:** CI's `eval` job grades both references with `Verify`, so a
      reference whose scenarios don't hold fails it.
- [ ] A made-up answer with no scenario fails the check, and one with a
      scenario passes (a unit test over the planned step).
- [ ] `Verify` fails on a tic-tac-toe game that kept the template's
      `play.ron` (run once by hand; the notes say so).
- [ ] `grep -n TODO evals/references/tic-tac-toe/play.ron` finds nothing.
- [ ] The eval leg that grades tic-tac-toe takes under one minute more than
      before (the notes give both times).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`eval/tests.rs`): the plan of `Verify`, and its expectation over a
  passing answer, one with no scenarios, and one that failed.
- The tests that read every task file pass.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*

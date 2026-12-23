---
id: "4569"
title: "Three short eval tasks start from a finished game and ask for one change: a bigger board, an undo, a planted bug"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4569 — Short eval tasks that change a game

## Context

From the audit of 2026-12-22. The eval has four tasks (`evals/tasks/`; one
waits). Each makes a whole game from a fresh `shuyi new`, in a box of 60
minutes. Most of the work an agent does on a game is something else: read
what is there, change it, build, look, fix. The time of a rebuild, the text
of an error, `docs`, `scene` and `replay` weigh most there, and no number
covers it.

Whole-game runs are also few. The recorded one took 11.5 minutes and about
$3.18 of the plan by Claude Code's own estimate, and `evals/README.md` calls
a single run indicative. A short task should cost less, so the same share of
the plan buys more samples. How much less is a guess: every run pays a cold
first build in an empty `CARGO_HOME` (cargo took 186 s of the 690 s
recorded).

The open eval tickets go longer: 3433 adds follow-up prompts to whole games,
3716 a 30-item brief, 4005 a run of up to 4 hours.

The repository already has a finished small game that is made by laying files
over a fresh one: `evals/references/tic-tac-toe`. A game made that way has
the skills, the `AGENTS.md` and the MCP entry an agent gets, and its engine
at the tested commit. A tutorial step has none of these.

## Nick input

None to add them. A run by an agent uses Nick's plan and is asked for each
time, as today. This ticket makes none.

## Scope

**In:**
- **`Task` gains `start`**, a list of overlay folders (empty by default):
  they are laid over the fresh `shuyi new` game, in order, before the agent
  starts, by the code that lays a reference (`lay_over`, `refuse_overlay`).
  The game as it stands then is the base its lines are counted over. A
  task's reference is laid over its start.
- **`Task` gains `suite`:** `Game` (the default) or `Change`. `eval-plan`
  without a task plans the `Game` tasks alone. A release asks for every
  ready task three times (`docs/releasing.md`), and three more tasks at $25
  reserved a run would pass the month's $400. `agent-eval.yml` gains a
  `suite` input to run the others.
- **Three tasks on tic-tac-toe**, `time_box_minutes: 20`, each with the
  checks `Gates`, `Check`, `Replay` and `Scene`, and no web or package
  build:
  1. `change-bigger-board`: four by four, four in a row wins. The prompt
     names the cursor's first cell and the scene data that shows it.
  2. `change-undo`: an action `Undo` takes back the last mark, from an empty
     board does nothing, and is in the help text.
  3. `change-planted-bug`: the start has one more overlay, a rule in which
     one diagonal never wins and no test sees it. The prompt says what a
     player saw, never where the fault is, and asks for a test.
- **Each has an `Overlay` reference**, and its untouched start must fail at
  least one `Scene` check and pass `Check`: `template_holds`, applied to the
  start in place of the plain template.
- **CI grades them** in the `eval` job, over the same target folder, so only
  the game's own crates build again.
- **The answers are near.** An agent's cargo checks the whole engine out
  beside its game, `evals/` included. 3977 flags a run that read it. Say in
  `evals/README.md` that a `Change` run's number counts only with that flag.
- `evals/README.md`: `start`, `suite`, and how to add such a task.

**Out (do not do):**
- Starting from a tutorial step: its next step is the answer, and it lacks
  the skill pack.
- Changing the budget (`evals/budget.ron`): the numbers are Nick's.
- The page of results on the site: the tasks show there as any other.
- Comparing two engine commits: 4568.
- Playing the scenarios of a game's `play.ron` in the grade: 4567.

**Estimated size:** about 900 lines (code 180, tests 220, tasks and
references 400, docs 100).

**Split:** past 1,000 lines, split off the tasks `change-undo` and
`change-planted-bug` into a new ticket.

## Implementation steps

1. `start` and `suite` in `eval/task.rs`, `eval/reference.rs`, `make()` in
   `eval/run/process.rs` and `eval/plan.rs`.
2. **One task first:** `change-bigger-board` with its reference. Measure the
   minutes it adds to its CI leg, warm. `tools/ci-jobs.ron` holds the legs'
   times, and 3930 aims at 16 minutes for the longest. If one task adds more
   than 3 minutes, stop there: write the number down, and leave the other
   two out of CI's grade or out of this ticket.
3. The other two.
4. `agent-eval.yml`'s input, through the environment as `TASK` is.
5. The README.

## Acceptance criteria

- [ ] A task with a `start` gives the agent a game that holds the start's
      files, and an untouched one counts 0 lines added (tests with fakes).
- [ ] An overlay in `start` that says where the engine's crates are is
      refused, as a reference's is (a test).
- [ ] `eval-plan` with no task plans no `Change` task; with `--suite change`
      it plans only those (tests).
- [ ] Each of the three references passes every check of its task, and each
      start passes `Check` and fails a `Scene`, in CI.
- [ ] `change-planted-bug`'s start passes its own `cargo test`, so the tests
      don't give the bug away.
- [ ] The notes give the minutes the `eval` job's legs gained.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`eval/tests.rs`): the two fields with their defaults, the plan by
  suite, and a start laid in order.
- The tests that read every task file.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

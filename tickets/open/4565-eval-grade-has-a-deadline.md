---
id: "4565"
title: "An agent eval's grade always ends: a game that hangs fails the check it hangs in, and the run's record is kept"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4565 — An agent eval's grade always ends

## Context

From the audit of 2026-12-22, read from the code; no hang is recorded yet.
Three auditors found it apart.

The agent runs in a time box: `wait_boxed`
(`crates/xtask/src/eval/run/process.rs`) interrupts it, then kills its
process group. The grade after it has no limit at all:

- `grade()` blocks on `grading.status()`;
- `eval-grade` runs each check through `script::System`
  (`crates/xtask/src/script.rs`), which is `Command::output()` or
  `wait_with_output()`;
- those checks run code an agent wrote: `cargo test --workspace`, `cargo
  shuyi scene`, `playtest`, `replay`.

One endless loop in a test or a rule therefore holds the job until its
`timeout-minutes`. `run_inner` writes `eval-run.json` only after `grade()`
returns, and only a folder moved into `upload/` leaves the runner. So the
run's tokens, cost, turns and minutes are lost, though the agent finished.
`with_lost` records it as `lost`, and `run_cost` counts the full
`per_run_usd`, $25 of the month's $400. By hand or before a release, a job
makes three runs of a task one after the other (`docs/releasing.md`), and
the runs after the hung one never start. The worst case is a hang in the
first: 210 minutes and three runs.

A second, smaller hole is in `plan.rs`. `JOB_SLACK_MINUTES` is a flat 30
whatever the number of runs, though each run adds its grace (2 minutes), its
`shuyi new` and its grade. Box-pushing's reference took 9.3 minutes to grade
cold in CI (3924's measure). An agent's game is graded in the `target/` it
already built, so the shortfall is possible, not shown.

4078 bounds an endless try inside `playtest` and `autobalance`. It doesn't
bound a test, a scene or a build.

## Nick input

None.

## Scope

**In:**
- **`eval-grade --minutes <n>`: one deadline for the whole grade.**
  `script::System` gains `deadline: Option<Instant>`:
  - a command still running at the deadline is killed with everything it
    started, and its check fails with `stopped: the grade's <n> minutes were
    up`;
  - a command not started by then isn't, and its check fails with `not run:
    the grade's <n> minutes were up`.
  The result is written as for any grade, so the hanging check has a name.
  Without the option nothing changes: the tutorial's scripts, the skill
  examples and `eval-reference` stay as they are.
- **The kill reaches the children:** on Unix each command starts in a
  process group of its own, killed with `signal_group`'s form (`kill -s KILL
  -- -<group>`, which needs no `unsafe`). On Windows, killing `cargo` ends
  what `cargo run` started (its job object, as
  `crates/cli/src/mcp/child.rs` says). The output is read on threads, so a
  pipe a child still holds can't block the grader after the kill.
- **A second fence in `eval-run`:** the grader starts in its own process
  group and goes through `wait_boxed`, with the deadline plus two minutes.
  When that fence closes, the run is recorded with `grade: null` and
  `grade_timed_out: true`, and staged and uploaded as any other.
- **`plan.rs`:** the flat slack becomes `SETUP_MINUTES + runs * (box + grace
  + GRADE_MINUTES)`, in the 360-minute check and in the job's timeout, with
  `GRADE_MINUTES` the value `eval-run` passes. Start from 15 and 20. Three
  runs of a 60-minute box are then 261 minutes. Five by hand are refused
  with a clear message (330 were allowed before); say so in
  `evals/README.md`.
- **Either order with 3977:** if 3977 is done, the checks run as another
  user than `eval-grade`: check that the kill still reaches them (through
  the same privilege drop, or the runner's sweep), with a test that needs a
  second user; if not, nothing to do.

**Out (do not do):**
- Whether the game can change its grade, and which user runs what: 3977.
- Stopping an agent on Windows: 3992 writes the local runner.
- A limit for each check. One deadline bounds the job, and a check that is
  slow but honest isn't failed by a guess.
- Timeouts on CI's own jobs: 3508.

## Implementation steps

1. `script.rs`: the deadline in `run` and `run_with_input`, sharing one
   function that spawns, reads both pipes on threads and waits.
2. `eval-grade`'s option, and its line in `usage.txt`.
3. `process.rs`: pass `--minutes`, start the grader in a group, and use
   `wait_boxed`. Give `record()` the new field.
4. `plan.rs`, `evals/README.md`.
5. Read the seconds of the grades there are (`eval-results`, and CI's
   `eval-results-<i>` artifacts) and check that `GRADE_MINUTES` is at least
   twice the longest.

## Acceptance criteria

- [ ] **Guard:** a check whose command sleeps for an hour, under a deadline
      of one second: the grade ends, that check fails naming the deadline,
      the checks before it keep their verdicts, and those after it say `not
      run` (a test, on each system).
- [ ] A command that started a child holding its output open is ended with
      that child (a test on Unix).
- [ ] A fake grader that never ends: the run is uploaded with its tokens and
      cost, `grade: null` and `grade_timed_out: true`, and the next run
      starts (a test, Linux).
- [ ] `plan()` gives the timeouts for 1, 3 and 4 runs of a 60-minute box, and
      refuses 5 with the reason (a table test).
- [ ] A grade with no `--minutes` runs its commands as today (its tests pass
      unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`script.rs`): the deadline before a start, during a run, and with
  input on stdin.
- Unit (`eval/run`): the fence, over fake tools, Linux only.
- Unit (`plan.rs`): the table above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*

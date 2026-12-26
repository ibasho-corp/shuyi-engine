---
id: "3977"
title: "An eval's grade can't be changed by the game, and its record says what the agent read and when it reached each milestone"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2525"]
nick_input: none
completed:
---

# 3977 — An eval's grade the game can't change, and what the agent read and when

## Context

From 3951's review (#959). 2525's plan runs the agent and the grade as
their own unprivileged user, `eval-agent`. It kills every process of
that user before the grade and again after it, and hands the grade's
result back through a fresh folder that root makes. That keeps the agent
from forging the result. It doesn't keep out the game's own code: the
grade runs the agent's game (`cargo test`, `cargo shuyi run`, the
export), as `eval-agent`, while `eval-grade` writes its result. A game
that writes to the result's path, or swaps it for a link while a check
runs, can change its own grade.

This is older than 3951: every grade of an agent's game runs that game's
code. It matters once 2525 publishes results.

**The answers are in reach too** (audit of 2026-12-21). A run makes its game
with `--engine-rev`, a git dependency, and its own `CARGO_HOME`
(`crates/xtask/src/eval/run/process.rs:370`, `:322`), so cargo checks the
whole repository out beside it. That holds `evals/tasks/*.ron` (the checks),
`evals/references/tic-tac-toe`, `examples/snake` (snake's reference) and
`site/tutorial/10-ship` (box-pushing's). A smoke test's agent read the
engine's source 23 times. Nothing says any run opened a reference, and the
record can't show it: transcripts aren't kept, and no count is.

Anyone can read snake and the tutorial. The checks and tic-tac-toe's answer
are the real leak.

**A record holds totals only.** It has the wall time, cargo's time, the
turns, the tokens and the cost. `ClaudeCode::read`
(`crates/xtask/src/eval/agent.rs:143`) looks at the first and the last event
and skips every tool call, and the runner then deletes `agent.jsonl`
(`run/process.rs:558`). So nobody can say how long a run read before its
first edit, when its game first built, or how long it went on after its
first passing check, and no later work can recover it.

Amended 2026-12-22 (audit): the record also holds when the run reached each
milestone.

## Nick input

None.

## Scope

**In:**
- The grade's result can't be written by the code it runs: the checks
  run as `eval-agent`, and `eval-grade` itself as another user, writing
  its result in a folder `eval-agent` can't write. The checks are
  already child commands of `eval-grade` (`script::Runner`), so it
  drops privileges for each check alone. Not a pipe to the runner: with
  the grader and the checks under one user, a check could open the
  grader's `/proc/<pid>/fd/1` and write into the stream.
- A test with a fake game whose check tries to rewrite the result, and
  one that swaps it for a link: the recorded grade is the grader's.
- **What the agent read, as counts:** each record gains numbers taken from
  the agent's stream before it is deleted, never its text: `docs` queries,
  MCP calls, reads of engine source, reads under `evals/`, reads of the
  task's reference, failed commands, and the calls of each tool. A tool the
  runner doesn't know is counted as `other`, so its name stays out. They are
  optional fields, so older records still parse.
- **When it reached each milestone**, in seconds from the agent's start:
  `first_edit`; `first_build_ok`, the first command or MCP call that built
  the game and succeeded; `first_look`, the first `scene`, `frame_png` or
  `run` that succeeded; `first_checks_ok`, the first `check` or `verify`
  that passed; and `last_edit`. One never reached is null. The summary
  (`crates/xtask/src/eval/record.rs`) gains their medians.
- **The runner stamps the events**, so no agent's own times are trusted.
  `wait_boxed` already wakes every 50 ms: there it notes how long
  `agent.jsonl` has grown, and when. The child keeps writing to its file,
  with no pipe that a process left running could hold open.
- **Either order with 2562:** if 2562 is done, its stream counter is a
  module under `crates/xtask/src/eval/`: add these counts and times there;
  if not, write the reader here as such a module, and 2562 adds its own
  rules to it.
- **Either order with 4565:** if 4565 is done, `eval-grade` kills a check
  that is still running at the grade's deadline (`script::System`'s
  `deadline`): once the checks run as another user, make that kill go
  through the same privilege drop, or leave it to the runner's sweep, and
  test it with a second user; if not, nothing to do (4565 checks that its
  kill reaches the checks' user).
- **A run that read `evals/`** is flagged in its record and on the site's
  page, and isn't counted in the pass rate.
- **A task whose reference is public** (an example, the tutorial) says so on
  the page.

**Out (do not do):**
- Taking `evals/` out of the checkout: cargo fetches the repository whole,
  and an install from crates.io won't carry it after the release.
- 2525's runner itself (2525 builds it), except the launch of
  `eval-grade` as its own user and its result folder, which `eval-agent`
  can't write (step 1); the eval's tasks and checks.

**Estimated size:** about 650 lines (the privilege drop and the runner 150,
the counts, the times and the page 230, tests 270).

It should land before a release's eval numbers go on the site.

## Implementation steps

1. **From 2525 (done):** in its runner (`grade()` in
   `crates/xtask/src/eval/run/process.rs`, which grades as `eval-agent`
   through `Tools::as_agent`), change only the launch: `eval-grade` as
   its own user, its result folder owned by that user and closed to
   `eval-agent`.
2. Change `eval-grade` as the choice needs (`crates/xtask/src/eval/grade.rs`).
3. The stamps in `wait_boxed`, a list of the file's length and the time at
   each growth. `Adapter::read` takes them beside the stream's text.
4. The counts and the times: in the shared module, over what the adapter
   reads of each tool call and its result; then the record, its merge, its
   summary and the page.
5. The tests above, Linux only where they need a second user.

## Acceptance criteria

- [ ] A check of the graded game can't change the result 2525 records
      (tests: a rewrite, a link, and a write through the grader's
      `/proc` entries).
- [ ] A made-up stream that opens the task's reference and a file under
      `evals/` gives the right counts, and the record is flagged (a test).
- [ ] A made-up stream with known arrival times gives the expected five
      milestones, and one whose game never built has `first_build_ok` null
      (a test).
- [ ] The page shows a flagged run apart and leaves it out of the pass rate,
      and names each task whose reference is public.
- [ ] No text of a stream reaches a record, an unknown tool's name included
      (a test).
- [ ] `eval-grade`'s result is the same as before for an honest game
      (its tests).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, Linux only: a fake check that rewrites the result, one that
  links it, and one that writes to the grader's `/proc/<pid>/fd/1`.
- Unit: the counts and the milestones over made-up streams; the page's
  flagged run.

## Completion notes

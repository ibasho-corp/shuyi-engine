---
id: "3977"
title: "An eval's grade can't be changed by the game, and its record says what the agent read"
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

# 3977 — An eval's grade the game can't change, and what the agent read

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
  the agent's stream while it runs, never its text: `docs` queries, MCP
  calls, reads of engine source, reads under `evals/`, reads of the task's
  reference, and failed commands. They are optional fields, so older records
  still parse.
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

**Estimated size:** about 500 lines (the privilege drop and the runner 150,
the counts and the page 150, tests 200).

It should land before a release's eval numbers go on the site.

## Implementation steps

1. **From 2525 (done):** in its runner (`grade()` in
   `crates/xtask/src/eval/run/process.rs`, which grades as `eval-agent`
   through `Tools::as_agent`), change only the launch: `eval-grade` as
   its own user, its result folder owned by that user and closed to
   `eval-agent`.
2. Change `eval-grade` as the choice needs (`crates/xtask/src/eval/grade.rs`).
3. The counts: beside the stream's reader in `crates/xtask/src/eval/agent.rs`,
   then the record, its merge and the page.
4. The tests above, Linux only where they need a second user.

## Acceptance criteria

- [ ] A check of the graded game can't change the result 2525 records
      (tests: a rewrite, a link, and a write through the grader's
      `/proc` entries).
- [ ] A made-up stream that opens the task's reference and a file under
      `evals/` gives the right counts, and the record is flagged (a test).
- [ ] The page shows a flagged run apart and leaves it out of the pass rate,
      and names each task whose reference is public.
- [ ] No text of a stream reaches a record (a test).
- [ ] `eval-grade`'s result is the same as before for an honest game
      (its tests).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, Linux only: a fake check that rewrites the result, one that
  links it, and one that writes to the grader's `/proc/<pid>/fd/1`.
- Unit: the counts over a made-up stream; the page's flagged run.

## Completion notes

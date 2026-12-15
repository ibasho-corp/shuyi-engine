---
id: "3977"
title: The scheduled eval grades an agent's game where its code can't change its own result
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2525"]
nick_input: none
completed:
---

# 3977 — The scheduled eval's grade isolated from the game it grades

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

**Out (do not do):**
- 2525's runner itself (2525 builds it), except the launch of
  `eval-grade` as its own user and its result folder, which `eval-agent`
  can't write (step 1); the eval's tasks and checks.

**Estimated size:** about 250 lines (the privilege drop in `grade.rs`, 2525's
text or runner, and the two tests).

## Implementation steps

1. **From 2525 (done):** in its runner (`grade()` in
   `crates/xtask/src/eval/run/process.rs`, which grades as `eval-agent`
   through `Tools::as_agent`), change only the launch: `eval-grade` as
   its own user, its result folder owned by that user and closed to
   `eval-agent`.
2. Change `eval-grade` as the choice needs (`crates/xtask/src/eval/grade.rs`).
3. The tests above, Linux only where they need a second user.

## Acceptance criteria

- [ ] A check of the graded game can't change the result 2525 records
      (tests: a rewrite, a link, and a write through the grader's
      `/proc` entries).
- [ ] `eval-grade`'s result is the same as before for an honest game
      (its tests).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, Linux only: a fake check that rewrites the result, one that
  links it, and one that writes to the grader's `/proc/<pid>/fd/1`.

## Completion notes

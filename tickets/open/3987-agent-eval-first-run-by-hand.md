---
id: "3987"
title: "The agent eval's first run by hand: tic-tac-toe once on main, its record on eval-results, and what it shows fixed or ticketed"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: ["2525"]
nick_input: setup
completed:
---

# 3987 — The agent eval's first run by hand

## Context

2525 built the scheduled agent eval: `.github/workflows/agent-eval.yml`,
`cargo xtask eval-plan`, `eval-run` and `eval-record`, and
`evals/budget.ron`. Its last criterion, one run by hand, couldn't be met
in its own PR: the workflow can be started by hand only once it is on
`main` (`workflow_dispatch` reads the default branch's file), and the
`agent-eval` environment and its token allow only `main`. So the first
real run, and whatever it shows the fakes of 2525's tests didn't, is
this ticket.

## Nick input

**Setup** (Nick's alone, as 2525 gave it), unless already done:

1. In PowerShell, `claude setup-token`; sign in, and copy the token it
   prints (it keeps it nowhere).
2. On GitHub, the repository's Settings, Environments, New environment:
   `agent-eval`. Under "Deployment branches and tags", "Selected branches
   and tags", add `main`. Add the environment secret
   `CLAUDE_CODE_OAUTH_TOKEN` with the token.

## Scope

**In:**
- Start "Agent eval" by hand on `main` (`gh workflow run agent-eval.yml
  --ref main -f task=tic-tac-toe -f runs=1`) and read each job.
- Fix in the eval's code what the real run shows wrong (the container's
  user, permissions, paths, the MCP server's start, the artifacts'
  paths, the data branch's first push), each with a test where the fakes
  can hold it.
- The run's record (`mcp_connected` true, a `cost_usd`, its tokens) on
  `eval-results`, and in this ticket's PR.
- **From 2525 (done):** check in the container that `eval-agent` can't
  write into `$RUNNER_TEMP/upload/` or `staging/` (a step that tries, as
  `eval-agent`, before the agent starts, and fails the job if a write
  succeeds): 2525's tests run with no second user, so they hold the
  folders' mode (700, root's) but not the refusal itself.

**Out (do not do):**
- Changing the budget or the schedule (Nick's, `evals/budget.ron`).
- What the numbers say about the engine: a ticket each (2525's **Out**).

**Estimated size:** about 100 lines, depending on what the run finds.

## Implementation steps

1. Check the setup is done (`gh api repos/ibasho-corp/shuyi-engine/environments/agent-eval`).
2. Run it; fix and re-run until a run finishes with its record pushed.
3. Put the record in the PR.

## Acceptance criteria

- [ ] One run by hand on tic-tac-toe finished with `mcp_connected` true,
      a `cost_usd` and its tokens, and its result is on the
      `eval-results` branch and in the PR description.
- [ ] `eval-agent`'s writes into `upload/` and `staging/` are refused in
      the container, and a step holds it.
- [ ] Each fix has a test where the fakes can hold it.
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- The run by hand; a test for each fix.

## Completion notes

*(Filled in by the session that completes the ticket.)*

## Progress

- Setup checked: `agent-eval` exists, `main` only, its secret set.
- Run 1 (run 49643890114): the agent ran 13 minutes and exited; the run
  was lost, "a process of the agent's user was left after its run":
  zombies, which `pgrep -u` counts and the container's `tail -f
  /dev/null` never reaps. Fixed: `running` skips zombies, the run job's
  container has `--init`; tests for both. The data branch's first push
  worked (a lost entry). Added `fenced`, the write probe. Nick merges
  each fix (2026-12-15): the fixes went to 3997, PR #996. Next: once it
  merges, merge `main` here (its code replaces this branch's copy), then
  run 2.

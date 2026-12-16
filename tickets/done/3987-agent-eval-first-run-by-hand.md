---
id: "3987"
title: "The agent eval's first run by hand: tic-tac-toe once on main, its record on eval-results, and what it shows fixed or ticketed"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["2525"]
nick_input: setup
completed: 2026-12-15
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

- [x] One run by hand on tic-tac-toe finished with `mcp_connected` true,
      a `cost_usd` and its tokens, and its result is on the
      `eval-results` branch and in the PR description.
- [x] `eval-agent`'s writes into `upload/` and `staging/` are refused in
      the container, and a step holds it.
- [x] Each fix has a test where the fakes can hold it.
- [x] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- The run by hand; a test for each fix.

## Completion notes

Two runs by hand, both `gh workflow run agent-eval.yml --ref main -f
task=tic-tac-toe -f runs=1`:

- **Run 1**, [49643890114](https://github.com/ibasho-corp/shuyi-engine/actions/runs/49643890114),
  at `284988458`: the agent worked 13 minutes and exited, then the run
  was lost, "a process of the agent's user was left after its run". Only
  a zombie outlives `pkill -KILL` for the sweep's two seconds: the
  agent's orphans go to the container's first process, `tail -f
  /dev/null`, which reaps nothing, and `pgrep` counts zombies. The
  record job made `eval-results` (an orphan, its first push worked) with
  one `lost` entry.
- **The fix**, ticket 3997 (#996, merged as `81b3000`): `process::running`
  skips zombies in every sweep's check, the run job's container has
  `options: --init`, and `process::fenced` (this ticket's write probe)
  rode along so run 2 could show it. Nick merges each fix (his answer in
  this session, 2026-12-15): the workflow runs only from `main`.
- **Run 2**, [49703947506](https://github.com/ibasho-corp/shuyi-engine/actions/runs/49703947506),
  at `4122957ea`: all three jobs passed. The probe, in the run's log:
  `cannot create /__w/_temp/staging/eval-agent-probe: Permission denied`,
  and the same for `upload/`. The record, on `eval-results` (`7db83cb`):
  `mcp_connected` true, `cost_usd` 3.18, tokens 102 input, 43,125
  output, 5,890,000 cache read, 142,725 cache written, 59 turns, agent
  503.7 s of a 60 minute box (wall 689.8 s, cargo 186.1 s), not timed
  out, no problems reported, the grade 16 of 16 (783 lines added, 1,100
  removed, 12 files).

What run 2 showed wrong, fixed here: its grade listed "an agent's own
time against the hour" as unmeasured, waiting for 2525, done. The record
holds it (`agent_seconds`, `timed_out`). The entry goes from the four
tasks, and the class is closed: `reference::done_waits` now reads the
`unmeasured` entries' tickets too, not only `waits_for`, and
`no_task_of_the_repository_waits_for_a_ticket_that_is_done` fails a task
that names a done ticket in either. `evals/README.md` says so.

Found along the way: ticket 4106 (in #996), a `crates/ui` property test
that drew a 0 ms fade, a cut, and asserted the old frame.

What the numbers say about the engine is no ticket here (2525's
**Out**): one run is no rate. Nothing in it looked wrong to ticket.

No break: xtask and eval data only.

Follow-ups: none

Coordinated: no peers' files overlapped (2338, 3995, 3994, 3996 and
3775 told theirs; none touched the eval).

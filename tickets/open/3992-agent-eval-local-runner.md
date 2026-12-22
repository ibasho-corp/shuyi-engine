---
id: "3992"
title: "The agent eval's local runner: `cargo xtask eval-run --local` runs the vendor's own CLI on the person's machine with their own login, past GitHub's job limit, its results kept private"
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

# 3992 — The agent eval's local runner

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of
2026-12-15*; `docs/decisions.md`, *a one-week sprint toward agent-made
games that look finished*, `D-2026-12-14.8`: overnight runs use Claude
Code only for now, through the vendor's own CLI on Nick's machine, and a
run's log, score and game stay private unless Nick says one is good
enough to show). The sprint amended 2525 with this runner, the day 2525
was done: 2525 built the CI runs (`cargo xtask eval-plan`, `eval-run`,
`eval-record`, `.github/workflows/agent-eval.yml`), so the runner is a
ticket of its own. An overnight run needs it: a 720-minute box
is past GitHub's 360-minute job limit.

The sprint's two notes on 2525, moved here:

> add a local runner, `cargo xtask eval-run --local`, that launches the
> vendor's own CLI (Claude Code for now; Codex maybe later) with the
> person's own login on their machine, never an SDK on a subscription
> (decision of 2026-12-08), so a 720-minute box past GitHub's 360-minute
> job limit is possible (4005). Each run's log (tool calls, MCP calls
> against source reads, failures) is kept outside the checkout.
> **Results stay private** unless Nick says a run is good enough to show
> (decision of 2026-12-14).

> the refusal outside CI (`GITHUB_ACTIONS` not `true`) stays for every
> mode but `--local`, and an acceptance test checks that `--local` runs
> outside CI while the others still refuse.

What 2525 left to build on (`crates/xtask/src/eval/`): the Claude Code
adapter (`agent.rs`: its command line, how its stream reads), the run's
pure parts (`run.rs`: the first message, the cargo log's union, the MCP
entry from `mcp install --dry-run`, the record, the key search), and the
Linux process part (`run/process.rs`: `Tools`, the time box, SIGINT then
the group's kill, the sweeps of the agent's user, the grade, the staging
and upload). The process part is `#[cfg(unix)]`, and Nick's machine is
Windows 11 (`AGENTS.md`, *Environment*).

## Nick input

None. The local runner uses the person's own Claude Code login, no
secret and no environment.

## Scope

**In:**
- `cargo xtask eval-run --local --task <id> [--runs <k>] [--out <dir>]`:
  runs outside CI on the person's machine, Windows included; the other
  modes still refuse outside CI (an acceptance test, as the note says).
  `--out` defaults to a folder outside the checkout.
- The run as 2525's, where the machine allows: a fresh `shuyi new` game,
  the task's prompt, the run line and the cap, the MCP entry, the
  `cargo` wrapper's log, the box (the task's `time_box_minutes`, 720 for
  4005's long task), the grade, the record. On Windows, the box's stop and the
  kill of what the agent started use a job object or the platform's own
  tool, as `run/process.rs` uses a process group on Linux; no second user
  is made on the person's machine.
- The run's log (tool calls, MCP calls against source reads, failures)
  and its record kept in the output folder, never committed, never
  uploaded: results stay private unless Nick says one is good to show.
- `AGENTS.md`'s line "Never run mutation testing or `cargo xtask
  eval-run` on Nick's machine" narrowed to the modes that aren't
  `--local`; `evals/README.md`'s *The agent runs* gains the local runner.

**Out (do not do):**
- The long task (4005) and the rubric over the contact sheet (4257); publishing any run (2884
  is the CI eval's page, and an overnight run is shown only on Nick's
  word, 2885).
- Codex (3986).

**Estimated size:** about 700 lines (the Windows stop, the mode, the
log, the tests with fakes).

## Implementation steps

1. Read 2525's `run.rs` and `run/process.rs`; split what is the
   platform's (the stop, the sweep, the user) from what is the run's.
2. Write `--local` and the Windows stop, with tests on fakes on each
   system.
3. Update `AGENTS.md` and `evals/README.md`.

## Acceptance criteria

- [ ] `eval-run --local` runs outside CI; every other mode still exits 2
      there (a test runs the binary).
- [ ] A run past its box is stopped, and nothing it started is left, on
      Linux and on Windows (tests with fakes).
- [ ] Its log and record are in the output folder, outside the checkout.
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit, each system: a run with fakes that finishes, and one past a
  one-second box.
- Integration: `--local` without `GITHUB_ACTIONS` starts; the CI mode
  without it exits 2.

## Completion notes

*(Filled in by the session that completes the ticket.)*

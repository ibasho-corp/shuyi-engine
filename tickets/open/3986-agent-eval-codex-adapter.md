---
id: "3986"
title: "The agent eval runs OpenAI's Codex CLI too, on Nick's ChatGPT plan, beside Claude Code"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: ["2525"]
nick_input: none
completed:
---

# 3986 — The agent eval runs Codex too

## Context

2525 runs a real coding agent on each ready task of the eval in CI, by
hand and before each release, within `evals/budget.ron`, and its first agent is Claude Code on
Nick's subscription. Asked which agents run the eval, Nick said on
2026-12-14: "claude code now, codex later, but not on critical path"
([`docs/decisions.md`](../../docs/decisions.md), `D-2026-12-14.13`). So
this ticket blocks nothing, and nothing waits for it.

Each agent is one small adapter type in `crates/xtask/src/eval/agent.rs`:
its program, the variable that holds its credential, the variables that
would take over from it, its command line, and how its stream reads into
the model, the MCP server's state, the cost, the turns and the tokens.

## Nick input

**Setup**, before the hand run (Nick's alone): make Codex's credential
for CI on his ChatGPT plan (whatever its CLI documents for
non-interactive use on the day), and add it as a secret of the
`agent-eval` environment, named as the adapter's `key()` says. The
session gives him the exact steps.

## Scope

**In:**
- A `Codex` adapter in `agent.rs`, read from Codex's documentation on
  the day (`codex exec`, its JSON event stream, its sandbox and approval
  flags, its MCP configuration, its usage or cost events), with a test on
  a fixture stream written from those documents.
- Its entry in `evals/budget.ron` (`id`, the npm package and its exact
  version, the model).
- What the run needs that Claude Code's didn't: its MCP entry if not
  `.mcp.json` (`shuyi mcp install --dry-run` prints Codex's too, or the
  adapter writes it), and the workflow's step giving the agent's step its
  secret, the YAML test extended to it. Codex's sandbox is documented as
  having no network and no writes outside the workspace by default: read
  that on the day, and if it holds, a step before the agent's fetches what
  the game needs (the pinned toolchain, and `cargo fetch` for the engine
  and its crates), as a new game's first build needs both and nobody is
  there to approve.
- `evals/README.md` and `docs/continuity.md`, if it exists, for the new
  secret.

**Out (do not do):**
- Any change to how runs are planned, graded, staged or recorded (2525).
- Other agents (Gemini, Cursor): a ticket each, if Nick picks them.

**Estimated size:** about 300 lines.

## Implementation steps

1. Read Codex's non-interactive documentation on the day; write the
   adapter and its fixture test.
2. Add it to the budget and the workflow; give Nick the setup steps.
3. Run it once by hand on tic-tac-toe, `runs: 1`, and put the record in
   the PR.

## Acceptance criteria

- [ ] The adapter reads its fixture stream into the model, the MCP
      server's state, the cost or usage, the turns and the tokens.
- [ ] Only the agent's step gets Codex's secret (the YAML test).
- [ ] One run by hand recorded on `eval-results`.
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: the stream fixture; the command line asks nothing and names the
  MCP server.
- The one run by hand.

## Completion notes

*(Filled in by the session that completes the ticket.)*

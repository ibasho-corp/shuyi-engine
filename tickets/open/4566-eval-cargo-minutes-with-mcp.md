---
id: "4566"
title: "An eval run's cargo minutes include the builds the MCP server starts, and its log keeps failed and killed calls"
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

# 4566 — An eval run's cargo minutes are right when the agent uses MCP

## Context

From the audit of 2026-12-22, read from the code. The agent eval splits a
run's time into `cargo_seconds` and `agent_seconds` (the rest). That split
says whether faster builds or fewer agent steps would help more. It comes
from a `cargo` first on the agent's `PATH`, which runs the real one and
**then** appends `start end args` to `cargo.log`
(`crates/xtask/src/eval/run.rs`, `wrapper` and `cargo_seconds`). Three
things go wrong:

- **Builds the server starts are counted as the agent's thinking.** The MCP
  entry of a new game is `cargo shuyi mcp`, a `cargo run`. Cargo sets
  `CARGO` to its own real path for the program it runs, and every build that
  `shuyi` starts for `start`, `step` or `check` goes through
  `crate::cargo()`, which prefers `CARGO` (`crates/cli/src/lib.rs`). So those
  builds never meet the wrapper.
- **The server itself may count as a build.** Its `cargo shuyi mcp` call
  lives as long as the session. When it ends by itself, the wrapper logs one
  line that covers the run, and `agent_seconds` would be near 0. When it is
  killed, nothing is logged, its own first build included. This is what the
  code allows. It hasn't been seen: the one good run recorded cargo at 186 s
  of 690 s, which rules the first case out for that run.
- **Failures leave no trace.** The wrapper knows the exit code and doesn't
  log it. A call killed at the time box leaves no line at all.

3745 moves agents from the shell to MCP. The split would then change with no
change in speed.

## Nick input

None.

## Scope

**In:**
- **Two lines a call.** Before cargo runs, `start <id> <ns> <args>`; after
  it, `end <id> <ns> <exit code>`. The id is the wrapper's process id with
  its start time, so it is never reused.
- **When the program starts, a third.** Cargo runs a built program through
  `CARGO_TARGET_<TRIPLE>_RUNNER` when that is set. The run sets it, for the
  Linux target the eval uses, to a small script beside the wrapper. It
  appends `ran <id> <ns>` (the id handed down by the wrapper in a variable),
  sets `CARGO` to the wrapper, and `exec`s the program. So a build that
  `shuyi` starts, from the shell or inside the server, goes through the log,
  and each call says how much of it was the build.
- **`cargo_seconds`** stays the union of intervals, with two changes:
  - a call that runs the server or its host (the argument `mcp` or
    `mcp-host`) counts from its `start` to its `ran`;
  - a call with no `end` counts to the agent's exit.
- **The record gains** `cargo_calls`, `cargo_failed` (an `end` with a
  non-zero code), `cargo_killed` (no `end`), and `cargo_build_seconds` (the
  union of `start` to `ran`, or to `end` for a call that ran no program).
  They are optional fields, so older records still parse. `summary.json`
  gains the median of `cargo_failed`.
- **An old log still reads:** a line that starts with a number is today's
  format, since a run's artifact is kept 30 days.
- **Either order with 2562:** if 2562 is done, its friction score reads
  today's format: make it count failed calls from the `end` lines here; if
  not, nothing to do (2562 reads the `end` lines).
- `evals/README.md`, *Reading `results.json`*.

**Out (do not do):**
- A change to `shuyi`, the template or the game's MCP entry: a user's server
  must run as it does today.
- The time the warm host spends playing (`playtest` inside `mcp-host`): it
  is neither a build nor told apart. `evals/README.md` says so.
- The wrapper on Windows: 3992 writes the local runner and its own.
- Counts from the agent's stream (which tools it called): 3977.

## Implementation steps

1. Check the runner variable first, by hand on Linux in a scratch game: a
   script that logs and `exec`s, `cargo shuyi check` with it set, and a
   build before and after with no unit rebuilt. If the variable makes cargo
   rebuild anything, stop: set it from the first build on, or give the MCP
   entry a script instead, and write which.
2. Check that the MCP client passes its environment to the server it
   starts. If it passes only a few variables, `ran` lines from the server
   are missing: then write the variable into the eval's MCP entry (`env`),
   which the runner already makes for the run (`mcp.json`).
3. Write the two scripts (`wrapper` and `runner`) in `run.rs`, share both
   with the agent's user as `process.rs` does the wrapper, and add the
   variable to `agent_env`.
4. Rewrite the reader: parse into calls, then the four numbers.
5. The record, its merge (`record.rs`) and the README.

## Acceptance criteria

- [ ] **Guard:** a fake server that lives for the whole run and starts one
      build of about one second gives a `cargo_seconds` of about 1, when the
      server ends by itself and when it is killed (a test, Linux).
- [ ] A log with a failed call, a call with no `end` and two nested calls
      gives the right counts, and nested time counts once (tests).
- [ ] A log in today's format gives the same `cargo_seconds` as before (a
      test over a kept line).
- [ ] A build in a scratch game with the runner variable set rebuilds
      nothing (step 1; the notes hold the command and its output).
- [ ] A record written before this ticket still summarizes (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`run.rs`): the reader over made-up logs, both formats.
- Unit, Linux (`run/process.rs`'s tests): both scripts run for real, with a
  fake cargo and a fake program.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*

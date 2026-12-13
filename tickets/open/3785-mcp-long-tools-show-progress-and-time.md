---
id: "3785"
title: The MCP server's long tools say how far they have got while they run, and how long they take
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 3785 — Long MCP tools show progress and time

## Context

The harness audit of 2026-12-13 (see 3945's Context), on the `shuyi`
MCP server in `crates/cli`. The post: an agent can't plan around a limit
or a duration it can't see. ADR-0159 runs the long tools (`start`,
`playtest`, `autobalance`, `verify`, `bake`, `export`) as MCP tasks,
which fixed stopping them (3436). Two gaps remain:

- **No progress.** `crates/cli/src/mcp/tasks.rs`'s `detailed` sets
  `statusMessage` only for a failed task; a working one reports only
  `working`. Nothing in `crates/` handles `_meta.progressToken`. A cold
  `start` takes minutes, and the agent can't tell a slow build from a
  hung one, whether to wait or cancel, or whether to do other work
  meanwhile. 3436 named this gap ("the agent has no way to see progress
  or stop it").
- **No duration.** `START` (`crates/cli/src/mcp.rs`) says "Build the
  game's tool program and start its game headless". The code knows a
  cold build is long (`tools/mcp-check/check.py` allows 45 minutes in
  CI; 3436 saw one outlast 300 s). The agent reads a long silence as a
  hang, or calls `start` again after a small edit expecting it to be
  instant. `playtest` takes no time limit; `autobalance` has one, "no
  limit if left out".

## Nick input

None.

## Scope

**In:**
- A working task's `statusMessage` says what it is doing and how far,
  updated as it goes: a build from cargo's JSON messages, as units
  finished and elapsed time ("building: 212 units done, 3m10s"; cargo's
  JSON gives no planned total, so no denominator unless a supported
  source for one is found), `autobalance` ("evaluation 14/100, best
  distance 3, 41s"), `playtest` ("bot greedy: 120/500 tries"),
  `verify` ("scenario 3/7"), `bake` and `export` by their stages.
- A call that carries `_meta.progressToken` also gets
  `notifications/progress` with `progress` and, where known, `total`,
  task or not.
- `START`'s description: the first call in a fresh worktree builds from
  cold (minutes); later calls rebuild what changed (seconds).
  `StartOutput` gains `build_seconds` and whether the build was cold.
- `playtest` takes `time` (seconds) as `autobalance` does, stopping with
  what it has; both answers report elapsed seconds and seconds per try.
- `docs/contract.md`'s *Tasks* and the tools' schemas.

**Out (do not do):**
- Changing poll intervals, task lifetimes or cancel.
- Wall-clock inside any game result: times are reported beside results,
  never folded into them (determinism, ADR-0002).

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. Read `mcp/tasks.rs`, `mcp/server.rs`, `mcp/forward.rs` (forwarded
   tasks, ADR-0162) and where each long tool runs.
2. A progress handle the tools write to (stage, done, total, elapsed),
   read by `detailed` and by a progress-notification sender.
3. The build's progress from `cargo --message-format=json`; each tool's
   own counters.
4. `START`'s text, `build_seconds`; `playtest`'s `time`.
5. Schemas (`crates/cli/schemas`), the contract version rule
   (ADR-0150: additive fields don't break), `docs/contract.md`.

## Acceptance criteria

- [ ] A cold `start` as a task shows a changing `statusMessage` with
      units built and elapsed time.
- [ ] A call with a `progressToken` gets progress notifications.
- [ ] `StartOutput` has `build_seconds` and cold or warm.
- [ ] `playtest` stops at `time` with its results so far.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the progress handle; `detailed` with a working task.
- Integration: a task's status changes between polls (a fake long tool);
  progress notifications for a token; `playtest` with `time`.

## Progress

- Steps 1-5: progress handle (crates/cli/src/progress.rs), host progress lines, cargo JSON build progress, tasks statusMessage and notifications, deferred calls with a token, StartOutput build_seconds/cold_build, playtest time, schemas and docs done; lib tests pass. Next: clippy, full tests, gates --fast, completion notes.

## Completion notes

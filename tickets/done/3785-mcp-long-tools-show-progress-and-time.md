---
id: "3785"
title: The MCP server's long tools say how far they have got while they run, and how long they take
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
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

- [x] A cold `start` as a task shows a changing `statusMessage` with
      units built and elapsed time.
- [x] A call with a `progressToken` gets progress notifications.
- [x] `StartOutput` has `build_seconds` and cold or warm.
- [x] `playtest` stops at `time` with its results so far.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the progress handle; `detailed` with a working task.
- Integration: a task's status changes between polls (a fake long tool);
  progress notifications for a token; `playtest` with `time`.

## Completion notes

What was done:

- `crates/cli/src/progress.rs`: a `Step` (its words, `done`, `total`) a
  long tool reports with `progress::report`, heard by whoever runs it on
  the same thread (`progress::reporting`), nobody on the command line.
  `pool::run_until` runs the tries with a time limit and counts them as
  they end, on the calling thread.
- The tools' counters: `playtest` (`tries 120/500`, its tries now played
  seed by seed so a time limit keeps the seeds every entrant finished),
  `autobalance` (`evaluation 14/100, best distance 3`), `verify`
  (`scenario 3/7: <name>`), `bake` and `export` by their stages.
- The game's tool program: `shuyi mcp-host` writes each step on a line
  after `shuyi-mcp-progress ` before its reply; the server runs it with
  `cargo run --message-format=json-render-diagnostics` (the compiler's
  errors still rendered on stderr) and reads cargo's messages until
  `build-finished`: `building: 212 units done`, then the build's time and
  whether it compiled a crate that isn't in a folder (cold).
- The server: a working task's `statusMessage` is its step and the time
  it has run (`building: 212 units done, 3m10s`); a call with
  `_meta.progressToken` hears `notifications/progress` (`progress` always
  rising, `total` where known); a forwarded call says the steps of the
  server that answers it. A long tool's call with a `progressToken` from
  a client that asked for no task (the old protocol included) is a task
  kept apart, answered when it ends, so the server sends the
  notifications meanwhile; `notifications/cancelled` stops it.
- `StartOutput` gains `build_seconds` (whole seconds, rounded up) and
  `cold_build`; `START` says a fresh worktree's first build takes
  minutes, later ones seconds. `playtest` takes `time` (`--time`), and
  its answer `tries_played` and each stage's `seconds`; `autobalance`'s
  answer gains `seconds_per_try`. Schemas regenerated: no client breaks
  (`cargo xtask contract`), contract 62 kept, its new line in
  `versions.json`. `docs/contract.md` (*Tasks*, `playtest`,
  `autobalance`), the book's *Tools for agents* and the skill
  `shuyi-balance-bots` say so.

Manual evidence, at `3f54741a9` (the merge of `main`, which brought
only `docs/ROADMAP.md`): this branch's `shuyi mcp` drove
`examples/hello-grid` from a script (JSON-RPC over stdio). A `start` as a
task on 2026-07-28, with an empty `CARGO_TARGET_DIR`, polled with
`tasks/get` every 2 seconds, showed 45 statuses from `building: 23 units
done, 2s` to `building: 249 units done, 1m28s`, and completed with
`build_seconds: 89` and `cold_build: true`. The same `start` on the old
protocol with a `progressToken`, warm, heard `notifications/progress`
rising (0, then 250 units at `built in 0s; starting the game's tools`)
and answered `build_seconds: 1`, `cold_build: false`.

Deviations:

- `build_seconds` is whole seconds, not a decimal: `StartOutput` is `Eq`,
  and an `f64` would have taken that away from games.
- The tool list was over its byte budget with the new fields and words:
  the compacted output schemas now drop `default` too (it validates
  nothing, and the schema files keep it), with `START`'s and `time`'s
  words kept short.
- `playtest`'s message is `tries 120/500` over every entrant's tries, not
  per bot (`bot greedy: 120/500 tries`): the tries are played seed by
  seed, every entrant's together, so the time limit keeps whole seeds.
- A `start` answered later that a later `start` replaces is answered
  then, `SH0002` saying so (CodeRabbit on #935): with no task to read
  `cancelled` from, its caller would otherwise wait for good.
- A forwarded call is bound to the instance of the project's own server
  it was sent to: one sent to a server since replaced fails, and never
  reads the new server's reply (whose ids count from the same number),
  and its failure or cancel leaves the new server running, and the
  restart that started it standing (CodeRabbit on
  #935; forwarded tasks had this before, calls answered later would have
  got it).
- A call answered later stops on `notifications/cancelled`, as a task
  does on `tasks/cancel`: a forwarded one stops its server, whose other
  calls then answer `SH3005`. The ticket leaves cancel out, but a call
  that no longer blocks the server would otherwise be one nothing could
  stop. Cancelling the one request in the forwarded server instead
  (tried after CodeRabbit on #935) was taken out: a server of an older
  engine ignores it, runs the call on with the next ones queued behind,
  and a `start` it had finished would leave a game no session reaches.
  Such a call is no task: `tasks/get` and `tasks/cancel` don't know its
  id.

Size: 2,082 counted lines, not split: the parts read one shape, the
`Step` a tool reports, the host writes, cargo's messages become and the
server shows and sends, so a handle without the server's status and
notifications lands nothing an agent sees; and every part was written
and tested before the count passed 1,500 (`work-ticket` §3, *A split keeps
finished work*).

Breaking: shuyi-cli: mcp::host::serve: its `output` must be `'static` (an owned writer, or `std::io::stdout().lock()`), as the tool's steps are written to it while the tool runs

```migration
since: 0.1.0
what: shuyi_cli::mcp::host::serve takes an output that lives for 'static, since a long tool's steps are written to it while it runs.
old: "serve(game, project, input, output: impl Write)"
new: "serve(game, project, input, output: impl Write + 'static)"
before: |
  let mut output = Vec::new();
  serve(&game, project, input, &mut output);
after: |
  serve(&game, project, input, std::io::stdout().lock());
find: ["serve(&game, project, input, &mut output)"]
```

Behaviour: shuyi-cli: the MCP server runs the game's tool program with `cargo run --message-format=json-render-diagnostics`: cargo's JSON messages come first on its stdout (the server reads them; the compiler's errors are still on stderr)
Behaviour: shuyi-cli: `playtest` plays its tries seed by seed, every entrant's together, instead of entrant by entrant: the report is the same (`seconds_per_try` changes with the order, as with the machine)
Behaviour: shuyi-cli: a long tool's `tools/call` with `_meta.progressToken` from a client without tasks is answered when it ends, after its `notifications/progress`, while the server answers other requests
Behaviour: shuyi-cli: `tools/list`'s output schemas no longer carry `default` (the schema files do)
Behaviour: shuyi-cli: `AutobalanceOutput` gains `seconds_per_try` and `PlaytestOutput` gains `seconds`, both wall times that differ between runs: a test that compares two answers whole leaves them out as it leaves out `seconds` (Hello, Grid's `found` did)

Book: the chapter *Tools for agents* (`site/content/learn/book/tools-for-agents.md`) says what a task's status says, `progressToken`, `build_seconds` and `time`.

Skills: `shuyi-balance-bots` names `--time` and the new times.

Guides: none, nothing here is a direction, a module or a move of a game.

Game: nothing to adopt: the game builds none of these types (`gh search code --repo ibasho-corp/visions-of-shuyi` for `PlaytestOutput`, `PlaytestInput`, `StartOutput`, `AutobalanceOutput`, `seconds_per_try` and `host::serve`: its playtest has its own `seconds_per_try`, and it calls no `serve`).

Follow-ups: 3795 (a cancel stops cargo but not the game's tool program
it runs, a gap of 3436's cancel that calls answered later reach too;
CodeRabbit on #935)

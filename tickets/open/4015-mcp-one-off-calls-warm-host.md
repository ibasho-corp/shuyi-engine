---
id: "4015"
title: "The MCP server answers one-off game calls from a warm host instead of a `cargo run` per call"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3414"]
nick_input: none
completed:
---

# 4015 — The MCP server answers one-off game calls from a warm host instead of a `cargo run` per call

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Every MCP tool that runs the game starts it afresh.
`crates/cli/src/mcp/server.rs:1799-1810`: an op that runs the game calls
`self.launch.launch(&project)` on each call, and `start` does the same at
`:1913`; `crates/cli/src/mcp/child.rs:255-258` builds the `cargo` arguments
for `mcp-host`. So a `scene`, `check`, `replay` or `verify` call pays
cargo's fingerprint check, a spawn, the Windows exe copy and the game's
boot, every time.

Yet the host can already answer these ops: `crates/cli/src/mcp/host.rs:373-379`
answers any op that is not a session op with `one_off(op, input, ...)`
inside the live host. Nothing routes a one-off call to a session's host.

3414 (the blocker) records a code fingerprint at `start`, which is the
freshness check this needs; its *Out* lists one-off disk layers, but
nothing reuses a host.

The cost per call: about 0.3 s from `evals/smoke` and 3962's no-op cargo
measurement, not measured for a whole-engine tool program; a real game's
no-op cargo check is likely longer, so the factor below is a lower bound.

**Either order with 3962:** if 3962 is done, the guard's prebuilt-binary
pattern (exec the recorded executable when fresh) is the one step 6 here
follows; if not, step 6 writes it and 3962 may reuse it.

## Nick input

None.

## Scope

**In:**
- A one-off game op (`scene`, `check`, `replay`, `verify`, `frame_png`
  and the other short ops) on a project whose session is live and fresh
  is answered by that session's host, as `host.rs` already can.
- Long ops (`playtest`, `autobalance`, `export`, `bake`) keep a host of
  their own.
- Freshness: 3414's code fingerprint, plus the files folder and
  `shuyi.ron` (the `build.rs` `rerun-if-changed` inputs and
  `SHUYI_CONTENT`). Any doubt falls back to `cargo run`.
- `start` with no change since the last `start` resets the game in the
  running host instead of relaunching it.
- The CLI's `run_in_game_program` (`crates/cli/src/game.rs:783`) execs the
  recorded tool executable directly when it is fresh.

**Out (do not do):**
- A game pinned to a released engine running a prebuilt `shuyi`: 3581.
- Changing any op's answer.
- Keeping a host alive with no session.

**Estimated size:** about 1,600 lines (code 900, tests 550, docs 150).

**Split:** past 900 lines, split off steps 5-6 (`start` resetting in the
running host, and the CLI's direct exec) into a new ticket.

## Implementation steps

1. `crates/cli/src/mcp/fresh.rs`: `struct Freshness { code, files, ron }`
   built from 3414's fingerprint and a hash of the files folder's paths,
   sizes and modified times plus `shuyi.ron`'s bytes; `fn is_fresh(&self,
   project) -> bool`.
2. `server.rs`: a session records its `Freshness` at `start`.
3. Before `self.launch.launch(&project)` for a one-off op, look up a live
   session on the same project; if fresh and the op is not long, send it
   to that session's link as a one-off request and return its answer.
4. The list of long ops is one `const LONG_OPS: &[&str]` beside the
   dispatcher, with a test that every op is either in it or answerable
   by `one_off`.
5. `start` on a fresh session sends `reset` to the running host.
6. `game.rs::run_in_game_program`: when the recorded executable and its
   `Freshness` are fresh, exec it with the arguments; otherwise
   `cargo run` as now.
7. `docs/contract.md`: a line that one-off calls may be answered by the
   live session's host, with the same answers.

## Acceptance criteria

- [ ] **Guard:** with the counting fake `Launches` of
      `crates/cli/src/mcp/server/tests.rs:510`, N one-off calls on a project
      with a live session give 1 launch in total.
- [ ] **Guard:** touching a source file, or a file of the files folder,
      between two calls gives a relaunch, and the second answer shows the
      change.
- [ ] A long op (`playtest`) still gets its own host (the fake counts 2).
- [ ] `start` twice with no change launches once.
- [ ] The time of 7 `scene` calls on the grid template, before and after,
      is in the completion notes, measured with the MCP client in
      `evals/smoke` (or `cargo xtask` timing) on Nick's machine: median of
      3 runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Freshness` changes with a source edit, a files-folder edit and a
  `shuyi.ron` edit, and not with a read.
- Server tests with the counting fake `Launches`, as the guards say.
- Unit: `LONG_OPS` covers every op that can't be answered by `one_off`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

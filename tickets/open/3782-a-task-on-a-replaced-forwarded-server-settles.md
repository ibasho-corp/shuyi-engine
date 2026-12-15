---
id: "3782"
title: "An MCP task sent to another workspace's server settles when a new start replaces that server, and cancelling it never stops the new one"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3782 — A task on a replaced forwarded server settles

## Context

Found in the review of 3475 (#908), which put `verify` on MCP's task
path beside `start`, `playtest`, `autobalance`, `bake` and `export`
(`mcp::tasked`). A task whose call another workspace's server answers
(ADR-0162) keeps that work as `Away` (`crates/cli/src/mcp/server.rs`):
the workspace's path, the call and the id it was sent under. It names
the workspace, not the server instance.

The reviewer's case: a task is sent to workspace W's server; a new
`start` in W replaces that server before the task is polled. The task
then looks for its old request id on the new server, which never got
it, and so may stay `working`. `tasks/cancel` stops the workspace's
server, which is now the new one, and loses the session it started.

Check this first: a test that keeps a task (an `export`) pending on a
forwarded server, starts a first `start` there that stays pending, then
a second `start` that replaces the server (one `start` alone reuses it:
`server.rs`, where a `start` that finds one still working replaces
it), and then polls and cancels the task.
If it holds, fix it. If it doesn't, write the test as the guard anyway
and close the ticket with what you found.

## Nick input

None.

## Scope

**In:**
- `Away` names its server instance (a counter the forwarding table
  gives each server it starts), not only its workspace.
- When a server is retired (replaced or stopped), every task still
  waiting on it ends as failed, naming why ("the game's server was
  replaced by a new start").
- `tasks/cancel` of such a task stops nothing.
- The guard: the test above, over every tool `tasked` names.

**Out (do not do):**
- Tasks on this server's own host (`Work::Here`).

**Estimated size:** about 250 lines (code 100, tests 150).

## Implementation steps

1. Read `crates/cli/src/mcp/server.rs` (`Work`, `Away`, `Pending`, the
   forwarding table), `mcp/forward.rs` and `mcp/tasks.rs`.
2. Write the test of the case; see what happens.
3. The instance on `Away`, the settling at retirement, the cancel.
4. `docs/contract.md`'s *Tasks* if what a client sees changes.

## Acceptance criteria

- [ ] A task whose server a new `start` replaces ends as failed with
      why, at its next poll.
- [ ] Cancelling it leaves the new server and its session running.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the case above, in `crates/cli/src/mcp/server/tests/tasks.rs`.

## Completion notes

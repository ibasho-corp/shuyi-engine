---
id: "3782"
title: "The guard for an MCP task whose server a new start replaced covers every task tool, and its error says so"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3782 — A task whose server was replaced: the guard and its words

## Context

Found in the review of 3475 (#908). A task whose call another
workspace's server answers (ADR-0162) named only the workspace, so after
a new `start` there it could wait on the new server for ever, and
cancelling it stopped the new one.

3785 (done 2026-12-13) fixed that: `Away` names its server's `instance`
(`crates/cli/src/mcp/server.rs:281`), a replaced server's call no longer
waits, and cancel leaves the new server alone. Two things are left:

- **The guard covers two tools of seven.** The test
  `a_call_sent_to_a_projects_server_since_replaced_reads_no_reply_of_the_new_one`
  (`crates/cli/src/mcp/server/tests/tasks.rs:1071`) sends `playtest` and
  `verify`. `mcp::tasked` (`crates/cli/src/mcp.rs:1450`) also names
  `start`, `autobalance`, `bake`, `export` and `voice`.
- **The error is wrong.** The task ends with `NOT_RUNNING`, "the
  project's own server isn't running". It is running: a new `start`
  replaced the one the task was sent to. An agent that reads this starts
  the server again and loses the session it has.

## Nick input

None.

## Scope

**In:**
- The test runs over the tools `mcp::tasked` names, read from one list,
  so a tool added there is covered with no edit of the test.
- A task whose instance is gone while another runs in the same workspace
  ends with its own words: the server it was sent to was replaced by a
  new `start`, so send the call again. `NOT_RUNNING` stays for a
  workspace with no server.

**Out (do not do):**
- Tasks on this server's own host (`Work::Here`).
- How `Away` finds its server: 3785 did it.

**Estimated size:** about 80 lines (code 25, tests 55).

## Implementation steps

1. Make the names `tasked` matches a list the test can read.
2. Loop the test over it, then change the error's words.

## Acceptance criteria

- [ ] **Guard:** the test fails for any tool of `tasked` whose task waits
      on, reads from or cancels the new server.
- [ ] A replaced server's task ends with an error that says a new `start`
      replaced it. One whose workspace has no server still ends with
      `NOT_RUNNING`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the looped test and the two errors, in
  `crates/cli/src/mcp/server/tests/tasks.rs`.

## Completion notes

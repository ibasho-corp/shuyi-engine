---
id: "4537"
title: "In an engine worktree the running MCP server answers docs and explain at once, and every call while the worktree would build the same server"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp/server.rs", "crates/cli/src/mcp/forward.rs", "docs/contract.md"]
---

# 4537 — An unchanged worktree needs no second server

## Context

Found three times over by the audit of 2026-12-22.

Claude Code starts the `shuyi` server in the engine's main checkout. A call
from a session in a worktree goes to a server built in that worktree:
`Server::forward_to` (`crates/cli/src/mcp/server.rs:1422`) starts it,
whatever the call is. So the first `docs` or `explain` there compiles
`shuyi-cli` cold. ADR-0223 measured that build: 93–254 s, 1.7 GB of memory
at its peak and 1.3 GB of `target/`. A Claude Code log of 2026-12-21 shows
a `docs` and two `explain` calls in a worktree answered after 145 s; the
same `docs` tool then took 8–110 ms. (That the worktree was unchanged is an
inference from the log's times.)

The server already knows when the wait is for nothing. `Forwarding::differs`
says whether the worktree's build could differ from its own, by two git
commands over 19 inputs (`crates/cli/src/mcp/forward/origin.rs:123`). Today
that only puts the start off to the first call. ADR-0223 names the cost in
its *Consequences* ("a one-off read such as `docs` … pays that build too")
and leaves which tools could stay "a question of its own".

Two facts answer it:

- `docs` and `explain` read tables compiled into the program and nothing
  else (`dispatch`, `crates/cli/src/contract/dispatch.rs:116-117`). The
  resources already work so: `forwarded_resources` answers from the running
  server while the other isn't ready. Reading a Learn page is instant while
  searching the same page takes minutes.
- The running server can host a worktree's game: `child::Cargo` runs the
  project's own tool program in the project's root
  (`crates/cli/src/mcp/child.rs:65`).

It is worth little in total today: ADR-0223 counted 1 engine session in 231
that called any `shuyi` tool. A first answer after minutes is one likely
reason. It helps only worktrees of the engine: a server that `cargo run`
didn't start from a clean checkout always "differs", so a game's sessions
stay as they are.

## Nick input

None.

## Scope

**In:**
- **`docs` and `explain`** are answered by the running server when the
  other one isn't ready, and start none. When the worktree differs, a limit
  names the commit the answer is from
  (`Origin::commit`). When its server is ready, the call goes there, as the
  resources do.
- **Every other call**, `start` among them, is answered by the running
  server while no server runs for that workspace and `differs` is false. It
  is asked again for each call, its answer kept for 2 seconds, so the first
  edit of the engine in the worktree sends the next call to a server built
  there.
- A live session stays with the server that started it; a `start` after an
  edit ends it, as a `start` elsewhere does today.
- The tool list and the docs follow the worktree's server from the call
  that starts it, as today.
- An ADR that amends ADR-0223 §5 and its last alternative, and
  `docs/contract.md`'s words on another workspace's server.

**Out (do not do):**
- A game's own repository, and an installed `shuyi` (3581 does it).
- The server's own first start in a new checkout (3414 does it).
- Other read-only tools in a worktree that differs (`changes`, `lint`,
  `modules`): `lint` and `modules` read the project with the engine's own
  rules, which may be what changed.

**Estimated size:** about 420 lines (code 130, tests 220, docs 70).

**Split:** if the second part grows past that, land `docs` and `explain`
and write a ticket for the rest.

## Implementation steps

1. Measure the baseline: a fresh worktree of `main`, the time of the first
   `docs` and of the first `start` of Hello, Grid, one run each, with the
   machine quiet.
2. `docs` and `explain`: a function beside `tasked` in `mcp.rs` names them;
   `tool_call` asks it before `forward_to`.
3. The rest: `forward_to` returns none when nothing runs for the workspace
   and it doesn't differ. `new_task` and `tool_call` both go through it.
   Check every other caller, `restart_to` first: a restart must never be
   answered by the server that just found itself old.
4. Look for anything a call takes from the server's own checkout and not
   from its build. Outside tests, `CARGO_MANIFEST_DIR` is read only in
   `origin.rs`; check `new`'s pinned revision too. One that does stays
   forwarded, and the ADR says why.
5. Measure again; the ADR; the docs.

## Acceptance criteria

- [ ] **Guard:** with the fake forwarding (`server/tests/first_use.rs`) and
      `differs` false, `docs`, `explain`, `check`, `start` and `step` start
      no server; after `differs` turns true, the next `check` starts one.
- [ ] With `differs` true and a server that is never ready, `docs` answers
      at once with the limit; with it ready, the call goes there.
- [ ] `differs` is asked at most once in 2 seconds.
- [ ] A session started before the edit goes on answering `step`.
- [ ] The first `docs` in a fresh, unchanged worktree answers in under 2 s
      (145 s in the log), and no `target/` for `shuyi-cli` is written.
- [ ] The first `start` there builds the game's tool program only: the time
      before and after is in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Server tests with the fake `Workspaces`, as the criteria say. The tests
  that expect a first call to start a server with `differs` false
  (`the_first_call_there_starts_it_once_and_the_list_and_docs_follow_it`
  and its neighbours) change with the decision.

## Completion notes

*(Filled in by the session that completes the ticket.)*

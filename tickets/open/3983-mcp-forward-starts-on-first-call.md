---
id: "3983"
title: "A worktree's own MCP server starts on the first call that needs it, not when the client lists its roots, unless the branch changes the engine's code"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3983 — A worktree's MCP server starts on first use

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

Claude Code starts `.mcp.json`'s `shuyi` server in the main checkout:
on 2026-12-14 all 19 engine sessions' outer servers ran
`D:\shuyi-engine\target\debug\shuyi.exe`. When the client answers
`roots/list`, `Server::rooted` (`crates/cli/src/mcp/server.rs:839`)
calls `forward_to(&root)` (line 850). The root is the session's
worktree, another cargo workspace, so `forward_to` (line 1281) spawns
that workspace's `.mcp.json` entry at once, `cargo run -q --bin shuyi
-- mcp`, "so its build runs in the background" (ADR-0035 §2;
ADR-0162 §1). In a fresh worktree that is a cold build of `shuyi-cli`:

- MEASURED (own target, PID-safe sampler): 1,668 MB peak private
  memory, 93–254 s, 1.3 GB of `target/`, in every fresh worktree, at the
  moment the session starts. When Nick starts several sessions at once,
  these builds overlap (ESTIMATED N × 1.67 GB together).
- MEASURED idle cost of the forwarded chain (`cargo` proxy, `cargo`,
  `shuyi.exe`): about 22 MB per engine session for the whole session.
- MEASURED use: over the 7 days to 2026-12-14, 231 session transcripts
  under `C:\Users\Zafno\.claude\projects\D--shuyi-engine*`; 1 of them
  called any `mcp__shuyi__` tool (6 calls), and none read a `shuyi`
  resource.

The forwarded server is already started lazily on every other path:
`tool_call` calls `forward_to` for a tool whose project is in the
worktree, as do `new_task`/`away_task` and `forwarded_resources`. Until a
forward exists, the outer server answers the tools, skills and
resources itself.

**What this saves alone, and with 3984.** xtask depends on `shuyi-cli`,
so a session whose first commit runs the `pr-size` hook, or whose push
runs `gates --fast`, still builds `shuyi-cli` later (`xtask.exe` exists
in 138 of 143 worktrees, MEASURED). Alone, this ticket moves that build
off session start and saves the `shuyi` binary's own compile and link
(about 0.4–0.5 GB, MEASURED). With 3963 (the light xtask for hooks) and
3984 (`gates --fast` without the engine when no `.rs` changed), a
session that changes no Rust code never builds `shuyi-cli`.

**Parity.** A session working on the MCP server's own code (anything
`shuyi-cli` builds from) needs its own build's tools at once, as today.
So the eager start stays when the worktree's branch changes the
engine's code.

## Nick input

None.

## Scope

**In:**
- `Server::rooted`: record the folder and its workspace (`workspace_of`,
  the cached `cargo locate-project`), but spawn the forward only when the
  branch changes the engine's code: when `git diff --quiet
  <merge-base> -- crates Cargo.toml Cargo.lock` in the worktree fails,
  where `<merge-base>` is `git merge-base HEAD <the outer server's
  checkout's HEAD>`. When git can't answer, start eagerly, as today.
- With no forward yet, `docs_at` and `follow` stay `None`, and the
  outer server lists its own tools. The first call that forwards starts
  the server through the existing paths, and the server sends
  `notifications/tools/list_changed` once the forward answers, as it
  does when a forward is ready today.
- An ADR (the `write-adr` skill) amending ADR-0035 §2 and ADR-0162 §1:
  the forward starts on first use, or at once for a branch that changes
  the engine's code, with this ticket's measurements.
- Tests through the existing `Forwarding` fake
  (`crates/cli/src/mcp/server/tests.rs`, `roots_answer`, `initialized`):
  - `roots/list` on a branch that changes nothing under `crates`,
    `Cargo.toml` or `Cargo.lock` spawns nothing;
  - the first `tools/call` with a project in that worktree spawns the
    forward once, and a second call reuses it;
  - a branch that changes a file under `crates/` spawns at `roots/list`;
  - every existing test that expects a spawn at `roots/list` is kept,
    with a branch that changes `crates/`, or changed to expect the
    spawn on first use. Each changed test is listed in the notes.

**Out (do not do):**
- Stopping an idle forward. A started game must keep its forward, and
  the idle saving (about 22 MB) is small.
- Launching the built program without `cargo run` (about 17 MB per
  chain, MEASURED): below the survey's bar.
- 3414's launcher and staleness messages. Once a forward is spawned,
  3414 applies to it as written.
- Codex's and the dev container's configs: they run the same server and
  get this unchanged.

**Estimated size:** about 600 lines (code 150, tests 300, the ADR 150).

## Implementation steps

1. `server.rs`: the branch check (a small function over the existing
   process runner the server uses for `cargo locate-project`, so the
   tests can fake it), and `rooted` spawning only when it says so.
2. The tests of *Scope*, then the existing roots tests.
3. The ADR.
4. Try it once in a fresh worktree of a ticket branch that changes
   only `tickets/`: the session starts with no `cargo run … mcp` under
   the outer `shuyi.exe` (`Get-CimInstance Win32_Process`), and a
   `docs` call is answered by the outer server. Write what you saw in
   the notes.

## Acceptance criteria

- [ ] In a worktree whose branch changes nothing under `crates`,
      `Cargo.toml` or `Cargo.lock`, `roots/list` starts no forwarded
      server (tested and seen once, step 4).
- [ ] The first forwarded `tools/call` starts it, and `tools/list_changed`
      follows once it answers (tested).
- [ ] A branch that changes `crates/` starts it at `roots/list`, as today
      (tested).
- [ ] The ADR is written and ADR-0035 and ADR-0162 name it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the server tests of *Scope*, through the `Forwarding` fake and a
  faked branch check.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

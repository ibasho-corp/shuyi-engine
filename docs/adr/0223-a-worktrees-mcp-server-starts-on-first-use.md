# ADR-0223: A worktree's own MCP server starts at the first call that needs it, unless its build could differ from the running server's

- **Status:** Accepted
- **Date:** 2026-12-14
- **Related tickets:** 3983 (this); 3978 (the session-memory survey);
  3963, 3984 (the builds a session still makes)
- **Amends:** ADR-0035 §2 (the forwarded server starts at the first call that needs it, unless its build could differ)
- **Extends:** ADR-0162 §2 (a first call's task waits on the forwarded server's build)
- **Governs:** `crates/cli/src/mcp/forward.rs`,
  `crates/cli/src/mcp/forward/origin.rs`,
  `crates/cli/src/mcp/server.rs`, `crates/cli/src/mcp.rs`

## Context

Claude Code starts `.mcp.json`'s `shuyi` server in the main checkout.
When the client answers `roots/list` with a worktree, another cargo
workspace, `Server::rooted` started that workspace's own server at once
(ADR-0035 §2): `cargo run -q --bin shuyi -- mcp` there, a cold build of
`shuyi-cli` in a fresh worktree. The survey of 2026-12-14 (3978)
measured it:

- 1,668 MB peak private memory, 93–254 s and 1.3 GB of `target/`, in
  every fresh worktree, as the session starts; sessions started together
  build together.
- About 22 MB idle for the whole session (the `cargo` proxy, `cargo`
  and `shuyi.exe`).
- Over 7 days, 1 of 231 engine session transcripts called a
  `mcp__shuyi__` tool, and none read a `shuyi` resource.

Every other path already started the forwarded server lazily: a tool
call, a task (ADR-0162) and the resources go to it only once it exists,
and until then the running server answers the tools, skills and
resources itself. What the eager start bought is parity: a worktree
whose branch changes the server lists its own tools and serves its own
docs from the start. A tool only the worktree has would otherwise be
listed by nobody, and `tools/call` answers `Unknown tool` before any
forward starts.

## Decision

1. **What the running server was built from.** `mcp::main` records,
   before it serves, the server's `forward::Origin`
   (`crates/cli/src/mcp/forward/origin.rs`): the checkout it was built
   in (`env!("CARGO_MANIFEST_DIR")`'s workspace, which `cargo run`
   rebuilt just before), its `git rev-parse HEAD` as the **built
   commit**, unless the inputs there then differed from `HEAD` (`git
   diff --quiet HEAD -- <inputs>` failing, or an untracked input, as the
   check below reads them): **built dirty**. It records nothing when
   `cargo run` of its package didn't start it (the run-time
   `CARGO_MANIFEST_DIR` cargo hands the program isn't that folder): a
   program started directly may be older than its checkout. Nor for a
   folder that isn't a git checkout's top (an installed program's
   sources). Later moves of the checkout change nothing: the check is
   against the record, not the checkout's `HEAD`.
2. **The inputs** (`origin::INPUTS`) are what `shuyi-cli`'s build
   reads, and what starting it reads: `Cargo.toml`, `Cargo.lock`,
   `crates`; every folder `crates/cli/build.rs` embeds or walks
   (`templates/shuyi-default`, `skills`, `targets`,
   `site/content/learn`, `site/snippets`, `site/tutorial`, `examples`);
   every file outside `crates/` an engine crate's `include_str!` or
   `include_bytes!` reads (`docs/modules.ron`, `site/data`,
   `LICENSE-MIT`, `LICENSE-APACHE`); `.mcp.json`, `.cargo/config.toml`
   and `rust-toolchain.toml`; and every `shuyi.ron`
   (`:(glob)**/shuyi.ron`), whose `command` starts a project's server in
   place of `.mcp.json`'s. A test reads
   `build.rs` and the crates' includes (not `xtask`'s, a test's or a doc
   test's) and fails on one the list misses.
3. **The check.** `Forwarding::differs(workspace)` (true by default) is
   `Origin::differs` for `Processes`: true when there is no built
   commit, when `git diff --quiet <built commit> -- <inputs>` fails in
   the workspace (its branch's changes and the main checkout's after the
   fork alike), or when `git ls-files --others --directory --
   <inputs>` there prints a path that isn't build output, or when git
   can't answer. Build output (`origin::BUILD_OUTPUT`) is a `target`,
   `dist` or `.sentry-native` folder only under an input whose table
   `build.rs` writes without it (`examples`, `site/tutorial`, and
   `target` under `site/snippets`); under `skills` or any other input
   every file counts. A file git ignores counts too: the embedder reads
   it.
4. **The roots' answer** (`Server::rooted`, `starts_now`) starts the
   session folder's server only when it runs already, or when it is
   another workspace's and `differs` holds. The server's own workspace
   is never checked. Otherwise it records the folder and lists its own
   tools, and `follow` and `docs_at` stay none.
5. **The first use.** `Server::forward_to` starts a server when a call
   needs it (a tool call, a task, `start`), as before. When the server
   it starts is the session folder's workspace's, not the server's own,
   it starts it as the roots' answer would, by the session folder's
   project (its `command`, else the workspace's `.mcp.json` entry),
   whichever project of that workspace the call names, and sets `follow`
   and `docs_at` to it, as the roots' answer does: its
   tool list replaces the server's once it answers, with
   `notifications/tools/list_changed` if it differs, and the skills and
   resources go to it once it is ready. A call into another workspace
   starts that one's server and changes neither, and the engine-moved
   restart's fresh server of the server's own workspace (ADR-0035 §5)
   takes the tool list only when the session's folder is in that
   workspace, or in none.

## Consequences

- A session whose worktree builds the running server's code builds no
  `shuyi` at its start. With 3963 and 3984, a session that changes no
  Rust code and calls no `shuyi` tool never builds `shuyi-cli`.
- A branch that changes the engine's code, a skill, an example, a Learn
  page, the lock file or the server's start, or a running server built
  dirty or from another commit, starts the worktree's server at once,
  as before: its tools and docs are the worktree's from the start.
- The first call that needs the worktree's server now waits on its
  cold build (93–254 s measured), where before the build had a head
  start. A long tool's call from a client with tasks or a
  `progressToken` is a task meanwhile (ADR-0162); a call that waits
  still fits Claude Code's 300 s and `.codex/config.toml`'s
  `timeout = 300` on the measured builds, but with less room.
- A one-off read such as `docs` in a worktree built as the server is
  still answered by the worktree's server, so it pays that build too.
- The roots' answer runs two `git` commands in the worktree, and the
  server's start three or four in its checkout.
- A file git ignores under an input that isn't build output (a
  generated page, an editor's file) makes the worktree differ, and a
  checkout holding one makes its server built dirty: both start eagerly,
  as before. On 2026-12-14 neither checkout held one.
- A `shuyi` started otherwise than by `cargo run` (installed, or a build
  run directly) starts every worktree's server at the roots' answer, as
  before.
- The built commit is read at start, after cargo has built or found the
  program: a checkout that moves in that moment (a commit or a checkout
  in the second between) records the new commit for the old program, and
  a worktree that matches the new one waits for its first call. Tying
  the commit to the build instead means `build.rs` watching `.git`,
  which rebuilds `shuyi-cli` at every commit: the cost this decision
  removes.

## Alternatives considered

- **Keep the eager start.** Lost: it costs every fresh worktree's
  session 1.7 GB and minutes of build for tools 1 session in 231 called.
- **Start lazily always.** Lost: a branch that adds a tool or changes a
  skill would list the main checkout's tools and serve its docs until a
  call started its server, and a tool only it has can't be called
  before.
- **Compare with the main checkout's `HEAD` when the roots come.**
  Lost: the running server is what its checkout was at its start;
  a checkout that moved since, or was dirty then, would pass a worktree
  that builds another server.
- **Compare file hashes of the embedded folders.** Lost: git already
  knows the tree, and `git diff` over the inputs answers both the
  branch's changes and the main checkout's in one command.
- **Answer from the running server when the build is the same, and
  never start the worktree's for a one-off tool.** Lost: the game's
  tool program and a session's game run from the worktree's server, and
  which tools could stay with the running server is a question of its
  own, outside this decision.

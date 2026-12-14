---
id: "3983"
title: "A worktree's own MCP server starts on the first call that needs it, not when the client lists its roots, unless its build could differ from the outer server's"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: in-progress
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

**Parity.** A session working on the MCP server's own code, or on
anything `shuyi-cli` builds from or embeds (`crates/cli/build.rs`
embeds `skills/`, the template and the Learn pages), needs its own
build's tools and resources at once, as today. So the eager start stays
whenever the worktree's inputs differ from the outer server's.

## Nick input

None.

## Open questions

- Q1 [fact] Is *the inputs* list complete: does `shuyi-cli`'s build read
  anything outside `crates/` but `build.rs`'s folders? | default: no |
  settled by doc: `include_str!` reads `docs/modules.ron`
  (`crates/cli/src/catalog.rs:156`), `site/data/*.toml`
  (`crates/cli/src/contract/docs.rs:163`,
  `crates/cli/src/contract/docs/corpus.rs:171`) and `LICENSE-MIT`,
  `LICENSE-APACHE` (`crates/cli/src/notices.rs:30-31`): added to the
  inputs, and the test reads the crates' `include_str!` and
  `include_bytes!` too (Scope)
- Q2 [technical] Are files the forwarded server's start reads, not its
  build, inputs too? | default: yes: `.mcp.json` (its words),
  `.cargo/config.toml` (cargo's aliases and linker) and
  `rust-toolchain.toml` (its compiler) | settled by agent: Scope, *the
  inputs*
- Q3 [technical] Which checkout is *its checkout*: the working folder,
  or the one the program was built from? | default: the one it was built
  from, `CARGO_MANIFEST_DIR`'s workspace, and only when that is a git
  checkout's top folder (an installed or registry build records nothing,
  so it starts eagerly as today) | settled by agent: Scope, *What the
  running server was built from*
- Q4 [fact] Does ADR-0162 §1 say the forward starts at the roots'
  answer? | default: no | settled by doc: ADR-0162 §1 is `Forward::send`;
  the eager start is ADR-0035 §2 alone. The new ADR amends ADR-0035 §2
  and extends ADR-0162 §2 (a first call's task waits on the build), so
  both name it (Scope)
- Q5 [technical] How is the branch check faked? | default: `Forwarding`
  gains `differs(workspace)`, true by default (today's eager start), and
  the tests' `Workspaces` sets it; the git check itself is tested over
  real repositories and worktrees, as `private_assets`' tests run git |
  settled by agent: Scope, *Tests*

## Scope

**In:**
- `Server::rooted`: record the folder and its workspace (`workspace_of`,
  the cached `cargo locate-project`), but spawn the forward only when
  the worktree's server could differ from the outer one. **The inputs**
  are what `shuyi-cli`'s build reads: `crates`, `Cargo.toml`,
  `Cargo.lock`, and every folder `crates/cli/build.rs` embeds (on
  2026-12-14 its `shuyi_embed::Table` `.dir(…)` calls name
  `templates/shuyi-default`, `skills`, `targets`, `site/content/learn`,
  `site/snippets` and `site/tutorial`, and a `text` folder at
  `build.rs:136`, which is generated under `OUT_DIR`, so it is no
  input itself: read them from the file), plus every source folder the
  build walks to make a generated table: on 2026-12-14 `examples`
  (`examples_text`, `build.rs:96-97`, walks `../../examples` into
  `$OUT_DIR/examples-text`); plus every file outside `crates/` an
  engine crate's `include_str!` or `include_bytes!` reads (Q1:
  `docs/modules.ron`, `site/data`, `LICENSE-MIT`, `LICENSE-APACHE`);
  plus what starting the forward reads (Q2: `.mcp.json`,
  `.cargo/config.toml`, `rust-toolchain.toml`). A test reads
  `build.rs`'s `.dir(` calls and its `Path::new("../../…")` sources,
  leaving out the `OUT_DIR` ones, and the engine crates' includes
  (not `xtask`'s, a test's or a doc test's), and fails when one is
  missing from the list.
- **What the running server was built from.** `.mcp.json` starts it
  with `cargo run`, which rebuilds it from its checkout's files as they
  are when it starts. So at start, the server records its checkout's
  (Q3: the one it was built from, `env!("CARGO_MANIFEST_DIR")`'s
  workspace, when that is a git checkout's top folder; else nothing,
  and every worktree starts eagerly)
  `git rev-parse HEAD` as its **built commit**, and whether its inputs
  then differed from it (`git diff --quiet HEAD -- <inputs>` failing, or
  `git ls-files --others --exclude-standard -- <inputs>` printing
  anything) as **built dirty**. Later moves of its checkout don't
  change what it serves, so the check compares against the record, not
  the checkout's current HEAD.
- **The check** spawns eagerly when any of these holds, or git can't
  answer, or the server was built dirty:
  - in the worktree, `git diff --quiet <built commit> -- <inputs>`
    fails: the worktree's tracked files differ from what the server was
    built from, the branch's changes and the outer checkout's changes
    after the fork alike (a tool only one side has would otherwise be
    listed by nobody, and `tool_call` answers `Unknown tool` before any
    forward starts, `server.rs:1329-1342`);
  - in the worktree, `git ls-files --others --exclude-standard --
    <inputs>` prints a file: an untracked input, such as a new
    `skills/<name>/SKILL.md`, which `git diff` doesn't see and the
    worktree's build would embed.
- With no forward yet, `docs_at` and `follow` stay `None`, and the
  outer server lists its own tools. **When a tool call starts the
  forward of the session folder's own workspace** (`tool_call` →
  `forward_to` → `forwarded_tool`, `server.rs:1380`, and the task
  paths), it sets `follow` and `docs_at` to it, as `rooted` does today
  (`server.rs:849-852`): so `followed` sends
  `notifications/tools/list_changed` once the forward answers
  (`server.rs:903-908`), and resources route to it
  (`forwarded_resources`, `server.rs:802-803`). A call whose project is
  in another workspace (`absolute` allows one, `server.rs:1508-1514`)
  starts that workspace's forward as today and changes neither field:
  the session's tools and resources stay its folder's.
- An ADR (the `write-adr` skill) amending ADR-0035 §2 and extending
  ADR-0162 §2 (Q4): the forward starts on first use, or at once for a
  branch that changes the engine's code, with this ticket's
  measurements.
- Tests through the existing `Forwarding` fake (Q5: its `differs`; the
  git check itself over real repositories, in `forward`'s tests)
  (`crates/cli/src/mcp/server/tests.rs`, `roots_answer`, `initialized`):
  - `roots/list` in a worktree whose inputs equal the outer commit's
    spawns nothing;
  - the first `tools/call` with a project in that worktree spawns the
    forward once, and a second call reuses it; after it, the tool list
    follows the forward (`tools/list_changed` once it answers) and a
    `resources/read` goes to it;
  - a branch that changes a file under `crates/` spawns at `roots/list`,
    and so does one that changes only `skills/shuyi-input/SKILL.md`,
    and one that changes only a file under `examples/`;
  - a server whose built commit differs from the worktree on an input
    spawns at `roots/list`, and so does one whose checkout moved after
    it started (it compares against its built commit, not the new
    HEAD), and one built dirty;
  - an untracked `skills/<name>/SKILL.md` in the worktree spawns at
    `roots/list`;
  - a session in workspace A whose tool call names a project in
    workspace B starts B's forward, and `resources/read` still goes to
    A's (the outer server's, while A has no forward);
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
   only `tickets/`, made from the outer checkout's HEAD: the session
   starts with no `cargo run … mcp` under the outer `shuyi.exe`
   (`Get-CimInstance Win32_Process`), and a `resources/read` of
   `skill://shuyi-input/SKILL.md` is answered by the outer server with
   still no forward. (A tool call such as `docs` resolves its project
   from the session folder and starts the forward, which is the
   intended first use, not this check.) Then one tool call starts it.
   Write what you saw in the notes.

## Acceptance criteria

- [ ] In a worktree whose inputs equal the outer server's built
      commit, with no untracked input, `roots/list` starts no forwarded
      server (tested and seen once, step 4).
- [ ] The first forwarded `tools/call` in the session's workspace starts
      it, `tools/list_changed` follows once it answers, and resources go
      to it; a call into another workspace leaves both on the session's
      (tested).
- [ ] A branch that changes `crates/` or an embedded folder (`skills/`),
      an untracked input, a server built from another commit or built
      dirty, each starts it at `roots/list` (tested).
- [ ] The inputs list matches `crates/cli/build.rs`'s embedded folders
      (tested).
- [ ] The ADR is written and ADR-0035 and ADR-0162 name it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the server tests of *Scope*, through the `Forwarding` fake and a
  faked branch check.

## Progress

- Steps 1–3: `forward::origin` (the built commit, the inputs, the
  check), `Forwarding::differs`, `rooted`'s `starts_now` and
  `forward_to`'s follow; tests in `forward/origin/tests.rs` and
  `server/tests/first_use.rs`; ADR-0223; `docs/contract.md`. Next: run
  the tests, then step 4.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

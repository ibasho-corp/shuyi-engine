---
id: "3983"
title: "A worktree's own MCP server starts on the first call that needs it, not when the client lists its roots, unless its build could differ from the outer server's"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-14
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

- [x] In a worktree whose inputs equal the outer server's built
      commit, with no untracked input, `roots/list` starts no forwarded
      server (tested and seen once, step 4).
- [x] The first forwarded `tools/call` in the session's workspace starts
      it, `tools/list_changed` follows once it answers, and resources go
      to it; a call into another workspace leaves both on the session's
      (tested).
- [x] A branch that changes `crates/` or an embedded folder (`skills/`),
      an untracked input, a server built from another commit or built
      dirty, each starts it at `roots/list` (tested).
- [x] The inputs list matches `crates/cli/build.rs`'s embedded folders
      (tested).
- [x] The ADR is written and ADR-0035 and ADR-0162 name it.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the server tests of *Scope*, through the `Forwarding` fake and a
  faked branch check.

## Completion notes

What was done:

- `crates/cli/src/mcp/forward/origin.rs`: `INPUTS` (what the server's
  build reads and its start runs, every `shuyi.ron` among them), `Origin`
  (the built commit, none if built dirty, not started by `cargo run`, or
  git can't say: recorded by `Origin::of_this_program` from
  `CARGO_MANIFEST_DIR`'s checkout, when that is a git checkout's top and
  the run-time `CARGO_MANIFEST_DIR` cargo hands the program is the same
  folder) and `Origin::differs` (`git diff --quiet <built commit> --
  <inputs>`, and `git ls-files --others --directory -- <inputs>` in the
  workspace listing nothing but build output: a `target`, `dist` or
  `.sentry-native` folder under an input whose table `build.rs` writes
  without it, `examples`, `site/tutorial`, `site/snippets`'s `target`).
- `Forwarding::differs` (true by default); `Processes` carries the
  origin, recorded in `mcp::main` before the server serves.
- `Server::rooted` starts the folder's server only when
  `starts_now` (it runs already, or it is another workspace's and
  `differs`); the server's own workspace is never checked.
  `Server::forward_to`, when it starts the session folder's workspace's
  server (not the server's own: the engine-moved restart is unchanged),
  starts it by the session folder's project, as the roots' answer
  would, whichever project of that workspace the call names, and sets
  `follow` and `docs_at` as the roots' answer does. The
  engine-moved restart's fresh server is followed only when the
  session's folder is in its workspace (or in none): not when it waits
  in another whose server hasn't started.
- ADR-0223, and `docs/contract.md`'s *Each project gets its own server*.

Tests: `server/tests/first_use.rs` (roots in a worktree built as the
server start nothing and the docs stay the server's; the first call
starts it once, then the list follows with one `tools/list_changed` and
`resources/read` goes to it; a call into a third workspace leaves both;
a worktree that differs starts at once; an engine-moved restart lists
its tools only for a folder in its workspace; a first call to another
project of the folder's workspace starts the folder's server) through the `Workspaces`
fake's new `differs`. `forward/origin/tests.rs` runs the git check over real
repositories and worktrees: a ticket change, a build's output
(`target`, `dist`, `.sentry-native`) and a fresh worktree are no
difference; a change under `crates/`, to `skills/shuyi-input/SKILL.md`,
to an example, to `Cargo.lock`, to a project's `shuyi.ron` outside the
other inputs, a new `shuyi.ron`, an untracked `skills/<name>/SKILL.md`,
a git-ignored file under `skills/`, a `skills/…/dist/` file, and a
branch commit to `crates/` each differ; a server built from a later commit differs, one whose
checkout moved after it started doesn't (the built commit, not
`HEAD`), and one built dirty (tracked or untracked) has no commit and
differs from every worktree; a program `cargo run` of its package
didn't start has no origin. `the_inputs_cover_what_the_build_reads`
reads `build.rs`'s `.dir(` and `Path::new(` sources and the engine
crates' `include_str!`/`include_bytes!` (not `xtask`'s, a test's or a
doc test's), and checks each build-output folder is one `build.rs`
skips in that input's table; checked to fail with `site/data` left out of the list.

Existing tests changed: none. Every test that expects a spawn at
`roots/list` keeps it through the fake's default `differs: true`, a
branch that changes `crates/`; `forward/tests.rs` builds
`Processes::default()` where it named the unit struct.

Step 4, first on `d66ba84e2` (this branch on `main`'s tip
`5307ffc5a`): this branch's `shuyi.exe mcp`, run in this worktree as
the outer server, a fresh worktree of its `HEAD` with only
`tickets/README.md` changed as the client's root. (After review, a
program `cargo run` didn't start records no origin, so it was run again
with the outer server started by `cargo run`, as `.mcp.json` does, on
`dca05cc97`, in a fresh worktree on another drive (no seeded build):
nothing under the outer `shuyi.exe` 15 s after the roots' answer or
after the `resources/read`; the first `docs` call started the
worktree's `cargo run … mcp`, a cold build, and its server answered
`ok` after 64 s; with the skill changed, its server ran 15 s after the
roots' answer.)

- 15 s after the roots' answer, no process under the outer
  `shuyi.exe` (`Get-CimInstance Win32_Process`, its descendants).
- `resources/read` of `skill://shuyi-input/SKILL.md` answered by the
  outer server, still nothing under it.
- The first `tools/call` (`docs`, "play a sound") started `cargo run -q
  --bin shuyi -- mcp` in the worktree; once that build was warm, the
  worktree's server answered it `ok` in 11 s. The first cold try
  answered `SH3005`: rustc crashed (`STATUS_STACK_BUFFER_OVERRUN`) in
  the worktree's build while other builds ran beside it, as it did once
  in this branch's own clippy run at the same time; the same build run
  alone succeeded, and no code here touches it.
- With `skills/shuyi-input/SKILL.md` changed in that worktree, its
  server ran 15 s after the roots' answer: the eager start.

Deviations:

- The inputs (Q1, Q2): the ticket's list plus `docs/modules.ron`,
  `site/data`, `LICENSE-MIT`, `LICENSE-APACHE` (the CLI's
  `include_str!`), `.mcp.json`, `.cargo/config.toml` and
  `rust-toolchain.toml` (what the forward's start reads); the guard
  test reads the includes too, not only `build.rs`.
- *Its checkout* is the one the program was built from (Q3), so an
  installed or registry `shuyi`, or a game's git-dependency build
  (whose commit isn't in the game's repository), starts eagerly as
  before: nothing changes for a game.
- ADR-0223 amends ADR-0035 §2 and extends ADR-0162 §2, not §1 (Q4).
  The adr-index bot writes their changed-by lines naming it on `main`
  after the merge (ADR-0205).
- The branch check is faked through `Forwarding::differs`; the git
  check is tested over real repositories (Q5).
- From CodeRabbit's review of #969: every `shuyi.ron` is an input (a
  project's `command` starts its server in place of `.mcp.json`'s); a
  git-ignored file is an input unless it is build output, since the
  embedder reads what git ignores; the origin is recorded only for a
  program `cargo run` started, since one started directly may be older
  than its checkout; and the engine-moved restart no longer takes the
  tool list of a session whose folder waits in another workspace. From
  its second review: build output is left out only under the inputs
  whose tables skip it (a `dist` under `skills` is embedded), and the
  first call starts the folder's workspace's server by the folder's
  project, not by the one it names. Its other finding, a checkout that
  moves between cargo's build and the start's `git` read, is left as a
  consequence in ADR-0223: closing it means `build.rs` watching `.git`,
  which rebuilds `shuyi-cli` at every commit.

For Nick: a worktree session that changes no engine code, skill,
example or Learn page now builds no `shuyi` when it starts; its first
`shuyi` tool call builds it and waits for that build (93–254 s cold,
measured by 3978).

Book: none, the API change is the MCP server's forwarding seam
(`mcp::forward`), which no book page covers: the server's behaviour is
the contract's prose, `docs/contract.md`, updated.
Skills: none, no schema, template, format or problem code changed.
Behaviour: none for a game: a game's server records no origin its
repository knows, so a game's worktree starts its server as before.
Breaking: shuyi-cli: mcp::forward::Processes: a unit struct no more, it
carries what the server was built from; build it with
`Processes::new(Origin::of_this_program())`, or `Processes::default()`
for one that starts every workspace's server at the roots' answer, as
before.

```migration
since: 0.1.0
what: forward::Processes carries what the server was built from, and is built by a function.
old: shuyi_cli::mcp::forward::Processes
new: shuyi_cli::mcp::forward::Processes::new(Origin) or Processes::default()
before: |
  server.forwarding(Box::new(forward::Processes))
after: |
  server.forwarding(Box::new(forward::Processes::default()))
find: ["Box::new(forward::Processes)"]
```

Coordinated: 3783 (both edit `crates/cli/src/mcp.rs`: #961 the `PATCH`
description, this ticket `mcp::main`'s origin record; separate hunks,
either lands first). Told, no overlap: 3513, 3978, 3917, 3949, 3792,
3948, 3982, 3945, 3951, 3980.

Size: about 1,050 counted lines after the reviews, half of them tests.
It would split cleanly between `forward::origin` with its tests (the
git check) and the server's use of it, but neither lands alone: the
check would be unused, or the server would have nothing to ask.

Follow-ups: none

---
id: "3581"
title: "A game pinned to a released engine runs the prebuilt shuyi as its MCP server, so the tools and docs answer before anything is built"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3562", "2005"]
nick_input: none
completed:
---

# 3581 — A prebuilt MCP server for a game on a released engine

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. In the logged run of 0.1.1 (`evals/smoke/0.1.1.md`) the agent called no MCP tool and read the engine's source 17 times. This ticket makes the tools answer from the first minute.

## Context

3562 ships a prebuilt `shuyi` on each GitHub Release, installed by one
line (`site/static/install.sh`, `install.ps1`). It left the MCP server
out (its **Out**). `mcp install` writes the project's own `command`, which
is `cargo shuyi` in a game from the template. So an agent's client waits
for a build before the server answers `initialize`, and has no tools and
no docs until then.

A game pinned to a release (2005's crates.io versions) has an engine the
prebuilt `shuyi` of that version already is, so the installed one can
answer it.

**What it saves.** `cargo shuyi` runs the game's tool program (the package,
example and features that `start` builds for `mcp-host` too,
`child::run_args`). So `start` compiles that program with or without a
prebuilt server, and saves about nothing. What comes at once is the
connection, `tools/list`, `docs`, `explain` and the skills. Read from the
code, not measured.

**The installed server already answers a game today, with little check.**
`Server::forward_to` (`crates/cli/src/mcp/server.rs:1422`) forwards
nothing for the server's own workspace, so an installed `shuyi mcp` started
in a game's folder answers for it, whatever engine the game pins. The one
check, `stale`, compares contract numbers after the game's host has
answered. Before that, `docs`, `explain` and `tools/list` are the installed
engine's, and an engine of another version with the same contract number is
never noticed.

Amended 2026-12-22 (audit): the saving is stated as it is, the version
check covers the server's own workspace, and a killed server must take its
game with it.

## Nick input

None.

## Scope

**In:**
- **The version check.** An installed release `shuyi` compares the game's
  pin with its own `CARGO_PKG_VERSION`, for its own workspace too, before
  `forward_to`'s early return.
  `contract::changes::lock::pin` already reads the pin from `Cargo.lock`
  (`Pin::Release`, `Pin::Rev`, `Pin::Path`).
  - The same release: it answers the game itself.
  - Another release, a git revision or a path: the project's own server
    answers, started from `forward::words` as today (ADR-0035 §2). The
    answer's `limits` say so and, for another release, give the install
    line for the right one (`install.sh --version X.Y.Z`).
- **Only an installed `shuyi` checks.** `cargo shuyi mcp` in a git-pinned
  game is already the game's own program, and so is the engine
  repository's server: neither may start a second one.
- **`forward::words` never leads back to the installed engine.** It takes
  the project's `command` first, so a game from the template is safe. A
  project that names no `command` falls to the workspace's `.mcp.json`,
  which this ticket's `mcp install` may have made `shuyi mcp`, or to plain
  `shuyi mcp`. For such a game on another version the answer refuses, with
  the limit and the install line.
- `mcp install` registers `shuyi mcp` when the game is on the installed
  `shuyi`'s release, and the project's `command` otherwise.
- **A killed server leaves no game running.** With `cargo run` outside,
  cargo's job object ends the tree on Windows (`Grouped`'s doc comment in
  `child.rs`). With `shuyi.exe` outside there is none, and a host busy in
  a call reads no end of its stdin (`host::serve`). Check first whether the
  host already ends by itself when its server dies. If it does, this is
  only the test below; if not, make it. Extend the comment for a child
  that isn't cargo.
- An ADR that amends ADR-0035 §2.
- **Either order with 3414:** if 3414 is done, `mcp install` writes
  `shuyi mcp` for a game on the installed release and 3414's launcher
  entry for every other; if not, nothing to do (3414 then keeps
  `shuyi mcp` for a game on the installed release).

**Out (do not do):**
- Building the game's own tool program (`mcp-host`) ahead of time: it
  is the game's code, and its first build stays.
- A server for an engine version other than the installed one.

**Estimated size:** about 600 lines (code 250, tests 270, docs 80), an
estimate: the lock reader exists.

## Implementation steps

1. Read `forward_to`, `restart_to` and `stale` in `server.rs`,
   `forward::words`, `Origin::of_this_program` and `install::main`.
2. Tell an installed release `shuyi` from a program cargo ran:
   `Origin::of_this_program` reads `CARGO_MANIFEST_DIR` at run time for
   this. Check that it is right for `cargo shuyi mcp` in a game, whose
   package isn't `shuyi-cli`.
3. Add the version check to `forward_to`, the pin behind the `Forwarding`
   seam so a test gives it any game, and the limits.
4. The refusal for a game on another version with no `command`.
5. `mcp install`'s line for a released game.
6. The killed server: the check, the fix if one is needed, the test.
7. The ADR, `docs/contract.md`'s `mcp` section and the book's chapter
   on agents.

## Acceptance criteria

- [ ] On a fake game whose lock pins the running `shuyi`'s version,
      `tools/list` and `docs` answer with no process started, and `start`
      starts only the game's host.
- [ ] An installed `shuyi` started in a game on another version answers
      none of that game's calls with its own tools, `docs` included, when
      the two contract numbers are equal too.
- [ ] A game on a git revision, run through `cargo shuyi mcp`, starts no
      second server; nor does the engine's own repository.
- [ ] Another version's limit names `install.sh --version X.Y.Z`.
- [ ] A project with no `command` whose `.mcp.json` says `shuyi mcp`, on
      another version, gets the refusal and not the installed tools.
- [ ] On Windows in CI: the real `shuyi.exe mcp` is killed during a call
      that never returns, and the host's process is gone within 5 s.
- [ ] The notes give the time to the first `docs` answer and of the first
      `start` on a new game, before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the choice between answering, forwarding and refusing, for each
  `Pin`, an installed and a cargo-run server, and a project with and
  without a `command`.
- Integration: `mcp` on a fake released game, as the first two criteria
  say; the killed server with a real process.

## Completion notes

*(Filled in by the session that completes the ticket.)*

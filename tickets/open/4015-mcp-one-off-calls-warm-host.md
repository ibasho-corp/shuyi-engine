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

Every MCP one-off tool that runs the game (`check`, `run`, `replay`,
`verify`, `patch` and the rest of `Op::runs_the_game`) starts it afresh.
`Server::prepared` (`crates/cli/src/mcp/server.rs:1817`) calls
`self.launch.launch(&project)` on each call, and `start` does the same at
`:1920`; `run_args` (`crates/cli/src/mcp/child.rs:257`) builds the `cargo`
arguments for `mcp-host`. So each call pays cargo's fingerprint check, a
spawn, the Windows exe copy and the program's start. `scene` and
`frame_png` don't: over MCP they are the session's tools, answered by the
live game.

Yet a host could answer many of these calls: `Host::call`
(`crates/cli/src/mcp/host.rs:178`) hands any op that isn't a session op to
`dispatch`. The server drops each one-off's host after one answer.

**The session's own host is the wrong one to share.** A host answers one
request at a time, so a `verify` that plays every scenario would hold each
`step` behind it. A cancelled task drops its host (`server.rs:1257`), and
any error of the session's host ends the session (`:2068`), so a one-off
that kills the process would take the agent's game with it. And the usual
loop of `check`, `verify` and `patch` often has no session at all. So the
server keeps a spare host for one-offs, apart from the session's.

**A `patch` changes the files folder**, which the game embeds, so after it
cargo builds the game again. `patch` and `import` don't need that build:
`with_kinds` (`crates/cli/src/contract/dispatch.rs:183`) takes only
`GameTools::importers` from the game, and both read the file from disk.

3414 (the blocker) records a code fingerprint at `start`, which is the
freshness check this needs.

The cost per call isn't measured on a real game: about 0.3 s of cargo
(3962's no-op measurement) plus the program's start. The research of 2905
measured 1.0 s for a template game's start, load and answer.

**Either order with 3962:** if 3962 is done, the guard's prebuilt-binary
pattern (exec the recorded executable when fresh) is the one step 6 here
follows; if not, step 6 writes it and 3962 may reuse it.

Amended 2026-12-22 (audit): the warm host is a spare of its own, kept with
no session too, `patch` and `import` reuse it after a data edit, and the
direct exec speeds up only an installed `shuyi`.

## Nick input

None.

## Scope

**In:**
- **One spare host**, of the last project a one-off ran on, with or without
  a session. A one-off call takes it out of the server while it is fresh,
  and puts it back with its answer. A call that finds none (the spare is
  busy, stale or another project's) launches its own, which becomes the
  spare. So any op may use it, a long one too, and none blocks another.
- The spare ends when it is found stale, on any error of its own, when a
  task that holds it is cancelled, after 10 idle minutes, and with the
  server. None of these touches the session's game.
- **Freshness, by what the op needs:** the code (3414's code fingerprint
  and `shuyi.ron`) for `patch` and `import`; the code and the files (the
  folders the game's `build.rs` watches, and `SHUYI_CONTENT`) for every
  other op. One `match` over `Op` with no `_` arm says which. Any doubt
  falls back to `cargo run`: a game built with an engine checkout outside
  its workspace, whose sources the code fingerprint doesn't hold, keeps no
  spare.
- The doc comment of `GameTools::importers` says it may not read the game's
  embedded files. The template's and Hello, Grid's don't. The worker
  searches the game for its `importers` first.
- `start` on the session's project with nothing changed sends `start`, with
  the new options, to the running host instead of relaunching it. (`reset`
  would keep the old options.) Nothing was built, so its answer has no
  `build_seconds`.
- The CLI's `run_in_game_program` (`crates/cli/src/game.rs:791`) execs the
  recorded tool executable directly when it is fresh. This reaches only an
  installed `shuyi` (`lib.rs:546-547`, `game.is_none()`): a template
  game's `cargo shuyi` alias (`base/.cargo/config.toml:5`) is `cargo run`
  straight into the tool program and never passes this function.
- **Either order with 4064:** if 4064 is done, a `patch` answers
  `after_write` by running the game's `check`, so it needs the code and
  the files, and only one with `no_check` needs the code alone; if not,
  it needs the code alone, and 4064 changes that. `import` needs the code
  alone either way.
- **Either order with 4504** (every call that waits on a game leaves the
  server's loop): if 4504 is done, a one-off answered by the spare waits
  in its queue like any other, and a cancel of the running one drops that
  spare, never the session's game; if not, nothing to do (4504's queue
  takes these calls in when it lands).

**Out (do not do):**
- A game pinned to a released engine running a prebuilt `shuyi`: 3581.
- Changing any op's answer.
- Answering a one-off from the session's host, or a disk layer for a
  one-off: `check` after a data edit still builds and launches.

**Estimated size:** about 1,400 lines (code 750, tests 500, docs 150).

**Split:** past 900 lines, split off steps 5-6 (`start` in the running
host, and the CLI's direct exec) into a new ticket.

## Implementation steps

1. `crates/cli/src/mcp/fresh.rs`: `struct Freshness { code, files, ron }`
   built from 3414's fingerprint and a hash of the files folder's paths,
   sizes and modified times plus `shuyi.ron`'s bytes; `enum Needs { Code,
   CodeAndFiles }` with `Needs::of(op)`; `fn is_fresh(&self, project,
   needs) -> bool`. It is taken before the launch, so an edit made during
   the build makes the host stale.
2. `server.rs`: `warm: Option<Kept { root, host, freshness, last_used }>`,
   apart from `self.game`, which records a `Freshness` at `start` too.
3. `Server::prepared` takes the spare when its root is the project's and it
   is fresh for the op, else launches. The host goes in `Pending` as today,
   with its freshness, and `finish` puts it back as the spare when the host
   replied. A cancel drops the `Pending`, and the host with it.
4. `Server::poll`, which `serve_lines` calls between messages, ends a spare
   idle for 10 minutes, by the server's own `now`.
5. `start` on a fresh session sends `start` to the running host.
6. `game.rs::run_in_game_program`: when the recorded executable and its
   `Freshness` are fresh, exec it with the arguments; otherwise
   `cargo run` as now.
7. `docs/contract.md`: a line that one-off calls may be answered by a kept
   program, with the same answers, and when it ends.

## Acceptance criteria

- [ ] **Guard:** with a fake launcher that counts its launches (`Launches`
      in `crates/cli/src/mcp/server/tests.rs:505` counts none today),
      `check`, `verify` and `replay` with no session give 1 launch in all.
- [ ] **Guard:** touching a source file, or a file of the files folder,
      between two `check` calls gives a relaunch, and the second answer
      shows the change.
- [ ] **Guard:** five `patch` calls that each write a file give 1 launch
      (with `no_check`, if 4064 is done); a source file touched between
      two of them gives a second.
- [ ] **Guard:** a one-off whose host stops, and a cancelled `verify` task,
      each leave the session answering `step` on the frame it was on.
- [ ] While a `verify` task works, `step` is answered, and a `check` gets a
      host of its own.
- [ ] A spare is ended after 10 idle minutes (a fake `now`).
- [ ] `run` and `check` asked twice of one host answer the same as two fresh
      hosts do, for each template's game.
- [ ] `start` twice with no change launches once, and the second start's
      options hold.
- [ ] The time of 7 `check` calls with no edit between them, and of 10
      `patch` calls, on the grid template, before and after, is in the
      completion notes (Nick's machine, median of 3 runs), with the idle
      spare's private memory.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `Freshness` changes with a source edit, a files-folder edit and a
  `shuyi.ron` edit, and not with a read.
- Server tests with the counting fake, as the guards say.
- Unit: `Needs::of` is the code alone for `patch` and `import` only (with
  4064 done, for `import` and a `patch` with `no_check`).

## Completion notes

*(Filled in by the session that completes the ticket.)*

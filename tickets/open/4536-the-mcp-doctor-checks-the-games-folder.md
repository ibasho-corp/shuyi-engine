---
id: "4536"
title: "The MCP doctor checks the folder it is asked about, and answers without building the server it is checking"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/doctor.rs", "crates/cli/src/contract/dispatch.rs", "crates/cli/src/mcp.rs", "crates/cli/src/mcp/server.rs"]
---

# 4536 — The MCP `doctor` checks the game's folder

## Context

Found by the audit of 2026-12-22, by reading the code.

`doctor` reads some of what it checks from a folder: the Rust that
`rust-toolchain.toml` pins (`crates/cli/src/contract/doctor/install.rs:44`),
whether `.cargo/config.toml` links with lld (`selects_lld`,
`crates/cli/src/contract/doctor.rs:576`), git's hooks and `target/`. It
means the folder the process runs in. `dispatch` gets the session's folder
as `cwd` and hands it to `blender`, `sfx`, `changes`, `attach` and `crash`,
but calls `doctor(&ThisMachine, …)` without it
(`crates/cli/src/contract/dispatch.rs:113`). And `takes_project`
(`crates/cli/src/mcp.rs:1459`) leaves `doctor` out, so an agent that names a
`project` is refused: "doctor takes no project".

Most sessions are right by luck: when the session's folder is in another
cargo workspace, the call goes to that workspace's own server, which runs
there. The cases that go wrong:

- **A new game below the session's folder.** An agent in `~/games` calls
  `new` with `dir: "moon"`, then `doctor`. It never reads moon's pinned
  Rust, nor its `.cargo/config.toml`, which the template sets to lld. On
  Windows without `ld.lld`, `doctor` says all is well, and the first build
  fails at the link, minutes later. The agent has no way to ask about moon.
- **A machine where cargo doesn't run**, or a session folder outside any
  workspace: the workspace isn't found, and the process's folder is
  checked.

And where the call is forwarded, `doctor` waits for that workspace's server
to be compiled, with the toolchain it is asked to check. With a broken
linker the answer is that the server didn't start, not which piece is
missing.

No earlier ticket fixed this.

## Nick input

None.

## Scope

**In:**
- A probe bound to a folder, `doctor::At`: programs run in it, relative
  paths are read from it, and `working_dir` answers it. `ThisMachine` stays
  as it is for the command line.
- `dispatch` uses the project's root when there is a project, else `cwd`.
- `doctor` takes `project` over MCP. A folder that isn't there is an
  error, never a check of another folder.
- **The server that is asked answers it**, before `forward_to`: no build,
  and no other server started. The oldest Rust allowed is the running
  server's engine's (`MINIMUM_RUST`), so when the folder is in another
  workspace a limit says which engine's rule was used.
- `doctor`'s description names `project`. `docs/contract.md`'s sentence on
  who takes `project` gains `doctor`.

- **Either order with 4074** (the server refuses a foreign folder): if 4074
  is done, `doctor`'s `project` passes its rule before anything runs, since
  a folder's `rust-toolchain.toml` can name the toolchain that runs, and
  its test over every tool with a `project` covers `doctor`; if not,
  nothing to do (4074 covers `doctor` when it lands).

**Out (do not do):**
- The rest of the docs' lists of who takes `project`, and `doctor`'s
  optional checks in its description (3427 does it).
- `shuyi doctor` on the command line, and `shuyi setup`.
- Replacing the test probe `In` (`crates/cli/src/git_hooks/tests.rs:292`):
  it also hides this machine's git configuration.

**Estimated size:** about 340 lines (code 120, tests 190, docs 30).

## Implementation steps

1. The first test below, seen to fail.
2. `At`: `output` and `starts` with `current_dir`, the file methods joined
   onto the folder. An absolute path stays itself, as `Path::join` does it
   (`MSYS2_LLD`, the voice model's folder).
3. `dispatch`'s arm.
4. `takes_project` gains `Op::Doctor`, and `Server::tool_call` answers
   `doctor` before `absolute` and `forward_to` hand it on.
5. The tool list grows by the `project` field, about 180 bytes.
   `TOOLS_LIST_BUDGET` had 236 bytes left when it was set (`mcp.rs:1638`).
   Measure first, and shorten `doctor`'s words if it doesn't fit: the
   budget only goes down.

## Acceptance criteria

- [ ] A folder with a child that holds a `rust-toolchain.toml` and a
      `.cargo/config.toml` that selects lld: `dispatch` of `doctor` with the
      child as `cwd` has the `lld` row and the pinned Rust; with the parent
      it has neither.
- [ ] Over MCP, `doctor` with `project: "moon"` from the folder above
      answers moon's checks.
- [ ] **Guard:** with the fake forwarding, `doctor` on a project of another
      workspace starts no server, and a test goes over the ops that read
      `cwd` in `dispatch` and fails for one that looks at the process's
      folder.
- [ ] `shuyi doctor`'s output on a fake machine is unchanged.
- [ ] The tool list is within its budget, which hasn't gone up.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `At` over a scratch folder, relative and absolute paths. The rows
  need a Windows GNU host, so inject the program outputs around `At`'s
  files.
- Server: `project` accepted, a missing folder refused, no spawn.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, a `Guard:` line and a `Follow-ups:` line.)*

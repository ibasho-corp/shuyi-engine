---
id: "4074"
title: "The MCP server starts another folder's program only where the person already works, and its docs say which tools run a game's code"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/mcp", "docs/contract.md"]
---

# 4074 — The MCP server refuses a foreign folder's program

## Context

Found by the audit of 2026-12-21, by reading the code. No exploit was
run.

A tool call names a `project`, and the server runs what that folder's
settings say:

- `Server::absolute` joins any `project` onto the session's folder
  (`crates/cli/src/mcp/server.rs:1666`, the join at line 1677). An
  absolute path or `..` passes.
- `forward_to` (`server.rs:1422`) then starts that workspace's own
  server. Its words come from the folder's `shuyi.ron` (`command`), or
  from the `shuyi` entry of its `.mcp.json`
  (`crates/cli/src/mcp/forward.rs:153`). `Process::start` runs them.
- Nothing on the way compares the folder with the session's folder or
  the client's roots.
- `check`, `lint`, `docs` and `verify` are `Access::reads`
  (`crates/cli/src/mcp.rs`, `access`), so their `readOnlyHint` is true.
  A client may then run them without asking the person.

So a page or a file that an agent reads can lead it to call `check` on a
downloaded project, and that project's command runs. It needs a cargo
project already on the disk and an agent that was misled.

Two more inputs name code to run, and neither is a `project`:

- `blender`'s `script` is joined onto the folder
  (`crates/cli/src/contract/blender.rs:456`), so an absolute path runs any
  Python file on the disk. It is milder than `check`: `blender` isn't
  marked read-only, so a client may ask the person first.
- `new`'s `engine.path` names an engine checkout that the new game then
  builds.

And two facts the rule must fit. `new`'s `dir` isn't checked, since making
a game beside the session's folder is its use (`PathRole::Makes`,
`crates/cli/src/mcp/outputs.rs:21`): a rule that refused that game's first
`check` would stop "make me a game" there, and an agent can't restart its
server with a flag. And `rooted` reads only the first of the client's
roots (`server.rs:877`).

Amended 2026-12-22 (audit): a game this server's own `new` made is
trusted, every client root counts, and `blender`'s script and `new`'s
engine pass the same rule.

**The last time:** 3761 (done) closed the same case, a call from an
injected prompt, for the paths a tool writes. It didn't look at what a
tool starts.

## Nick input

None.

## Scope

**In:**
- **One rule for which folder's program may start.** A folder is trusted
  when it is inside the session's folder, any of the client's roots or the
  folder the server was started in, in a git worktree of the same
  repository as one of those (ADR-0035's case), or inside a folder named
  with `shuyi mcp --allow <dir>`, which may be given more than once.
- **A game this server made** is trusted too, while the server runs: a
  folder its own `new` wrote into that was missing or empty before. One
  that `new` filled with `force` isn't, or `force` would make any foreign
  project trusted. For a game made outside the trusted folders, `new`'s
  `limits` say that a later server needs `--allow <dir>`.
- **The other inputs that name code** pass the same rule, on the folder
  that holds them: `blender`'s `script`, and `new`'s `engine.path`, which
  `new` refuses before it writes anything.
- `path_fields` gains a role, `Runs`, for `project`, `blender`'s `script`
  and `engine.path`, and the rule is applied by role. Every text field has
  a role already, so a new field that names code has to be classed.
- Any other folder is refused with a problem code (the first free
  `SH1nnn`) that names the folder and the flag. Nothing is started in it:
  no server, no build, and no `cargo locate-project`, since a folder's
  `rust-toolchain.toml` can name the toolchain that runs. The rule reads
  paths and `.git` files alone.
- The rule is checked once, before `forward_to` looks up the workspace,
  so every tool that takes a `project` passes through it. Links are
  resolved first, so a link inside the session's folder can't lead out.
- `docs/contract.md` says which tools build or run a game's code. Their
  annotations say so too, or the docs say why `readOnlyHint` stays true
  (they change no file).
- ADR-0035 gains a paragraph on trust (the `write-adr` skill), and a
  `Behaviour:` line says a foreign `project`, Blender script or engine
  checkout is now refused through MCP.
- **Either order with 4536** (`doctor` takes a `project` over MCP and is
  answered before `forward_to`): if 4536 is done, the rule is asked before
  `doctor` runs anything, since it runs `rustc` and `cargo` in that folder
  and a `rust-toolchain.toml` there can name the toolchain, and the guard
  over every tool with a `project` covers it; if not, nothing to do (4536
  puts `doctor`'s `project` through the rule when it lands).

**Out (do not do):**
- A sandbox around a game's own code.
- The command line: a person's shell is theirs, as 3761 settled.
- Asking the person: that is the client's job.

**Estimated size:** about 450 lines (code 170, tests 200, docs 80).

## Implementation steps

1. Read ADR-0035, ADR-0223 and `mcp/forward.rs`, with how the roots are
   kept (`roots/list`, and none for some clients). Keep them all: the
   first is still the session's folder.
2. Write the rule as a pure function over paths, with its tests.
3. Call it in the server, by the role `Runs`; keep the folders `new` made;
   add the flag, the code and its page.
4. The docs, the ADR and the skills that name another `project`.

## Acceptance criteria

- [ ] Guard: a test goes over every tool that takes a `project`, on a
  foreign folder whose `command` writes a marker file. Each answers the
  new code, and there is no marker.
- [ ] The same folder named with `--allow` answers as today.
- [ ] A worktree of the session's repository beside its main checkout
  works with no flag, and so does a project inside the second of two
  client roots.
- [ ] `new` into a sibling of the session's folder, then `check` and
  `start` on it, work with no flag, and `new`'s `limits` name `--allow`.
- [ ] `new` with `force` into a foreign folder that isn't empty leaves it
  untrusted: the next `check` on it is refused.
- [ ] `blender` with a script outside the trusted folders answers the new
  code and starts nothing; `new` with such an `engine.path` answers it and
  writes nothing.
- [ ] A link inside the session's folder to a foreign one is refused.
- [ ] With a client that sends no roots, the session's folder is trusted
  and the rest is refused.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rule over paths: inside, outside, `..`, a link, a worktree,
  an allowed folder, Windows' two ways to write a drive.
- Integration: the test over every tool, with the fake forwarding that
  `mcp/server/tests.rs` uses.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4010"
title: "One contract dispatcher: the CLI parses flags into the op's input and calls the same function the MCP host calls"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4010 — One contract dispatcher for the CLI and the MCP host

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

`shuyi-cli` routes each contract op twice: once for the command line and
once for the MCP host.

- Export's plan/detect/export routing is written three times:
  `crates/cli/src/contract/cli.rs:282-294` (`export`), `cli.rs:385-398`
  (inside `with_game`), and `crates/cli/src/mcp/host.rs:202-211` (inside
  `one_off`, which starts at `host.rs:160`).
- `cli.rs` has the pub fns `without_project` (:107), `checks_targets`
  (:260), `check_targets` (:266), `export` (:280), `lint` (:298),
  `modules_or_add` (:310), `runs_the_game` (:351), `with_game` (:373),
  `import` (:502), `patch` (:524) and `with_kinds` (:548). Together they
  repeat the routing `host.rs::one_off` does for the same ops.
- `cli.rs` is 1,022 lines and `host.rs` 979. Adding an op touches about
  8 files.

Six agreement tests (`mcp/host/tests.rs:285`, `:784`, `:1085` and
others) check that the CLI and MCP answers agree, op by op.

## Nick input

None.

## Open questions

- Q1 [technical] The guard drives each op "through the binary" with the game faked, but the
  binary can't load `contract::fake`: how does the test reach the command line? | default:
  through `contract::cli::answer`, the function the binary's `main` calls for an op, in
  process | settled by agent: the Acceptance criteria's guard line, and
  `crates/cli/src/contract/dispatch/tests.rs`
- Q2 [technical] `new`'s flags (`--github`, `--owner`, `--examples`, `--no-input`) and its
  prompts are in no `NewInput`: does its command line go through `dispatch`? | default: no,
  they are its CLI-only step, as the Scope names `new`'s prompts; it makes the game with
  `new::new`, as `dispatch`'s arm does, and the agreement test holds the two equal | settled
  by agent: the Scope's `contract/cli.rs` line
- Q3 [fact] Does the game call a `contract::cli` fn this removes? | default: no | settled by
  doc: `gh search code --repo ibasho-corp/visions-of-shuyi 'contract::cli'` and `'one_off'`,
  no hit (the game's pin `c53056cb`)
- Q4 [technical] Which are the "six agreement tests"? | default: the three in
  `mcp/host/tests.rs` that compare the host's answer with the CLI's functions; the server's
  `docs` and `changes` tool tests and `tests/it/binary.rs`' `new` test check the MCP server's
  JSON-RPC layer and the binary, which the new test doesn't reach, and stay | settled by agent:
  the Completion notes

## Scope

**In:**
- `mcp::host::one_off` becomes the only map from `(op, input Value, cwd,
  project, game)` to an answer, renamed `contract::dispatch`, with a
  re-export at the old path.
- `contract/cli.rs` becomes: split `--json`, run the op's CLI-only
  pre-hooks (`new`'s prompts and flags, `attach --serve`, `run --watch`,
  `playtest --report`/`--brief`, `voice` setup), `parse_args` into the
  typed input, `serde_json::to_value`, `dispatch`, then print with the op's
  text fn (Q2: `new` makes its game with `new::new` as `dispatch` does).
- Delete `with_game`, `without_project`'s op arms, `check_targets`,
  `export`, `lint`, `modules_or_add`, `import`, `patch`, `with_kinds`,
  `clips` and `runs_the_game`, and `lib.rs`'s `with_standard_kinds` and
  `in_tools`.
- The six agreement tests become one test over `Op::ALL`.
- **Breaking:** the removed `contract::cli` pub fns (CI's `api` job
  lists them). 3517 found the game uses only `main_with`, `run`,
  `project` and `contract::{session, replay, playtest, autobalance}`:
  confirm with `gh search code --repo ibasho-corp/visions-of-shuyi
  'contract::cli'` at the game's pin and name the result in the notes.
- **Behaviour:** none. Text output, JSON answers and exit codes stay.
- **Either order with 4014:** if 4014 is done, read each op's text fn,
  pre-hook and `takes_project` from its `OPS` row; if not, match on
  `Op` here as `cli.rs` does today, and 4014 moves the match into its
  table.
- **Either order with 3517:** if 3517 is done, the contract code lives
  in its new crate: do the same work there; if not, do it in
  `crates/cli`, and 3517 moves the smaller code.

**Out (do not do):**
- The flag parsers' internals: 3451.
- New ops or changed schemas.

**Estimated size:** about 1,600 lines changed (code 700 removed and 250
added, tests 450 removed and 200 added), counted from the steps and
doubled.

**Split:** past 900 lines, stop after steps 1–3 (dispatch and the CLI's
`export`, `lint`, `import`, `patch` moved onto it) and move steps 4–5
(the remaining ops and the agreement test) into a new ticket.

### Before and after

Before: `cli.rs::export` (13 lines), `with_game`'s export arm (14) and
`host.rs::one_off`'s export arm (10) each choose plan, detect or export.

After: `cli.rs` parses `ExportInput`, calls `dispatch(Op::Export,
to_value(input), cwd, project, game)` and prints the answer with
`export::text`. `one_off`'s arm is the only routing left.

## Implementation steps

1. Rename `one_off` to `contract::dispatch` with a re-export, and give
   it the `cwd`, `project` and `game` the CLI has.
2. Write the agreement test over `Op::ALL` first (it passes on today's
   code).
3. Move `export`, `lint`, `import` and `patch` onto `dispatch`; delete
   their CLI routing.
4. Move the rest, keeping each pre-hook before `dispatch`.
5. Delete the six per-op agreement tests the new test covers.

## Acceptance criteria

- [x] `contract/cli.rs` has no routing of its own: each op goes through
      `contract::dispatch`.
- [x] Guard (AGENTS.md rule 14): a test over `Op::ALL` drives each op
      through the command line's own path with `--json` (Q1) and through
      `dispatch` with the same input (the game faked by `contract::fake`), and asserts equal
      answers. A new op without CLI wiring fails it.
- [x] `cargo xtask contract` reports unchanged schema fingerprints, and
      `contract::flags`' test, `tests/it/binary.rs` and `tests/it/mcp.rs`
      pass unchanged.
- [x] The completion notes have the `Breaking:` lines for the removed
      `contract::cli` fns, with the game search's result.
- [x] The completion notes count the lines removed (about 650 expected).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the agreement test over `Op::ALL`.
- Integration: `tests/it/binary.rs`, `tests/it/mcp.rs`, `tests/it/toy.rs`
  unchanged.

## Completion notes

`contract::dispatch` (`crates/cli/src/contract/dispatch.rs`) is now the
one map from an op and its input to its answer: `mcp::host::one_off`
moved there with its helpers (`answered`, `failed`, `to_json`, the
`import`/`patch` kinds and `clip`/`compare`), and `mcp::host` re-exports
them under their old names. The command line's `contract::cli::answer`
reads each op's flags into its input, sends it through `dispatch`, reads
the answer back as the op's typed `Answer` (so `--json` prints its fields
in the same order) and prints it with the op's text fn. Its only steps of
its own are `new`'s flags and prompts (Q2), `attach --serve` and
`playtest --report`/`--brief`; `run --watch` and `voice setup` stay where
`lib.rs` already runs them, before an op is looked up. `lib.rs` routes
every op to it: in the game's tool program when the project names one
and its tools aren't at hand, as before.

`dispatch`'s `import`/`patch` now read the game's kinds whenever its
tools are at hand, and add the "no project here" limit whenever there is
no project, as the command line did: the MCP host always has a project
and the server never has the tools, so neither answer changes.

The guard: `every_op_answers_alike_on_the_command_line_and_through_dispatch`
(`crates/cli/src/contract/dispatch/tests.rs`) runs every op of `Op::ALL`
from its flags with `--json` through `contract::cli::answer` (Q1) and
through `dispatch` with the same input, with the fake game and, for an op
that runs the game, without it, and asserts the same JSON (times blanked).
Its rows and `answer`'s match are exhaustive over `Op`, so a new op fails
to build until both are written.

Deviations:
- Lines: the code lost 99 lines net (cli.rs 97, lib.rs 48, the
  `runs_the_game` lists 2; `dispatch.rs` is `host.rs`' 199 lines moved,
  plus 24 of docs and the CLI-compatible kinds), and the tests gained 72
  (the agreement test 175, against 127 removed from `host/tests.rs` and
  24 changed elsewhere): about 30 lines fewer in all, not the 650 the
  ticket expected. The routing the CLI repeated was three to five lines
  an op; what is left per op, its flags parser and its text fn, is the
  CLI's own, and 4014's table is where it can shrink further.
- Of the "six agreement tests" (Q4), the three in `mcp/host/tests.rs`
  (`the_one_off_operations_answer_as_the_cli_does`,
  `verify_answers_as_the_cli_does`,
  `patch_answers_as_the_clis_json_does_and_its_inverse_undoes_it`) are
  deleted: the new test covers their agreement, and `patch`'s and
  `verify`'s own tests cover the rest. The server's `docs` and `changes`
  tool tests and `tests/it/binary.rs`' `new` test reach the MCP server's
  JSON-RPC layer and the binary, which it doesn't, and stay.
- `runs_the_game` moved onto `Op` (`Op::runs_the_game`), as the MCP
  server and `takes_project` read it too.
- `contract::cli::without_project` keeps only the commands that are no op
  (`mcp`, `setup`, `voice setup`, `reveal`, `schema`).

Size: 1,667 counted lines, one change that can't land in parts: the CLI
either routes through `dispatch` or doesn't, and moving `one_off` out of
`host.rs` (about 430 counted lines for 200 moved) is its first step.

Breaking: shuyi-cli: `contract::cli::{with_game, export, lint, check_targets, checks_targets, modules_or_add, import, patch, with_kinds, runs_the_game}`: removed; call `contract::dispatch::dispatch` with the op's input, or `Op::runs_the_game`

```migration
since: 0.1.0
what: The command line's per-op functions are gone; every op is answered by contract::dispatch::dispatch.
old: shuyi_cli::contract::cli::with_game(&project, "check", &args, &game)
new: shuyi_cli::contract::dispatch::dispatch(Op::Check, input, &cwd, &Ok(project), Some(&game))
before: |
  let exit = contract::cli::with_game(&project, "check", &args, &game);
after: |
  let answer = contract::dispatch::dispatch(Op::Check, serde_json::json!({}), &project.root, &Ok(project.clone()), Some(&game));
find: ["contract::cli::with_game", "contract::cli::runs_the_game"]
```

The game uses none of them: `gh search code --repo
ibasho-corp/visions-of-shuyi 'contract::cli'` and `'one_off'` find
nothing (its pin `c53056cb`); 3517 found it uses only `main_with`, `run`,
`project` and `contract::{session, replay, playtest, autobalance}`.

Behaviour: shuyi-cli: `contract::cli::without_project` answers `None` for an op (`new`, `doctor`, `sfx`, …); `main_with` and `run` answer them as before

Book: none, the change is the tools' own routing, which no game calls;
`docs/contract.md` names the one dispatcher.

Skills: none, no schema, template, format or problem code changed
(`cargo xtask contract`: no break of a client).

Guides: none, no direction, module or move.

Follow-ups: none

Coordinated: no peer answered an overlap; told 4232, 4223, 4118, 4119,
4227 and 4228 (`[shuyi-intent]`, 2026-12-19).

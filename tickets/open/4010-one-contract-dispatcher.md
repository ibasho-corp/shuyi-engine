---
id: "4010"
title: "One contract dispatcher: the CLI parses flags into the op's input and calls the same function the MCP host calls"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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

## Scope

**In:**
- `mcp::host::one_off` becomes the only map from `(op, input Value, cwd,
  project, game)` to an answer, renamed `contract::dispatch`, with a
  re-export at the old path.
- `contract/cli.rs` becomes: split `--json`, run the op's CLI-only
  pre-hooks (`new`'s prompts, `attach --serve`, `run --watch`, `playtest
  --report`/`--brief`, `voice` setup), `parse_args` into the typed input,
  `serde_json::to_value`, `dispatch`, then print with the op's text fn.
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

- [ ] `contract/cli.rs` has no routing of its own: each op goes through
      `contract::dispatch`.
- [ ] Guard (AGENTS.md rule 14): a test over `Op::ALL` drives each op
      through the binary with `--json` and through `dispatch` with the
      same input (the game faked by `contract::fake`), and asserts equal
      answers. A new op without CLI wiring fails it.
- [ ] `cargo xtask contract` reports unchanged schema fingerprints, and
      `contract::flags`' test, `tests/it/binary.rs` and `tests/it/mcp.rs`
      pass unchanged.
- [ ] The completion notes have the `Breaking:` lines for the removed
      `contract::cli` fns, with the game search's result.
- [ ] The completion notes count the lines removed (about 650 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the agreement test over `Op::ALL`.
- Integration: `tests/it/binary.rs`, `tests/it/mcp.rs`, `tests/it/toy.rs`
  unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*

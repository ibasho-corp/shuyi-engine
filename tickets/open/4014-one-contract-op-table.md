---
id: "4014"
title: "One op table in shuyi-cli: a row per contract op instead of a dozen parallel per-Op matches"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4014 — One op table for the contract's ops

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

What the engine knows about one contract op is spread over a dozen
parallel functions that match on it. `Op::Autobalance` alone appears in
non-test code at:

- `crates/cli/src/contract.rs:201` (`ALL`), `:246` (`name`), `:288`
  (`runs_the_game`), `:562` (`op_schemas`);
- `crates/cli/src/mcp.rs:922` (`access`), `:1036` (`group`), `:1388`
  (`description`), `:1453` (`tasked`);
- `crates/cli/src/mcp/outputs.rs:152` (`path_fields`) and `:265`
  (`more_fields`);
- `crates/cli/src/contract/flags.rs:205` (`usage`);
- `crates/cli/src/contract/cli.rs:264` (`usage_of`) and `:396` (the flags'
  parser);
- `crates/cli/src/contract/dispatch.rs:164`, which stays.

`contract.rs:107` already derives the names with
`#[serde(rename_all = "kebab-case")]`, while `name()` (:231) writes them
again by hand. `mcp.rs` also has `takes_project` (:1459), and the list of
ops that need no project is kept by hand in 5 places. `more_fields` ends
with an arm of 19 ops: 15 are there only because `path_fields` handled them
already, and 4 (`frame_png`, `perf`, `reset`, `stop`) have no text field.

Amended 2026-12-22 (audit): the path fields join the table, and a test over
every kind of `match` arm replaces a grep that `dispatch` itself failed.

## Nick input

None.

## Scope

**In:**
- `OpRow { op, name, group, needs, tasked, access, description, usage,
  schemas, paths }` and one `static OPS`, written by a small `macro_rules!`
  that also yields the generic `pair::<I, O>` fn pointer.
- `Op::name`, `Op::named`, `mcp::tool`, `access`, `group`, `tasked`,
  `takes_project`, `runs_the_game`, `flags::usage`, `cli::usage_of`,
  `op_schemas` and `outputs::path_fields` become one-line lookups.
- `paths` holds the op's rows of `path_fields`, moved with their comments;
  an op with no text field has an empty one. `more_fields` goes.
- The session's second rows (`scene`) stay a short table of their own.
- The pub signatures (`Op::ALL`, `SESSION`, `name`, `named`,
  `op_schemas`) and `Op::ALL`'s order stay.
- **From 4010 (done):** each op's flags parser, text fn and CLI-only
  step (`contract::cli::answer`'s match) and `takes_project` move into
  the rows too; `runs_the_game` is now `Op::runs_the_game` in
  `contract.rs`, and `dispatch`'s match stays the one map from an op to
  its answer.
- **Behaviour:** none. Same names, schemas, tools list and usage text.

**Out (do not do):**
- The MCP docs' text: 3427.
- A new op.

### Before and after

Before (one op, a place in each function above; shortened):

```rust
Op::Autobalance => "autobalance",                        // contract.rs:246
(Op::Autobalance, _) => Access::loses("Balance a ...", false), // mcp.rs:922
| Op::Autobalance                                        // mcp.rs:1036
(Op::Autobalance, _) => { "Change a `stage` with ..." }  // mcp.rs:1388
...
```

After (one row):

```rust
op!(Autobalance, "autobalance", Test, Project, tasked,
    loses("Balance a stage with its knobs", false), "Change a `stage` ...",
    AutobalanceInput => AutobalanceOutput, paths![...]),
```

About 230 lines go (estimated by reading): 200, and 30 of `more_fields`.

## Implementation steps

1. Write `OpRow`, the `op!` macro and `OPS` in `crates/cli/src/contract.rs`
   (or a new `contract/ops.rs`).
2. Replace each per-op match with a lookup, one function per commit,
   checking `cargo xtask contract` after each.
3. Derive the needs-no-project list from the rows and delete its five
   hand copies.

## Acceptance criteria

- [ ] Guard: a unit test reads the crate's sources without their tests and
      counts the lines that name `Op::Autobalance`, an op every per-op
      `match` had to name. It allows one in the table, one in
      `contract/dispatch.rs`, one in `contract/flags.rs` (its row of the
      renamed flags) and `autobalance.rs`'s own two; one anywhere else, a
      tuple arm or an or-pattern too, fails.
- [ ] Guard (AGENTS.md rule 14): a unit test with an exhaustive `match`
      over `Op` (no `_` arm) maps each variant to its row, so a new
      variant fails to compile until it has one.
- [ ] `cargo xtask contract` reports unchanged schema fingerprints, and
      the mcp `tools/list` tests (annotations, `TOOLS_LIST_BUDGET` of
      155,648 bytes, descriptions) and `contract::flags`' test pass
      unchanged.
- [ ] `every_text_field_of_every_tool_is_classed` passes unchanged.
- [ ] The completion notes count the lines removed (about 230 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the exhaustive-match guard; `Op::named(name(op)) == Some(op)`
  for every op.
- The existing mcp and contract tests, unchanged.

## Completion notes

*(Filled in by the session that completes the ticket.)*

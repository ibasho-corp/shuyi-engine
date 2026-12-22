---
id: "4014"
title: "One op table in shuyi-cli: a row per contract op instead of nine parallel per-Op matches"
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

What the engine knows about one contract op is spread over nine
parallel `match op` functions. `Op::Autobalance` alone appears in
non-test code at:

- `crates/cli/src/contract.rs:198` (`ALL`), `:243` (`name`), `:537`
  (`op_schemas`);
- `crates/cli/src/mcp.rs:918` (`access`), `:1028` (`group`), `:1380`
  (`description`), `:1445` (`tasked`);
- `crates/cli/src/contract/flags.rs:205` (`usage`);
- `crates/cli/src/contract/cli.rs:465` and `crates/cli/src/mcp/host.rs:232`.

`contract.rs:104` already derives the names with
`#[serde(rename_all = "kebab-case")]`, while `name()` (:228) writes them
again by hand. `mcp.rs` also has `takes_project` (:1451), and the list of
ops that need no project is kept by hand in 5 places.

## Nick input

None.

## Scope

**In:**
- `OpRow { op, name, group, needs, tasked, access, description, usage,
  schemas }` and one `static OPS`, written by a small `macro_rules!`
  that also yields the generic `pair::<I, O>` fn pointer.
- `Op::name`, `Op::named`, `mcp::tool`, `access`, `group`, `tasked`,
  `takes_project`, `runs_the_game`, `flags::usage` and `op_schemas`
  become one-line lookups.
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

Before (one op, ten places):

```rust
Op::Autobalance => "autobalance",          // contract.rs:243
Op::Autobalance => Access::ReadOnly,       // mcp.rs:918
Op::Autobalance => Group::Play,            // mcp.rs:1028
Op::Autobalance => "Balance a game ...",   // mcp.rs:1380
...
```

After (one row):

```rust
op!(Autobalance, "autobalance", Play, Project, tasked, ReadOnly,
    "Balance a game ...", AutobalanceInput => AutobalanceOutput),
```

About 200 lines go.

## Implementation steps

1. Write `OpRow`, the `op!` macro and `OPS` in `crates/cli/src/contract.rs`
   (or a new `contract/ops.rs`).
2. Replace each per-op match with a lookup, one function per commit,
   checking `cargo xtask contract` after each.
3. Derive the needs-no-project list from the rows and delete its five
   hand copies.

## Acceptance criteria

- [ ] `grep -rn "Op::Autobalance =>" crates/cli/src`, outside tests,
      finds nothing: no per-op `match` arm is left.
- [ ] Guard (AGENTS.md rule 14): a unit test with an exhaustive `match`
      over `Op` (no `_` arm) maps each variant to its row, so a new
      variant fails to compile until it has one.
- [ ] `cargo xtask contract` reports unchanged schema fingerprints, and
      the mcp `tools/list` tests (annotations, `TOOLS_LIST_BUDGET` of
      155,648 bytes, descriptions) and `contract::flags`' test pass
      unchanged.
- [ ] The completion notes count the lines removed (about 200 expected).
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

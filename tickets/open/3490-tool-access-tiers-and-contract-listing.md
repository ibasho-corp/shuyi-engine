---
id: "3490"
title: "shuyi tools --json lists the whole contract: every tool with what it may change, every command that is no tool with why, and the problem codes"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3490 — The contract as one listing

## Context

- **Context Engine** returns its whole contract with `context describe
  --json`, and **ForgeAX** with `forgeax help --tree --json`
  (`docs/research/2924-agentic-engines.md`).
- Shuyi's `shuyi schema <op>` gives one operation's schemas. Nothing
  lists every operation, what each may change, or the commands that are
  no MCP tool and why.

**From 3471 (done):** the access half of this ticket is built. Each tool
has an `Access` and its MCP annotations (`crates/cli/src/mcp.rs`, about
lines 828–968), a `Group` that `--tools` lists by, and the listing has a
size ratchet, `TOOLS_LIST_BUDGET`. What is left is the listing itself.
(Rescoped on 2026-12-21.)

## Nick input

None.

## Scope

**In:**
- **`shuyi tools [--json]`**:
  - every tool of `mcp::tools()`: its name, title, group and what it may
    change, read from its annotations; `--json` prints what `tools/list`
    returns;
  - every command of the command line that is no tool, each with a
    `why_cli_only` line ("writes to a file", "a server of its own",
    "`lint` covers it");
  - the problem codes, each with its title.
- A test: every name of the command table is a tool or in the second
  list, so a new command can't be missed.
- `docs/contract.md`: an *Access* column in *The operations*, held to the
  tools' `Access` by its table test (`crates/cli/tests/it/docs.rs`).
- **Either order with 3427:** 3427 lists the commands that are no tool in
  `docs/contract.md`. If 3427 is done, the listing here takes its reasons
  from one table in the code and the test checks 3427's list against it;
  if not, 3427 writes its list from this table.
- **Either order with 4068** (tools loaded by group): if 4068 is done,
  `shuyi tools` also prints each group's cost in tokens, which 4068
  counts; if not, nothing to do (4068 adds the cost to this listing).

**Out (do not do):**
- Access tiers, annotations and the size ratchet: done in 3471.
- The tools' descriptions: 3427 and 3789.
- Loading tools on request: 4068.

**Estimated size:** about 250 lines (code 110, tests 90, docs 50).

## Implementation steps

1. Read `tools_in`, `access` and `group` in `crates/cli/src/mcp.rs`, and
   the command table in `crates/cli/src/`.
2. The command, its text and its JSON, with the table of reasons.
3. The test over the command table, the docs' column and its test.

## Acceptance criteria

- [ ] `shuyi tools --json` holds every tool and every command that is no
      tool with its reason, and a new command in neither fails a test.
- [ ] `docs/contract.md`'s *Access* column agrees with the tools'
      annotations (a test).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `shuyi tools --json` against the command table and
  `mcp::tools()`; the docs' column.

## Completion notes

*(Filled in by the session that completes the ticket.)*

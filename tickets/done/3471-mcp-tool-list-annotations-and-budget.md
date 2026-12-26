---
id: "3471"
title: "The MCP tool list says each tool's access (read-only, destructive, idempotent), stays under a size budget with compact answer schemas, and can be cut to groups"
type: feature
milestone: MVP
tier: 1
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-01
---

# 3471 — Tool annotations, a size budget and tool groups

## Context

Nick put this ticket in the MVP on 2026-11-28 (`docs/decisions.md`,
*the analysis of other engines*): an agent pays for every call's size,
so the first strangers' agents get the cheap answers. 2005 waits for it.
The outside review's 2873 (contract.md's operations as one-line rows)
and 3427 (the MCP docs in step with the tools) are about the docs of the
same tools; this ticket is about what the tools send.

`tools/list` (`mcp::tools`, `tool_listing` in `crates/cli/src/mcp.rs`)
lists 26 tools, each with its full input and output JSON Schema and a
description. The schema files those come from add up to about 325 KB
(`crates/cli/schemas/`, pretty-printed; `session.step.output.json` and
`run.output.json` are about 27 KB each), and a client puts the list in
the model's context. No tool says whether it only reads.

- **Unreal MCP** answers `tools/list` with four meta-tools
  (`list_toolsets`, `describe_toolsets`, `describe_tools`, `call_tool`),
  and maps its `AIAccessMode` Read, Write or Execute to MCP's
  `readOnlyHint`, so the client knows when to ask the user.
- **Defold** sorts tools into privilege tiers. **hybridindie's Godot
  server** turns on only its inspection set by default; **NPGameDev's**
  `discover_tools` turns groups on; **Unity-MCP** hides tools until
  shown.

MCP's tool `annotations` (`readOnlyHint`, `destructiveHint`,
`idempotentHint`, `openWorldHint`, and `title`) are in both protocol
generations the server speaks (ADR-0156).

## Nick input

None.

## Scope

**In:**
- **Annotations** on every tool, from one table in `mcp.rs`
  (`fn access(op: Op, session: bool) -> Access`), with a test that every
  `Op` has a row:
  - read-only: `check`, `lint`, `modules`, `run`, `replay`, `crash`,
    `import` (without writing), `doctor`, `explain`, `docs`, `attach`
    (it presses a player's keys, so `readOnlyHint: false`,
    `destructiveHint: false`), the session's `scene`, `frame_png`
    (it plays idle frames with `every`: not read-only then; say so in
    `description`), `events`, `perf`;
  - writes the project, not destructive: `new` (refuses a folder that
    isn't empty without `force`), `add` (idempotent: `changed: false`
    the second time), `bake`, `sfx` (with `out`/`wav`);
  - destructive: `autobalance` (`--apply` writes the stage's files),
    `export` (replaces its `--out` folder), the session's `reset` and
    `start` (the running game is lost);
  - `openWorldHint: false` on all (nothing goes over the network; `new`
    never makes a repository through MCP, contract.md).
  A `title` for each (`Play the session's game on`).
- **A size budget:** a test fails when the compact JSON of `tools/list`
  (the old protocol's answer) is over a budget kept in
  `crates/cli/src/mcp.rs` as a constant, set in this PR to the measured
  size after the change below, rounded up to the next 4 KB, and written
  in the completion notes with the before and after. The budget only
  goes down, as `tools/line-budget.ron` does.
- **Compact answer schemas:** `outputSchema` keeps its structure
  (`type`, `properties`, `required`, `$defs`, `enum`, `items`,
  `anyOf`) and drops `description` and `title` below its top level, so a
  client still validates `structuredContent`. The descriptions stay in
  the checked-in schemas and are served by `shuyi schema <name>` and, on
  2026-07-28, as a resource `shuyi://schema/<name>` beside 3434's.
  **Either order with 3434:** if 3434 is done, add the schemas to its
  `resources/list` and `resources/read`; if not, `shuyi schema` alone
  serves them, and 3434 adds the resource (its clause says so).
- **Tool groups:** `shuyi mcp --tools <groups>` (and `SHUYI_MCP_TOOLS`)
  lists only the groups named, comma-separated: `play` (the session's
  tools and `attach`), `look` (`docs`, `explain`, `modules`, `check`,
  `lint`), `make` (`new`, `add`, `import`, `sfx`, `bake`), `test`
  (`run`, `replay`, `crash`, `playtest`, `autobalance`), `ship`
  (`export`, `doctor`); `all` by default, so nothing changes for a
  client that doesn't ask. A tool not listed is refused with `-32602`
  naming its group. `shuyi mcp install --tools <groups>` writes the flag
  into the entry. A forwarded server gets the same flag.
- Docs: `docs/contract.md` (*The MCP server*: annotations, groups, the
  budget), the book's *Tools for agents*, `shuyi mcp --help`.

**Out (do not do):**
- Meta-tools (`list_toolsets`, `call_tool`) in place of the tools: the
  groups and the budget come first; write a ticket if the measured list
  stays too large for a client.
- Changing any tool's input or answer.

**Estimated size:** about 700 lines (code 300, tests 250, docs 150).

## Implementation steps

1. Read `crates/cli/src/mcp.rs` (`tools`, `tool_listing`,
   `output_schema`, `description`), `mcp/server.rs` (`tools/list` on
   both protocols, forwarding), `mcp/install.rs`, ADR-0156 and the MCP
   spec's tool annotations.
2. Measure today's compact `tools/list` and write it down.
3. Add the access table and the annotations, with the test.
4. Compact the output schemas; add the resource or the `schema` note.
5. Add the groups, the flag, the variable and `install --tools`.
6. Set the budget; docs. Gates.

## Acceptance criteria

- [x] Every tool in `tools/list` has `annotations` with all four hints
      and a `title`; `reset` and `export` have `destructiveHint: true`;
      `docs` has `readOnlyHint: true`.
- [x] The compact `tools/list` is under the budget, and the completion
      notes give its size before and after.
- [x] A `step` answer still validates against the listed `outputSchema`
      (the scripted client test validates `structuredContent`).
- [x] `shuyi mcp --tools play,look` lists only those groups' tools; a
      call of `export` is refused naming `ship`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the access table covers `Op::ALL` and `Op::SESSION`; compacting
  keeps every `required` and `$ref`.
- Integration: the budget test; the groups in `crates/cli/tests/it/mcp.rs`.

## Completion notes

Done as the scope says, with the deviations below.

- **Annotations:** `access(op, session) -> Access` in
  `crates/cli/src/mcp.rs` is one exhaustive `match` (a new `Op` fails
  to compile until it has a row), each row a `title` and an `Effect`
  (`Reads`, `Writes`, `Loses`: `readOnlyHint` and `destructiveHint`),
  `idempotent` and `open_world`. Every tool lists all four hints and
  its `title`; `step`'s is `Play the session's game on`. `frame_png`'s
  description says it plays the game on with `every`, and it is read-only
  but not idempotent (each such call plays on: CodeRabbit's review).
- **Size, before and after** (the old protocol's `tools/list` result,
  compact JSON, 29 tools): **264,746 bytes before, 158,864 after**
  (annotations added, output schemas compacted). `TOOLS_LIST_BUDGET` is
  159,744 (158,864 rounded up to 4 KiB). Its test fails over the budget,
  and when the list is 4 KiB or more under it (so it only goes down, as
  `tools/line-budget.ron`'s does).
- **Compact answer schemas:** `compact` leaves out `description` and
  `title` below the top level and keeps a property named either. The
  input schemas are whole. `INSTRUCTIONS` names `shuyi schema
  <tool>.output` for the words. 3434 is not done, so the resource
  `shuyi://schema/<name>` is 3434's: its clause now says so (**From 3471
  (done)**).
- **Groups:** `shuyi mcp --tools <groups>`, `SHUYI_MCP_TOOLS` (the flag
  wins), `shuyi mcp install --tools <groups>` (it writes `--tools` after
  `mcp` in each entry, `all` too, so it wins over the environment). A tool left out is `-32602`
  naming its group, on both protocols, and on 2026-07-28 makes no task.
  `shuyi mcp --help` lists each group's tools from the table.

Deviations:

- **Size:** 1,272 counted lines (`cargo xtask pr-size`: code 581, tests
  619, docs 70), past the estimated 700, mostly tests. It would split
  cleanly at the groups (`--tools`, `SHUYI_MCP_TOOLS`, `install --tools`,
  forwarding), after the annotations, compaction and budget.

- **The tools the ticket didn't name.** It was written for 26 tools;
  there are 29, and its access lists left out some. `changes` reads,
  `openWorldHint: true`, the only one: it fetches the change feed from
  the engine's site with curl, so "`openWorldHint: false` on all" didn't
  hold. `clip` and `compare` write their GIF (idempotent: the same
  replay gives the same bytes). `playtest` writes its run into the
  history (`target/playtest-history`), so it isn't read-only. `step`
  plays the session's game on: writes, not destructive. `stop` is
  destructive (the running game is lost), as `start` and `reset`.
  `bake` and `sfx` are idempotent as well as `add`.
- **Their groups:** `changes` is in `look`; `clip` and `compare` in
  `test`, beside `replay`.
- **`run` stays read-only** as the ticket says, though `perf_out` (and
  `attach`'s `screenshot`) write a file the call names.
- **A forwarded server gets the groups in `SHUYI_MCP_TOOLS`**, `all`
  too, not as `--tools` on its command line: an older engine's server
  refuses a flag it doesn't know, and would then answer nothing. A
  `--tools` in its own `.mcp.json` entry is left out of its words, so
  this server's groups govern it. Its list is also cut
  to the groups here, so an older one that lists every tool is cut too.
- **The budget test is a unit test** (`mcp::tests`), reading the
  server's own `tools/list` answer through `Server::handle`, so it runs
  in every `cargo test -p shuyi-cli` without building a game; the
  integration test checks the groups through the binary, and the step
  answer against the listed schema.
- The Python SDK client of CI's `mcp-client` job (3462) validates
  `structuredContent` against the listed `outputSchema` too.

Breaking: shuyi-cli: `mcp::install::{Agent::entry, Agent::file_text, plan}`: take the groups of tools the entry lists (`--tools`), `None` for all

```migration
since: 0.1.0
what: An MCP install entry takes the groups of tools it lists, None for every one.
old: Agent::entry(&str); Agent::file_text(Option<&str>, &str); plan(&Path, &Machine, &str)
new: Agent::entry(&str, Option<&str>); Agent::file_text(Option<&str>, &str, Option<&str>); plan(&Path, &Machine, &str, Option<&str>)
before: |
  let entry = agent.entry("cargo shuyi");
after: |
  let entry = agent.entry("cargo shuyi", None);
find: ["entry(\"cargo shuyi\")"]
```

Breaking: shuyi-cli: `mcp::install::Options`: `#[non_exhaustive]`, with `tools`; build it with `parse_args` or `Options::default()` and assign its fields

```migration
since: 0.1.0
what: install's options may grow; build them from the default.
old: Options { dry_run, yes, command }
new: Options::default() with its fields assigned
before: |
  let options = Options { dry_run: true, yes: false, command: None };
after: |
  let mut options = Options::default();
  options.dry_run = true;
find: ["Options { dry_run: true, yes: false, command: None }"]
```

Behaviour: shuyi-cli: `shuyi mcp`'s `tools/list`: each tool has `annotations`, and its `outputSchema` has no `description` or `title` below its top level (the input schemas are unchanged)
Behaviour: shuyi-cli: `shuyi mcp` reads `SHUYI_MCP_TOOLS` and `--tools`, and refuses an unknown group (exit 2)
Behaviour: shuyi-cli: the MCP server's instructions and `frame_png`'s description say more (the annotations, `shuyi schema`; that `every` plays the game on)

The game: `gh search code --repo ibasho-corp/visions-of-shuyi` for
`mcp::install`, `SHUYI_MCP_TOOLS`, `outputSchema` and `readOnlyHint`
finds nothing; the game runs `shuyi mcp` from its `.mcp.json` and reads
no output schema's words.

Book: `site/content/learn/book/tools-for-agents.md`, *The MCP server*:
the annotations, the compact schemas and `shuyi schema`, the budget, and
the groups with `install --tools`.
Skills: none, no schema file, template, format or problem code changed:
the schema files are as they were, only the listing compacts them.
Follow-ups: none

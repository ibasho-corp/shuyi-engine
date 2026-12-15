---
id: "3490"
title: "Each tool says what it may change: access tiers as MCP annotations, shuyi tools --json lists the whole contract, and the tool list's size has a cap"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3490 — Tool access tiers and the contract as one listing

## Context

- **Unreal's MCP** maps its `AIAccessMode` (Read, Write, Execute) to MCP's `readOnlyHint`, so a
  client knows when to ask the user (`docs/research/2924-agentic-engines.md` (Part 4, Mainstream engines), Unreal). **Defold** sorts tools
  into tiers: read-only, verification, modification, privileged.
- **Context Engine** returns its whole contract with `context describe --json`, and **ForgeAX**
  with `forgeax help --tree --json`.
- **Unity-MCP's** benchmark reports tokens per task, and Unreal, Godot and CoplayDev load tool
  schemas lazily, because tool lists crowd the context.

Shuyi's `crates/cli/src/mcp.rs`, `tool_listing`, emits `name`, `description`, `inputSchema`
and `outputSchema`. A grep of `crates/cli/src` for `readOnlyHint` or `annotations` finds
nothing.

On the command line, `shuyi schema <op>` gives one op's schemas, and nothing lists every op
with its tier, or the CLI-only commands (3427 lists them in prose). The size of `tools/list`,
27 tools each with a full output schema, is never measured.

## Nick input

None.

## Scope

**In:**
- **`Access`**, a closed enum in `crates/cli/src/contract.rs` with four values:
  - `Reads` — reads files, writes none outside `target/`;
  - `Plays` — runs the game headless, or holds a session;
  - `Writes` — writes or changes the game's files;
  - `Builds` — writes packages or other output beside the game.

  `Op::access(self) -> Access` is a `match` with no wildcard arm, so a new op fails to compile
  until it is placed. Proposed placements, which the session checks against each op's code:
  - `Reads`: `check`, `lint`, `modules`, `explain`, `docs`, `doctor`, `import`;
  - `Plays`: `run`, `scene`, `replay`, `crash`, `playtest`, `attach`, and the session tools;
  - `Writes`: `new`, `add`, `sfx` with `out`, `autobalance` with `apply`;
  - `Builds`: `bake`, `export`.

  An op whose tier depends on its input (`sfx`, `autobalance`) takes the higher tier.
- **MCP annotations** on each tool: `title`, `readOnlyHint` (true for `Reads`; `Plays` writes
  nothing of the game's, so true too: decide on the day by the spec's wording),
  `destructiveHint` (true only where an existing file may be overwritten), `idempotentHint`,
  and `openWorldHint` (true for `doctor` and `attach` if they reach outside the project: check
  each).
- **`shuyi tools [--json]`**:
  - It prints exactly what `tools/list` returns (the same function, `mcp::tools()`).
  - Then it prints every CLI-only command (`repos`, `reveal`, `trim-targets`, `seed-target`,
    `bench`, `web`, `preview`, `frame-png`, `font-atlas`, `glyph-tiles`, `app-info`,
    `lang-status`, `check-keys`, `check-text`, `private-assets`, `schema`), each with a
    `why_cli_only` line.
  - It ends with the problem codes' ids and titles.
  - A test checks that every name in `COMMANDS` is either a tool or listed, so the listing
    can't miss one.
- **A size cap:** a test measures `tools/list`'s JSON and fails over a fixed number of bytes,
  set at the measured size plus 10 % and written in the test with the date. The cap may only
  drop, and a raise needs a line in the PR saying why. If the measured size is over 40 KB, the
  completion notes say so and propose lazy loading as a follow-up.
- `docs/contract.md`: an *Access* column in *The operations*.

**Out (do not do):**
- The tools' descriptions and the docs' operation lists: 3427.
- Lazy or progressive tool loading: a follow-up if the size says so.
- Asking the user before a `Writes` tool: that is the client's job, from the hints.

**Estimated size:** about 600 lines (code 250, tests 250, docs 100).

## Implementation steps

1. Add `Access` and `Op::access`, with the placement checked against each op's code.
2. Add the annotations in `tool_listing` (`crates/cli/src/mcp.rs`), on both protocol
   generations (ADR-0156's `of_old` and `of_stateless` both use `tools()`).
3. Add `shuyi tools` (`COMMANDS`, `usage`), with its `--json` and its completeness test against
   `COMMANDS`.
4. Add the size test, and the *Access* column in `docs/contract.md` (its table test in
   `crates/cli/tests/it/docs.rs`).
5. Run the `document` skill, then `run-gates`.

## Acceptance criteria

- [ ] Every tool in `tools/list` has `annotations` with the five hints. `docs` has
      `readOnlyHint: true`; `new` has `readOnlyHint: false`; `export` has `readOnlyHint: false`.
- [ ] `shuyi tools --json` holds every tool and every CLI-only command, and a test fails a new
      `COMMANDS` name missing from both.
- [ ] The size test fails when one description grows past the cap (a test with a padded copy).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Op::access` for each op; the annotations' JSON for each `Access`.
- Integration: `tools/list` over both protocols; `shuyi tools --json` against `COMMANDS`; the
  size cap.

## Completion notes

*(Filled in by the session that completes the ticket.)*

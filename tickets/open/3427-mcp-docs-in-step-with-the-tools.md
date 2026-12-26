---
id: "3427"
title: "The MCP server's docs and descriptions say what its tools take, and tests keep the docs' lists of operations in step"
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3427 — The MCP server's docs and descriptions say what its tools take, and tests keep the docs' lists of operations in step

## Context

Found by the docs audit of 2026-11-25. The tool list itself is right:
`mcp::tools` builds it from `Op::ALL` and `Op::SESSION`, and
`crates/cli/src/mcp/tests.rs` checks each op is a tool once, with the
right `project`. What drifted is the words around it, and two lists no
test reads.

- **Who takes `project`.** `docs/contract.md`, *The MCP server* (about
  lines 2089–2092): "The tools that run the game, and `lint`, take
  `project` … `lint` runs in the server". `modules` and `add` take it
  too and also run in the server (`takes_project` in
  `crates/cli/src/mcp.rs`, its test in `mcp/tests.rs`; `one_off` in
  `mcp/host.rs`). The server's instructions (`INSTRUCTIONS`,
  `crates/cli/src/mcp/server.rs`, about line 35) and `mcp.rs`'s module
  doc (about line 7) say only "the tools that run the game take
  `project`".
- **Stale descriptions** in `mcp::description`: `export` (`EXPORT`,
  `mcp.rs` about line 381) lists `windows`, `linux`, `macos`, `web`, not
  `playdate`, and names neither `edition` nor `with`; `doctor` doesn't
  name its optional `gh` and `ssh-keygen` checks. (`new`'s is 3426's.)
- **What isn't a tool.** contract.md says "Each operation is a tool"
  (about line 2085), yet `schema` is a row of *The operations* (about
  line 36) and no tool, and only `repos`, `reveal`, `trim-targets` and
  `seed-target` are said to be the CLI's alone (about lines 72–76).
  `bench`, `web`, `preview`, `frame-png` (one-off, to a file),
  `font-atlas`, `glyph-tiles`, `app-info`, `lang-status`,
  `check-keys`/`check-text` (covered by `lint`) and `private-assets` are
  commands an agent may look for as tools. The template's `AGENTS.md`
  (`templates/shuyi-default/base/AGENTS.md`, about line 96) says of
  `mcp install`: "each command is a tool".
- **The book's chapter 10** (`site/content/learn/book/tools-for-agents.md`,
  about lines 54–56) lists the operations without `export`, `crash` and
  `blender` (`Op::Crash`, #625; in `Op::ALL`, `crates/cli/src/contract.rs`, about
  line 163). Its session
  table (about lines 125–137) is right, but its `frame_png` row doesn't
  name `every` and `count`.
- **No test** reads the book's list of operations or either session
  table (contract.md's and the book's) against `Op::ALL` and
  `Op::SESSION`. And `Op::ALL` is a hand-written slice
  (`crates/cli/src/contract.rs`, about line 137): nothing checks that a
  new `Op` variant is in `ALL` or `SESSION`, so a new op could miss the
  MCP server with every test passing. `tests/it/docs.rs` (about lines
  82–118) already checks contract.md's table and the README's row.
- **Three more lists have drifted from the code's tables** (`access`,
  `group` and `tasked` in `crates/cli/src/mcp.rs`):
  - contract.md's annotations table (about line 2101) names neither
    `verify` (reads) nor `voice` (`destructiveHint: true`);
  - its groups table (about line 2146) leaves `verify` out of `test`. The
    book's groups (about line 295) have it, and leave `blender` out of
    `make`;
  - the *Tasks* paragraph (about line 2185) and the book (about line 229)
    name five long tools, without `verify` and `voice`.

  An agent that starts the server with `--tools` reads there that
  `verify`, which says a game is finished, is in no group.
- **No docs rule names the MCP server.** `tools/docs-rules.ron`'s
  contract rules (about lines 28–54) send a schema change to the skill
  pack, the book and `docs/contract.md`, but none to the tools'
  descriptions in `crates/cli/src/mcp.rs` (`mcp::description`), so an
  operation's new field reaches the docs and not what an agent reads in
  `tools/list` (found by the retro of PRs #489–#680).

**From 2873 (done):** *The operations* is an index of one-line rows
with a `### ` section per op under `## Each operation`, and `schema` has
a row and a section there: settle `schema` in that shape, and keep
2873's 30-word cap passing (`operations_index_problems` in
`tests/it/docs.rs`).

Amended 2026-12-22 (audit): the annotations, groups and tasks lists are fixed too, with one test that reads them against the code.

## Nick input

None.

## Scope

**In:**

- contract.md *The MCP server*: every tool that takes `project`, and
  which run in the server; a short list of the commands that are the
  CLI's alone, each with why in a few words (to a file, a server of its
  own, covered by `lint`, …), and `schema` among them or out of *The
  operations*, whichever the docs test allows without weakening it.
- The server's `INSTRUCTIONS` and `mcp.rs`'s module doc: who takes
  `project`, in the same words.
- `EXPORT` and `doctor`'s descriptions.
- The template's `AGENTS.md` line: "each operation is a tool".
- Chapter 10: `export`, `crash` and `blender` in the list, and any other
  that `Op::ALL` holds on the day; `every` and `count` in
  `frame_png`'s row.
- The annotations and groups tables and the *Tasks* sentence of
  contract.md, and the book's groups and long tools: each names what the
  code's tables hold.
- **A `contract-mcp` docs rule** in `tools/docs-rules.ron`: changes "An
  operation or a field of the contract", triggers
  `crates/cli/schemas/**`, home `crates/cli/src/mcp.rs` ("the MCP
  server's descriptions", part "the tool's description"), with a mark no
  other rule has (`MCP:`). Its tests beside the other rules'
  (`crates/xtask/src/docs_rules/tests.rs`).
  **Either order with 3557:** if 3557 is done, the rule's mark passes its
  unique-mark check and its waiver takes a reason as 3557's `waived`
  asks: follow its mark naming if `MCP:` doesn't fit; if not, nothing to
  do (3557 checks this rule's mark with the others when it lands).
- **Tests** (in `crates/cli/tests/it/docs.rs` beside the others, or the
  crate's own):
  - every `Op` is in `Op::ALL` or `Op::SESSION` (a `match` with no
    wildcard arm, so a new variant fails to compile until it is placed);
  - chapter 10's list of operations equals `Op::ALL`'s names, as
    contract.md's table is checked;
  - both session tables list exactly `Op::SESSION`'s tool names;
  - each tool's description names every required property of its input
    schema (the optional ones are left to judgment);
  - for each op of `Op::ALL` and `Op::SESSION`, contract.md's annotations
    table has the tool in the row of its effect (read-only, writes or
    destructive), both groups lists have it in its group, and both tasks
    lists name exactly the `tasked` ops. It calls `access`, `group` and
    `tasked`, so it lives in the crate (two are `pub(crate)`) and holds
    however those are written. It leaves out the one-off `scene`, which is
    no tool, reads "the session's tools" as `Op::SESSION` and "`start`
    (without `link`)" as `start`, and leaves the `idempotentHint` and
    `openWorldHint` rows, which are prose with exceptions, alone.

**Either order with 2882:** if 2882 is done, `INSTRUCTIONS` names
`verify`'s `guide` and `patch`, and a test in
`crates/cli/src/mcp/server/tests.rs` pins the tools it names: keep them
while rewriting its `project` sentence; if not, nothing to do (2882 adds
them).

**Either order with 3490** (`shuyi tools --json`): if 3490 is done, its
table in the code has every command that is no tool, with why: write
contract.md's list from it; if not, write the list by hand, and 3490
checks it against its table.

**Out (do not do):**

- the `new` tool's description and its `questions` (3426);
- making any CLI-only command a tool;
- checking that every CLI flag reaches the op's input (3429).

## Implementation steps

1. Read `crates/cli/src/mcp.rs` (`tools`, `takes_project`,
   `description`), `mcp/server.rs`, `mcp/host.rs`'s `one_off`,
   `contract.rs`'s `Op`, and `tests/it/docs.rs`.
2. Write the tests first and see them fail on today's docs.
3. Fix contract.md, the instructions, the descriptions, the template's
   line and chapter 10.
4. The `contract-mcp` rule and its test, and the docs map's row
   (`docs/README.md`) that names `tools/docs-rules.ron`'s rules.
5. Run the gates.

## Acceptance criteria

- [ ] contract.md, the server's instructions and `mcp.rs`'s doc name
      every tool that takes `project`.
- [ ] contract.md lists the CLI-only commands with why, and says what
      `schema` is.
- [ ] `export`'s description names `playdate`, `edition` and `with`;
      `doctor`'s names its optional checks.
- [ ] Chapter 10 lists every operation of `Op::ALL`, `export`, `crash`
      and `blender` among them.
- [ ] A PR that changes a schema and not `crates/cli/src/mcp.rs` fails
      `cargo xtask docs-rules` under `contract-mcp` without its mark's
      line (a test).
- [ ] contract.md and the book name `verify`, `voice` and `blender` in
      every list of the Context they are missing from.
- [ ] The five tests exist and pass, and each fails when its list loses
      a name (shown in the completion notes).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- The five tests above.
- The `contract-mcp` rule's case in `crates/xtask/src/docs_rules/tests.rs`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

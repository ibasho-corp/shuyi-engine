---
id: "3486"
title: "A new game's agent settings: a check after every edit, the MCP server's entry, and a read-only engine-docs agent"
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

# 3486 — A new game's agent settings

## Context

**Arcane's template** (`templates/default/.claude/settings.json`, from `docs/research/2924-agentic-engines.md` (Part 1, Arcane) §1.3)
ships three things:
- a **PostToolUse hook** that runs `arcane check` after every Edit or Write and prints "Type
  errors detected";
- a **read-only API subagent**, `@arcane-api`;
- MCP configs for three IDEs.

Godot's godot-ai attaches diagnostics, "error doorbells", to every write's answer.

The failure each one names is the same: an agent edits, the build breaks, and it finds out
turns later. Arcane's own lesson is that `arcane check` passed silently when `tsc` was
missing, which made its hook a no-op on a fresh machine.

What Shuyi's template has today:
- `templates/shuyi-default/base/` holds `AGENTS.md` and `CLAUDE.md`, and no `.claude/` folder.
- `.mcp.json` comes only from `cargo shuyi mcp install` (`crates/cli/src/mcp/install.rs`,
  which asks first), or from the dev container's `postCreateCommand`.
- In the blind race (3432) the agent starts in an empty folder. It runs `shuyi new` mid-session,
  so nothing tells it to check after each edit.

`cargo shuyi` is the alias `run -q -p <crate> --example tools --features tools --`
(`templates/shuyi-default/base/.cargo/config.toml`). So when the game's code is broken, the
tool program fails to build, and that build error is the diagnostic.

## Nick input

None. Auto-trusting the MCP server in project settings is left out here; it is a question for Nick that no ticket asks yet.

## Scope

**In:**
- **`shuyi edited [<file>…] [--hook]`**, a new command of `shuyi-cli` (`COMMANDS` in
  `crates/cli/src/lib.rs`):
  - It takes the files just edited, or with `--hook` reads Claude Code's PostToolUse JSON on
    stdin (`tool_input.file_path`).
  - Data files are checked as `check` would, and only the edited ones: a file under the
    project's `files/` or its private files, or a `shuyi.ron`. It prints at most 30 lines, the
    first error first, each with file, line and problem code.
  - For a `*.rs` or `Cargo.toml` it prints nothing more: the build that ran the tool program
    already compiled the code.
  - Exit codes: 0 when clean, 1 when it found something.
  - With `--hook`, its findings go to stderr, which the harness shows the agent.
- **`templates/shuyi-default/base/.claude/settings.json`**:
  - `env.MCP_TIMEOUT` is the same value as `install::MCP_TIMEOUT` (300000); a test keeps them
    equal.
  - A `PostToolUse` hook on `Edit|Write|MultiEdit` (the tool names as Claude Code's hooks
    docs give them on the day) runs `cargo check -q --workspace --all-targets
    --message-format short && cargo shuyi edited --hook || exit 2`. Exit 2 is the code that
    hands stderr back to the agent: check on the day.
  - A missing `cargo` fails loudly, never silently (Arcane's lesson): the `|| exit 2` covers
    it, and a test runs the hook command with `PATH` emptied.
- **`templates/shuyi-default/base/.claude/agents/shuyi-docs.md`**:
  - A subagent that answers "how do I … in Shuyi" by running `cargo shuyi docs`,
    `cargo shuyi explain`, and by reading the
    engine's source in cargo's git checkout.
  - It is read-only: no Edit or Write tools, as the harness's subagent docs allow on the day.
  - It runs on the small model of the pair, and answers with the item's path, its signature
    and a five-line example.
- **`shuyi new` writes the MCP entry.** The composer (`crates/cli/src/template/compose.rs`)
  writes `.mcp.json` as `install::main --yes` would for Claude Code alone, and does not run
  `--ready`. `--no-mcp` leaves it out. `.claude/settings.json` from the template merges with
  `install::settings_text`, which already keeps what is there.
- **For harnesses without hooks:** the template's `AGENTS.md` gets a section *After every
  edit*, in three lines: run the hook's command by hand, and what its exit code means.
- `docs/templates.md` and the book's chapter 10 (`site/content/learn/book/tools-for-agents.md`)
  get a short paragraph each.

**Out (do not do):**
- `enableAllProjectMcpServers` or any setting that trusts a server for the user (Nick's question above).
- 3415's `build` operation and its structured diagnostics: this ticket uses cargo's short
  format. A switch to 3415's list is a follow-up after both land.
- Hooks for other harnesses' formats (Codex, Cursor, Gemini): they get the `AGENTS.md` section.
- Any Rust in the game's own code: the template's line cap (`tools/line-budget.ron`, 220) is
  untouched.

**Estimated size:** about 800 lines (code 300, tests 300, docs and data 200).

## Implementation steps

1. Read Claude Code's hooks and subagents docs on the day: the PostToolUse JSON, the exit
   code that feeds stderr back, the subagent front matter and how its tools are restricted.
   Write what you found into the code's doc comments.
2. Add `crates/cli/src/edited.rs`:
   - it reads the hook JSON with `serde_json`;
   - it sorts the paths into data and code by the project's `shuyi.ron` (`crate::project::Project`);
   - it runs `check`'s per-file readers (the same ones `import` uses) on the data files;
   - it caps the output at 30 lines.
   Register it in `COMMANDS` and `usage` (`crates/cli/src/lib.rs`).
3. Add `templates/shuyi-default/base/.claude/settings.json` and `.claude/agents/shuyi-docs.md`.
   Update `crates/cli/src/template/plans.golden`.
4. In `compose.rs`, write `.mcp.json` through `install`'s entry writer, with a `--no-mcp` flag
   in `new`'s flags (`crates/cli/src/contract/new.rs`) and its question in
   `contract/new/questions.rs` if the wizard lists flags there.
5. Write the *After every edit* section in `templates/shuyi-default/base/AGENTS.md`. Add a row
   for `edited` to its tools table, and update the skill `skills/shuyi-new-game/SKILL.md`, which
   names the MCP set-up.
6. Add tests, then the docs (`document` skill), then `run-gates`.

## Acceptance criteria

- [ ] A new `blank` game has `.claude/settings.json` with the hook and `MCP_TIMEOUT`,
      `.claude/agents/shuyi-docs.md`, and `.mcp.json`; `--no-mcp` leaves `.mcp.json` out.
- [ ] `cargo shuyi edited --hook` fed a hook JSON naming `crates/game/files/en.ron`, holding a
      broken entry, exits 1 and prints its file, line and code; fed a clean file, it exits 0
      and prints nothing.
- [ ] The hook command exits 2 with a message when `cargo` is not on `PATH` (a test).
- [ ] `install::MCP_TIMEOUT` and the template's value are kept equal by a test.
- [ ] `cargo xtask template-lines --check` passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hook JSON read, with a missing `file_path` and with an unknown tool; the sorting
  into data and code; the 30-line cap.
- Integration: `shuyi new` into a temp folder lists the new files (`plans.golden`); `edited`
  on a broken and a clean data file; the hook command with `PATH` emptied.

## Completion notes

*(Filled in by the session that completes the ticket.)*

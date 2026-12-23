---
id: "3486"
title: "A new game's agent settings: a check after every edit, the MCP server's entry, and a read-only engine-docs agent"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["2558"]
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
- `install::AGENTS` has a project file for Claude Code (`.mcp.json`), Cursor
  (`.cursor/mcp.json`), VS Code (`.vscode/mcp.json`) and Gemini CLI
  (`.gemini/settings.json`). `mcp install` finds the last three only by a folder or a program on
  that machine, so one developer's commit leaves out a teammate's agent.
- By Gemini CLI's docs (the audit's reading; check on the day), it reads `GEMINI.md` by default,
  and `AGENTS.md` only when `context.fileName` names it. Nothing sets either, so a Gemini session
  has none of the game's rules.

`edited` reads a data file with `import`'s kinds, and today none of them reads a new game's
`en.ron` or `keymap.ron`, so a clean `en.ron` would fail as a broken one does. 2558 adds those
kinds.

`cargo shuyi` is the alias `run -q -p <crate> --example tools --features tools --`
(`templates/shuyi-default/base/.cargo/config.toml`). So when the game's code is broken, the
tool program fails to build, and that build error is the diagnostic.

A hook after every edit blocks the agent, so what it runs matters:
- Building and linking the tool program after a change in the rules took
  7.4–11.0 s on Nick's PC under load (`docs/research/2905-code-reload.md`).
- `cargo check` and `cargo build` keep separate results, so running both
  compiles the game's crates twice.
- The game's `build.rs` watches `files/`, so an edit of a data file
  compiles the game again too.
- An edit of a document needs no cargo at all.

Amended 2026-12-22 (audit): the hook is chosen by the edited file's path
and runs one cargo command for code, one for data and none for the rest.
A new game carries every supported agent's MCP entry.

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
  - For any other file, and one outside the project, it exits 0 and prints nothing.
  - Exit codes: 0 when clean, 1 when it found something.
  - With `--hook`, its findings go to stderr, which the harness shows the agent.
- **`templates/shuyi-default/base/.claude/settings.json`**:
  - `env.MCP_TIMEOUT` is the same value as `install::MCP_TIMEOUT` (300000); a test keeps them
    equal.
  - `PostToolUse` hooks on `Edit|Write|MultiEdit` (the tool names as Claude Code's hooks
    docs give them on the day), chosen by the edited file's path with the harness's own path
    filter, so no script of ours decides and it works on Windows:
    - **code** (`*.rs`, `Cargo.toml`): one cargo command, `cargo check -q --workspace
      --message-format short || exit 2`, or a build of the tool program with the same
      message format, which the next `cargo shuyi` then finds done. Step 1 measures both on a
      new grid game, five Rust edits each followed by a `cargo shuyi check`, and keeps the one
      with the lower median total. Without `--all-targets`, an error only a test has shows
      later, at the clippy and tests of the game's *The gates*: the docs say so.
    - **data** (the project's `files/`, its private files, `shuyi.ron`): `cargo shuyi edited
      --hook || exit 2` alone.
    - **anything else** (a document, `NOTES.md`): no hook runs.

    Exit 2 is the code that hands stderr back to the agent: check on the day. If the harness
    has no path filter that day, one hook runs `cargo shuyi edited --hook || exit 2` for every
    edit: a code edit's build error is its answer, and a document costs one cargo command
    with nothing to build.
  - Each hook sets its own `timeout`, long enough for a new game's first, cold build
    (`MCP_TIMEOUT`'s 300 s unless that build measures longer), and the notes say what the
    agent sees when it runs out.
  - A missing `cargo` fails loudly, never silently (Arcane's lesson): the `|| exit 2` covers
    it, and a test runs each hook's command with `PATH` emptied.
- **`templates/shuyi-default/base/.claude/agents/shuyi-docs.md`**:
  - A subagent that answers "how do I … in Shuyi" by running `cargo shuyi docs`,
    `cargo shuyi explain`, and by reading the
    engine's source in cargo's git checkout.
  - It is read-only: no Edit or Write tools, as the harness's subagent docs allow on the day.
  - It runs on the small model of the pair, and answers with the item's path, its signature
    and a five-line example.
- **`shuyi new` writes the MCP entries.** The composer (`crates/cli/src/template/compose.rs`)
  writes the file of every row of `install::AGENTS`, through `Agent::file_text` with no old
  text, whatever is installed on the machine, and does not run `--ready`. Codex and Cursor are
  the case for it; VS Code and Gemini come from the same table. `--no-mcp` leaves all of them
  out. `.claude/settings.json` from the template merges with `install::settings_text`, which
  already keeps what is there. The dev container's step stays: its `mcp install` runs `--ready`.
- **Gemini CLI reads the game's rules.** Choose one on the day: a two-line `GEMINI.md` in the
  template that imports `@AGENTS.md`, as its `CLAUDE.md` does (the simpler), or `file_text`
  setting `context.fileName` to name `AGENTS.md`, which also reaches games already made through
  `mcp install`, and keeps a list the user has, adding to it.
- **For harnesses without hooks:** the template's `AGENTS.md` gets a section *After every
  edit*, in three lines: which command to run by hand after code and after data, and what its
  exit code means.
- `docs/templates.md` and the book's chapter 10 (`site/content/learn/book/tools-for-agents.md`)
  get a short paragraph each.

**Out (do not do):**
- `enableAllProjectMcpServers` or any setting that trusts a server for the user (Nick's question above).
- 3415's `build` operation and its structured diagnostics: this ticket uses cargo's short
  format. A switch to 3415's list is a follow-up after both land.
- Running the last built tool program without cargo: a follow-up, if the measured time of a
  data edit asks for it.
- Hooks for other harnesses' formats (Codex, Cursor, Gemini): they get the `AGENTS.md` section.
- Any Rust in the game's own code: the template's line cap (`tools/line-budget.ron`, 220) is
  untouched.
- Codex's row, `.codex/config.toml`, which is TOML where `file_text` writes JSON (3786 adds it
  to `install::AGENTS`; `new` writes every row, so it needs no list of its own here).

**Estimated size:** about 900 lines (code 360, tests 340, docs and data 200).

## Implementation steps

1. Read Claude Code's hooks and subagents docs on the day: the PostToolUse JSON, a hook's path
   filter and `timeout`, the exit code that feeds stderr back, the subagent front matter and
   how its tools are restricted. Write what you found into the code's doc comments. Measure
   the two commands for a code edit, as the Scope says.
2. Add `crates/cli/src/edited.rs`:
   - it reads the hook JSON with `serde_json`;
   - it tells the data files from the rest by the project's `shuyi.ron` (`crate::project::Project`);
   - it runs `check`'s per-file readers (the same ones `import` uses) on the data files;
   - it caps the output at 30 lines.
   Register it in `COMMANDS` and `usage` (`crates/cli/src/lib.rs`).
3. Add `templates/shuyi-default/base/.claude/settings.json` and `.claude/agents/shuyi-docs.md`.
   Update `crates/cli/src/template/plans.golden`.
4. In `compose.rs`, write each agent's file through `install`'s entry writer, with a `--no-mcp` flag
   in `new`'s flags (`crates/cli/src/contract/new.rs`) and its question in
   `contract/new/questions.rs` if the wizard lists flags there.
5. Write the *After every edit* section in `templates/shuyi-default/base/AGENTS.md`. Add a row
   for `edited` to its tools table, and update the skill `skills/shuyi-new-game/SKILL.md`, which
   names the MCP set-up.
6. Add tests, then the docs (`document` skill), then `run-gates`.

## Acceptance criteria

- [ ] A new `blank` game has `.claude/settings.json` with the hooks and `MCP_TIMEOUT`,
      `.claude/agents/shuyi-docs.md`, and, for each row of `install::AGENTS`, its file, which
      parses and holds the server's entry; `--no-mcp` leaves those files out.
- [ ] A Gemini CLI session in a new game is pointed at `AGENTS.md` (a test reads the file
      chosen above).
- [ ] `cargo shuyi edited --hook` fed a hook JSON naming `crates/game/files/en.ron`, holding a
      broken entry, exits 1 and prints its file, line and code; fed a clean file, it exits 0
      and prints nothing.
- [ ] Each hook's command exits 2 with a message when `cargo` is not on `PATH` (a test).
- [ ] In a Claude Code session on a new game, an edit of a `.md` file runs no hook, and an
      edit of a `.rs` or a `.ron` file runs exactly one (seen in the session, and written in
      the completion notes; in the fallback, a `.md` edit compiles nothing).
- [ ] The completion notes give each hook's median time on a new grid game, for a Rust edit
      and a data edit, and the first hook's time in a game never built, with the machine.
- [ ] `install::MCP_TIMEOUT` and the template's value are kept equal by a test.
- [ ] `cargo xtask template-lines --check` passes unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the hook JSON read, with a missing `file_path` and with an unknown tool; which files
  are data; the 30-line cap; the template's path filters over a list of paths of each kind.
- Integration: `shuyi new` into a temp folder lists the new files (`plans.golden`); `edited`
  on a broken and a clean data file; each hook's command with `PATH` emptied.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4037"
title: "A metamorphic property for the guard's worktree rule: a refusal survives every equivalent spelling of the arguments"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4037 — The guard's worktree refusal survives every equivalent spelling

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

The command guard refuses `git worktree remove` or `move` of a
relative path (`AGENTS.md`, *Environment*). The rule is `worktree()`
(`crates/guard/src/rules.rs:1376`). 3939's notes record four bypasses
review found one at a time (a `$FLAG` before the path, `--`, a path
starting with `-`, a path after the destination). Each became an
example in `a_worktree_is_removed_or_moved_by_its_absolute_path`
(`crates/guard/tests/rules.rs:154`). `crates/guard/Cargo.toml` has no
`[dev-dependencies]` section.

## Nick input

None.

## Scope

**In:**
- `proptest` as a `shuyi-guard` dev-dependency (MIT OR Apache-2.0,
  already in `Cargo.lock`).
- A generator of equivalent spellings and a 20-line oracle.
- The property over Bash and PowerShell.
- The existing cases kept.
- **Either order with 3956:** if 3956 is done, generate its quoting
  forms (`$"…"`, `$'…'`) as spellings of the path too; if not, nothing
  to do (3956 adds them to this generator).

**Out (do not do):**
- Other rules of the guard.
- How the guard splits quotes (3956).

## Implementation steps

1. Add `[dev-dependencies]` with `proptest` to `crates/guard/Cargo.toml`.
2. In `crates/guard/tests/rules.rs`, generate commands: git's global
   options (`-C dir`, `-c k=v`); `remove` or `move`; flags (`-f`,
   `--force`, `"$FLAG"`, `--`) in any order; a path and a destination,
   each relative or absolute (POSIX, `C:/`, `C:\`); and a wrapper
   (`timeout 5`, `env A=1`, `bash -c '…'`, `cmd /c …`,
   `pwsh -Command …`) or none.
3. Oracle (about 20 lines, in the test): refuse if any word that could
   be the path (any positional after the subcommand, and after `--`) is
   not absolute.
4. Property: the guard refuses a command exactly when the oracle does,
   in the Bash and the PowerShell readers.
5. Keep the existing cases at `rules.rs:154` as they are.

## Acceptance criteria

- [ ] The property holds over 2,048 cases in each shell.
- [ ] Reverting one of 3939's four fixes (by hand) fails it.
- [ ] Guard (AGENTS.md rule 14): the proptest in
      `crates/guard/tests/rules.rs`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: spellings against the oracle, in both shells.
- Unit: the existing worktree cases.

## Completion notes

*(Filled in by the session that completes the ticket.)*

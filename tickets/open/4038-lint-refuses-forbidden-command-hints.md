---
id: "4038"
title: "The engine lint refuses a message string that tells the reader to run a command the guard forbids, fixing mend-merges' git reset --hard hint"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4038 — The engine lint refuses a message that tells the reader to run a forbidden command

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3401 fixed `private-assets --pin` telling the reader to push the
private repository's `main`, with a test of that one message. The class
is any message string that tells an agent to run what the command guard
refuses (`AGENTS.md`, *Environment*: no forced push, no bare `git stash
pop`, `drop` or `clear`, no `--no-verify`, no `git worktree remove` or
`move` of a relative path, no `git reset --hard` or `git clean -f`
outside a scratch folder).

A live member: `crates/xtask/src/merges/mend.rs:148` tells the reader to
run `` `git reset --hard {short}^1` ``, shown to agents by a hook. An
agent that follows it hits the guard, or, where no hook runs the guard,
resets a worktree.

3578 adds a reader of the workspace's string literals to the engine
lint (`cargo run -p shuyi-cli -- lint`, `gates --fast`'s *engine lint*)
for runs of spaces; this rule reads the same literals.

The audit of 2026-12-22 proposes to close this ticket: its rule would
ship in the lint games run, and 3578 now holds it as rule 2 of `cargo
xtask check-strings`, with `mend.rs`'s hint and both fixtures.

## Nick input

None.

## Scope

**In:**
- A lint rule: a non-test string literal naming a forbidden command
  fails, with an allow-list that gives a reason for each entry.
- `mend.rs`'s hint rewritten with steps the guard allows.
- 3401's old message as the failing fixture.
- **Either order with 3578:** if 3578 is done, read literals with its
  reader; if not, add the literal reader here and 3578 reuses it.

**Out (do not do):**
- The run-of-spaces rule (3578).
- Changing what the guard refuses.

## Implementation steps

1. Add the rule to the engine lint in `shuyi-cli` (beside
   `check_text.rs`'s string checks): a literal outside tests that
   contains `reset --hard`, `clean -f`, `--no-verify`, `push --force`,
   `push -f`, `stash pop`, `stash drop`, `stash clear`,
   `worktree remove`, `worktree move`, or a push of `HEAD:main` fails,
   naming the file, the line and the command.
2. An allow-list in the rule, each entry with its reason: the guard's
   own refusal texts (`crates/guard/src/rules.rs`), and `refs.rs`'s own
   argument strings that run such a command in a scratch folder.
3. Rewrite `mend.rs:148`'s hint with a sequence the guard allows (for
   example, a new branch from `{short}^1`, merge again, commit only the
   resolution).
4. Fixtures: 3401's old message fails; the old `mend.rs` hint fails; the
   new hint and an allow-listed literal pass.

## Acceptance criteria

- [ ] `cargo run -p shuyi-cli -- lint` passes on the workspace, and fails
      on each fixture of step 4 that should fail.
- [ ] `mend.rs`'s hint names no forbidden command.
- [ ] Guard (AGENTS.md rule 14): the lint rule, run by `gates --fast`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the fixtures in step 4; the allow-list's reasons are non-empty.

## Completion notes

*(Filled in by the session that completes the ticket.)*

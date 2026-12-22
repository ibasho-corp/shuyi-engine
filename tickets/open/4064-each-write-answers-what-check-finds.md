---
id: "4064"
title: "Each write through the contract answers with what the game's check finds after it: patch, add, import, sfx and autobalance --apply read their work back and name the problems the write brought"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/patch.rs", "crates/cli/src/contract/add.rs", "crates/cli/src/contract/import.rs", "crates/cli/src/contract/sfx.rs", "crates/cli/src/contract/autobalance.rs", "crates/cli/src/contract/check.rs", "docs/contract.md"]
---

# 4064 — Each write through the contract answers with what check finds after it

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 6) found that Talos Engine runs its `critic.check` on every write an
agent makes (unreachable goals, missing scripts, budgets;
`https://docs.talosengine.ai/latest/api/tools/index.html`), and
Enginewright reads each write back (`github.com/shanyup/enginewright-unreal-mcp`).
A benchmark of the same months (GameSWE, cited in the report, its arXiv
id not verified) found that at least 31% of agents' failures were agents
saying a check passed when it hadn't.

Shuyi's `check`, `lint` and `verify` exist (`docs/contract.md`), but the
agent has to call them. `patch` already refuses text a kind no longer
reads (`PatchOutput`, `crates/cli/src/contract/patch.rs`), yet the
game's own validators (`check`, `crates/cli/src/contract/check.rs`,
`fn check`) run only when called. An agent that patches a map, imports
a sheet or adds a module learns of the broken cross-reference it made
only if it remembers to run `check`.

## Nick input

None.

## Scope

**In:**
- Each operation that writes a game's files (`patch`, `add`, `import`,
  `sfx` when it writes, and `autobalance --apply`) runs the game's
  `check` (no target, no `baked`) once before its write and once after,
  and answers with a new field `after_write`: the errors and warnings
  that are new after the write (by code, file and message), and the
  ones it fixed.
- A write stays written whatever `after_write` holds: the write is not
  undone. The answer is not ok when `after_write` has a new error, with
  a limit naming how many and the first one, so an agent can't miss it.
  `patch` answers its `inverse` as before, which undoes it.
- A flag `--no-check` (`no_check` in JSON) skips both runs, for a batch
  of writes that is checked once at its end. `check` runs whole: the
  contract has no partial check today, and a cross-reference broken
  in another file is the point.
- `dry_run` patches run the check against the patched text without
  writing, through the same `session_edited` overlay `compare` uses
  (`GameTools::session_edited`); a game whose tools don't offer it
  answers `after_write: null` with a limit.
- The MCP tools take the same field, and their output schemas gain it.
- `after_write` is a new type, `#[non_exhaustive]` with a constructor
  (ADR-0039); the answers gain an optional field, which is additive.

**Out (do not do):**
- Running `lint`, `verify` or `playtest` after a write: they are slow
  or play the game. A follow-up can add them to the hook if the field
  proves useful.
- Undoing a write that brought errors.
- Writes made by the game itself or by an editor outside the contract.

**Estimated size:** about 900 lines (code 450, tests 350, docs 100).

## Implementation steps

1. In `crates/cli/src/contract/check.rs`, add
   `pub fn after_write(before: &CheckOutput, after: &CheckOutput) -> AfterWrite`,
   comparing problems by code, file and message (not by order).
2. Add `AfterWrite { new_errors, new_warnings, fixed }` beside it,
   `#[non_exhaustive]`, with `JsonSchema`.
3. In `patch.rs`, `add.rs`, `import.rs`, `sfx.rs` and
   `autobalance.rs` (its `--apply` path), call `check` before and after
   the write, unless `no_check`, and set the answer's `after_write`, its
   ok and the limit.
4. For `patch --dry-run`, build the after check from the edited
   session overlay.
5. The flag in each operation's `parse_args` and usage; the MCP input
   schemas through the existing schema derivation.
6. `docs/contract.md`: a short section *Each write is read back*, and
   each write operation's *Answers* names `after_write`.

## Acceptance criteria

- [ ] A `patch` that renames a value another file refers to answers not
  ok, its `after_write.new_errors` naming the other file's error; the
  file stays patched, and applying its `inverse` gives an answer with
  that error under `fixed`.
- [ ] A write that changes nothing the game checks answers ok with an
  empty `after_write`.
- [ ] `--no-check` answers `after_write: null` and runs no check (a test
  game's check counts its calls).
- [ ] `import`, `add`, `sfx` and `autobalance --apply` each have a test
  whose write brings one new error.
- [ ] The MCP tools' schemas list `after_write`; `shuyi schema patch.output`
  shows it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `after_write` over problem lists in different orders, with
  repeats.
- Integration: each write operation on a test game whose validator
  checks a cross-reference.

## Completion notes

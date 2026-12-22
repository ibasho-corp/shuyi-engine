---
id: "4012"
title: "One workflow leak checker: the template test calls check_leaks, and shuyi check-leaks gains the test copy's stricter rules"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4012 — One workflow leak checker for the template test and `shuyi check-leaks`

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

There are two checkers of a game's workflows for leaks of the private
files, and they disagree:

- **The shipped one**, `crates/cli/src/check_leaks.rs` (3499, #712):
  `has_the_private_files` (:400), `check_workflow` (:466) and
  `workflows` (:532). It knows `save-if` (:33, :431).
- **A test-only copy** in `crates/cli/src/contract/new/tests.rs:1383-1876`,
  about 490 lines: a `Workflow` parser (:1402), `has_the_private_files`
  (:1467), `bare` (:1474), `passes_the_key` (:1484),
  `private_files_leaks` (:1509), `uploads_sealed` (:1561) and
  `step_leak` (:1579), with fixtures and a rule self-test from :1709.
  It has rules the shipped one lacks: a `pull_request_target` or
  `workflow_run` trigger, the key passed to a reusable workflow that
  can't read it, and an upload of sealed files after the seal step.

So the template test catches leaks that a game's own `shuyi check-leaks`
misses. That is the bug. The fix also deletes the test copy.

3499 added the cache and upload rules to the shipped checker but left
the template test on its own copy, so the two drifted.

## Nick input

None.

## Scope

**In:**
- The test copy's extra rules move into `check_leaks.rs`, each with a
  unit test moved from the self-test at `new/tests.rs:1763`.
- The template test lays out each generated game's workflows and calls
  `check_leaks::workflows`.
- `new/tests.rs:1383-1631` and `:1700-1876` are deleted.
- `skills/shuyi-private-files/` and the book say the new rules.
- **Behaviour:** `shuyi-cli`: `shuyi check-leaks` now refuses a workflow
  with the private files on a `pull_request_target` or `workflow_run`
  trigger, one that passes the key to a reusable workflow that can't
  read it, and one that uploads sealed files after the seal step (a
  `Behaviour:` line in the completion notes).

- **Either order with 4052:** if 4052 is done, carry its rules (language packs, `private_assets.leaks.text`, the byte-equal check) into the one checker and its template test; if not, nothing to do (4052 adds them to the one checker when it lands).

**Out (do not do):**
- The log text of check-leaks: 3784.
- `check_workflow`'s signature: it stays, so no `Breaking:` line.

### Before and after

Before: `new/tests.rs` parses each template's workflows with its own
`Workflow` and runs its own seven rule fns (about 490 lines).

After: `new/tests.rs` writes the generated game to a scratch folder and
asserts `check_leaks::workflows(&root, &rules)` is empty (about 30
lines). About 350 test lines go net, after the rules move.

## Implementation steps

1. Move each extra rule into `check_leaks.rs` with its unit test, one
   rule per commit.
2. Point the template test at `check_leaks::workflows`.
3. Delete the copy (`new/tests.rs:1383-1631`, `:1700-1876`).
4. Update `skills/shuyi-private-files/SKILL.md` and the book's page on
   private files.

## Acceptance criteria

- [ ] `shuyi check-leaks` refuses each of the three cases above on a
      fixture workflow (a unit test per rule).
- [ ] Guard (AGENTS.md rule 14): the template test runs the shipped
      checker over every template's generated game, so a rule exists in
      one place only; `check_leaks/tests.rs` keeps one case per rule.
- [ ] `grep -n "fn passes_the_key\|fn uploads_sealed\|fn step_leak"
      crates/cli/src/contract/new/tests.rs` finds nothing.
- [ ] The completion notes have the `Behaviour:` line and a `Guard:`
      line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each moved rule, refusing and accepting.
- Integration: the template test over every template, passing.

## Completion notes

*(Filled in by the session that completes the ticket.)*

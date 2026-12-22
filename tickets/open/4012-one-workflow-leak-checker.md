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
  `has_the_private_files` (:597), `leak` (:609), `check_workflow` (:663)
  and `workflows` (:729). It knows `save-if` (:43, :628).
- **A test-only copy** in `crates/cli/src/contract/new/tests.rs`, about lines
  1390–1882: a `Workflow` parser (:1411), `has_the_private_files`
  (:1476), `bare` (:1483), `passes_the_key` (:1493),
  `private_files_leaks` (:1518), `uploads_sealed` (:1570) and
  `step_leak` (:1588), with fixtures from :1716 and a rule self-test from
  :1772. The template test itself is at :1642.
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
  unit test moved from the self-test in `new/tests.rs`.
- The template test lays out each generated game's workflows and calls
  `check_leaks::workflows`.
- In `new/tests.rs`, `Workflow` and the six functions above, their
  fixtures and the self-test are deleted, found by name.
- `skills/shuyi-private-files/` and the book say the new rules.
- **Behaviour:** `shuyi-cli`: `shuyi check-leaks` now refuses a workflow
  with the private files on a `pull_request_target` or `workflow_run`
  trigger, one that passes the key to a reusable workflow that can't
  read it, and one that uploads sealed files after the seal step (a
  `Behaviour:` line in the completion notes).

- **From 4052 (done):** both sides have its rules (language packs,
  `private_assets.leaks.text`, the byte-equal check). Carry each into the
  one checker and its template test.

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
3. Delete the copy, by the names above.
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

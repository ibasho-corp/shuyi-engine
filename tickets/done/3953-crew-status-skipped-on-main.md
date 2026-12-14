---
id: "3953"
title: "CI's `crew-status` runs after `ci-result` on `main` instead of being skipped, and check-workflows refuses a job after a job that runs past skips whose `if:` calls no status function"
type: bug
milestone: "Engine: studio"
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-13
---

# 3953 — CI's `crew-status` runs after `ci-result` on `main` instead of being skipped, and check-workflows refuses a job after a job that runs past skips whose `if:` calls no status function

## Context

Ticket 3772 (`tickets/done/3772-the-engine-pins-shuyi-crew.md`, PR
#917) added `ci.yml`'s `crew-status` job: once CI passes on `main`, it
sets the commit status `shuyi-engine` on the Shuyi Crew commit
`shuyi-crew.rev` pins, with `CREW_STATUS_TOKEN` from the `crew-status`
environment. Its condition is

```yaml
needs: ci-result
if: github.event_name == 'push' && github.ref == 'refs/heads/main'
```

An `if:` that calls no status function (`always()`, `success()`,
`failure()`, `cancelled()`) gets GitHub's implicit `success()`, which is
false once any job before it, however far back in the `needs` chain, was
skipped or failed. `ci-result` runs `if: always()` over jobs that skip by
design on most pushes (`api`, `api-label`, `sound-parity`, `playtest`,
…), so `crew-status` is skipped on nearly every push to `main`, with no
failure to show it.

Evidence: CI run 49167242215 on `main` (head `1255d123`) concluded
`success`, with `ci-result` and `crew` successful, 7 jobs skipped and
`crew-status` **skipped**. Shuyi Crew's pinned commit
`92715055081244bd90110a63fd83cf6d541f0b01` has no `shuyi-engine` status.
The environment and its secret are set up (checked read-only): it is
not a setup problem.

**The class.** A job whose direct need runs past skipped or failed jobs
(its `if:` calls `always()`, `cancelled()` or `failure()`, as a gather
job like `ci-result` does) has ancestors that skip by design. A job
after it with an implicit or explicit `success()` is then skipped
silently. A job after an ordinary skippable job is not this class: its
skip follows its need's, which is what the default means. No earlier
ticket fixed this (`tickets/done` searched for `always()`, `success()`
and *skipped*; `git log --grep=skipped`).

## Nick input

`None.`

## Scope

**In:**
- `crew-status`'s `if:` becomes `always() && needs.ci-result.result ==
  'success' && github.event_name == 'push' && github.ref ==
  'refs/heads/main'`.
- Every other member of the class in `.github/workflows/` and the
  templates' workflows, found by the new rule, fixed the same way.
- A fourth rule in `cargo xtask check-workflows`
  (`crates/xtask/src/workflows.rs`, ADR-0207's guard) that fails it.
- After the merge, read-only: a CI run on `main` that is not cancelled
  shows `crew-status` succeeded, and Shuyi Crew's pinned commit lists a
  `shuyi-engine` status with state `success`; reported on the PR.
- The module doc's numbered list, the command's usage text
  (`crates/xtask/src/usage.txt`, since 3787) and the `run-gates` skill's
  `check-workflows` line name the rule.

**Out (do not do):**
- The `crew-status` environment and `CREW_STATUS_TOKEN`: set up, and
  not touched.
- Ticket 3508's timeout rule for `check-workflows`: its own ticket; the
  two rules sit side by side in the module's list, and whichever lands
  second takes the next number.
- A job after an ordinary skippable job (`bench` after `export-web`):
  not the class (*Context*).
- An ADR: ADR-0207 is the caches' and stays as it is; the rule is
  written where the command's other rules are (the module doc, the
  usage text, the skill).

## Implementation steps

1. In `ci.yml`, set `crew-status`'s `if:` as *Scope* says, with a
   comment saying why `always()` is there.
2. In `workflows.rs`, add rule 4: for each job, for each id in its
   `needs:` (a string or a list), when that job's `if:` calls
   `always()`, `cancelled()` or `failure()`, the job's own `if:` must
   call one of those three too. No `if:` at all fails as an implicit
   `success()`; an explicit `success()` fails too, as it is the same
   condition. Calls are found outside single-quoted strings, as whole
   names (`always()`, not `notalways()`), inside or outside `${{ }}`.
   The error names the file, the job and the need, and says the fix
   (`always() && needs.<need>.result == 'success' && …`). It reads
   direct needs only: a job that passes calls one of the three itself,
   so a job after it is held by the same rule, down the chain. A need's
   `if:` that names `always()` only inside a quoted string calls
   nothing, and `!cancelled()` calls `cancelled()`.
3. Run `cargo xtask check-workflows` on the repository and fix each job
   it names (step 1's included).
4. Update the module doc, the usage text and the skill's line.

## Acceptance criteria

- [x] `crew-status`'s `if:` calls `always()` and requires
      `needs.ci-result.result == 'success'`, a push and `main`.
- [x] `cargo xtask check-workflows` fails `main`'s `ci.yml` naming
      `crew-status` and `ci-result`, and passes the fixed one.
- [x] A job needing a job whose `if:` calls `always()`, `!cancelled()`
      or `failure()` fails when its own `if:` is missing, calls no
      status function, calls only `success()`, or names `always()` only
      inside a quoted string; it passes with `always()`, `!cancelled()`
      or `failure()`. A job needing an ordinary skippable job passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, in `workflows.rs`' tests: each case of the third criterion, and
  a `needs:` written as a string and as a list.
- `the_repository_own_workflows_pass` holds the repository to it.

## Completion notes

- **The fix.** `ci.yml`'s `crew-status` runs on `if: always() &&
  needs.ci-result.result == 'success' && github.event_name == 'push' &&
  github.ref == 'refs/heads/main'`, with a comment saying why
  `always()` is there.
- **The guard.** `check-workflows` has a fourth rule
  (`check_needs` in `crates/xtask/src/workflows.rs`): a job that needs a
  job whose `if:` calls `always()`, `cancelled()` or `failure()` fails
  unless its own `if:` calls one of the three. It reads direct needs
  only; a job that passes then holds the next one down the chain to the
  same rule. On `main`'s `ci.yml` it fails naming `crew-status` and
  `ci-result`; on the fixed one it passes. It found no other member in
  the repository's or the templates' workflows (`binaries.yml`'s
  `!cancelled()` job, `calibrate.yml`'s, `codeql.yml`'s and
  `mutants.yml`'s `always()` jobs have no job after them). Four unit
  tests cover the criterion's cases, with `needs:` as a string and as a
  list; `the_repository_own_workflows_pass` holds the repository.
- **Deviation from the brief:** an `if:` that only reads
  `needs.<job>.result` is not accepted as a status call. GitHub still
  adds `success()` to it, so it would be skipped the same way; the
  tests hold that case as a failure.
- No ADR: ADR-0207 is the caches' and stays as it is; the rule is
  written in the module doc's list, the command's usage text and the
  `run-gates` skill's `check-workflows` line, as 3928 did for
  `check-pins`.
- The cold read raised 13 lines (6 facts, 5 technical, 1 process, 1
  look line saying there was none), no product question; the three
  that held (direct needs only, the order beside 3508, the post-merge
  check out of the boxes) are in the text.
- The check after the merge (a run on `main` with `crew-status`
  succeeded, and a `shuyi-engine` status on Shuyi Crew's pinned commit)
  is read-only and reported on the PR.
- Coordinated: 3787 (#928 moved the usage texts from `main.rs` to
  `crates/xtask/src/usage.txt` and landed first; this ticket's sentence
  went into its `check-workflows` block after the merge of `main`).
- Coordinated: 3952 (#930 changes other lines of `ci.yml`; the second
  to land merges `main` and keeps both).

Guard: `check-workflows` rule 4 (`check_needs`, `crates/xtask/src/workflows.rs`) fails any workflow job after a job that runs past skips whose `if:` calls no `always()`, `cancelled()` or `failure()`; `the_repository_own_workflows_pass` runs it over every workflow
Follow-ups: none
Book: none, CI's own workflows and an xtask check, nothing a game's book reads
Skills: none, no schema, template, format or problem code changed; the templates' workflows already pass the rule

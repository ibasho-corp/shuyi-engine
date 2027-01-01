---
id: "4747"
title: "A push of docs keeps the failed mutants, fuzz and CodeQL checks of the run it reuses"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4747 — A push of docs keeps the failed mutants, fuzz and CodeQL checks of the run it reuses

## Context

A push that changes only docs reuses the pull request's earlier CI run
(3991, [ADR-0226](../../docs/adr/0226-a-docs-push-reuses-the-last-runs-code-jobs.md)).
Its `reuse` job fails on each job of `JOBS` that failed there, and
`check-workflows` rule 5 (`crates/xtask/src/workflows/reuse.rs`) holds
`JOBS` to the jobs that `ci-result` needs. `mutants`, `fuzz` and
`codeql` are outside `ci-result` on purpose (`ci.yml`, the comment over
`fuzz`), and skip on a reuse too: nothing reads their result.

Seen on 2026-12-30 in the pull request of 4163 (#1225). Run 52783663666
missed four mutants (shards 2 and 3 failed) and failed on a line of the
ticket. The push that fixed the line changed one ticket, so run 52785008509
reused the first: its shards were skipped, `mutants / mutants (diff)`
passed, and GitHub showed every check green, with the four mutants alive.
Only reading why 44 checks were skipped found them.

3991's guard didn't cover it: rule 5 reads only the result job's needs.

## Nick input

None.

## Scope

**In:**
- On a reuse, `mutants (diff)`, `fuzz` and `codeql-result` say what they
  said in the reused run, each on its own check. `ci-result` still needs
  none of them.
- Rule 5 also holds each called workflow of `ci.yml` that skips on a reuse:
  one whose result no job reads fails `check-workflows`.

**Out (do not do):**
- Making mutants, fuzz or CodeQL a required check.
- Taking results job by job (4705).
- Which runs are reused (4260, 4264).

## Implementation steps

1. `mutants.yml`, `fuzz.yml` and `codeql.yml` take a `reuse` input (the
   run's id, empty by default), which `ci.yml` gives from
   `needs.changes.outputs.reuse`.
2. When it isn't empty, the workflow's result job runs
   `scripts/ci-reuse.sh wait` with `JOBS` its own name in `ci.yml`
   (`mutants`): the script takes a job's top-level name already. `fuzz`
   has no result job: give it one step or job that does this on a reuse
   alone. Each needs `actions: read`.
3. Rule 5 finds the jobs of `ci.yml` that call a workflow with an input that
   is 'false' on a reuse, and fails one that isn't given `reuse`, or whose
   workflow has no such wait.
4. A line in `changes.yml`'s header, and an ADR amending ADR-0226 §2.

## Acceptance criteria

- [ ] With a reused run whose `mutants / mutants (diff, shard 2)` failed, `mutants (diff)` fails and names it; with one that passed, it passes. The same for `fuzz` and `codeql`.
- [ ] `check-workflows` fails when `ci.yml` calls a workflow that skips on a reuse and reads no result of it.
- [ ] `ci-result` needs the same jobs as before.
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: `crates/xtask/src/ci_reuse.rs`, `wait` with `JOBS=mutants` over a run with a failed shard; `workflows/reuse.rs`, a called workflow with and without its wait.

## Completion notes

*(Filled in by the session that completes the ticket.)*

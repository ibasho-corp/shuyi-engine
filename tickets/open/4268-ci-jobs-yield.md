---
id: "4268"
title: "`cargo xtask ci-jobs --yield` says what each CI job caught that no other did, and CodeQL's Rust analysis is judged by it first"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4268 — `cargo xtask ci-jobs --yield` says what each CI job caught that no other did

## Context

From the audit of 2026-12-22. `tools/ci-jobs.ron` (3593, ADR-0188) holds
what each CI job costs and nothing about what it finds. So jobs are only
ever added, and no one can say which of them earn their time on a pull
request.

The one count on record is 2054's, over PRs #254 to #313: fmt, clippy,
docs, deny, machete, layers, modules, no-std, wasm, tutorial, templates
and zizmor never failed. It is old, and it also names real catches in the
slow jobs (#279 failed on the skill examples).

Two places where the answer matters:

- **Eight jobs ask nearly one question**, does a game built on this
  checkout still build and pass: `skills`, `eval`, `web-tutorial`,
  `templates`, `tutorial-tries`, `tutorial`, `perspectives` and
  `exercises`. Their longest times over the audit's four runs add up to
  142 minutes; a run averages 388. 4201 can't skip them for a change to
  an engine crate, as each builds a game.
- **CodeQL's Rust analysis** (`codeql / analyze (rust)`, 13.5 minutes at
  most) runs on each code pull request, and again on the push to `main`
  minutes later. `codeql-result` is no required check. The only CodeQL
  finding a ticket records is about a workflow, not Rust (2064, on #382).
  Whether a Rust alert ever helped before a merge is not known: the
  audit couldn't read the alerts.

`main` needs no green day to day (`D-2026-11-28.47`), so a job that finds
nothing alone may run there only. That is a decision to take from
numbers, and this ticket makes the numbers.

## Nick input

None.

## Scope

**In:**
- `cargo xtask ci-jobs --yield [--runs N]`: a table with a row for each
  job of `ci.yml`: the runs it ran in, its real failures, the failures
  where no other job failed (**alone**), its median minutes, and the
  minutes spent for each failure caught alone.
- Its table over the last 300 pull request runs, in the notes and in the
  new ADR.
- **CodeQL's Rust leg, decided:** the alerts' history is read, and the
  leg stays on pull requests or moves to `main` and the weekly run.

**Out (do not do):**
- Moving, sampling or removing any other job. When the table supports
  one, write a ticket with its rows (`write-ticket`). It counts what 4201
  and 3553 already save, and what a release needs (`D-2026-11-28.48`).
- The workflows' own analysis (`analyze (actions)`, 0.7 minutes): it
  stays on pull requests.
- Selecting jobs by a diff's crates: 4201. The run's budget: 3508.

**Estimated size:** about 420 lines (code 170, tests 170, docs 80).

## Implementation steps

1. **Read the runs.** `ci_jobs.rs`'s `measure` already lists the runs and
   reads each one's jobs with `gh`, retried. Its query takes one page of
   100 runs: read more pages for `--yield`. Read each run's first attempt
   (`actions/runs/<id>/attempts/1/jobs`) with each job's name, conclusion
   and head branch. No log is downloaded.
2. **What is a real failure.** `key_of` maps a leg to its job. Drop the
   result jobs and those that read others (`gates.rs`'s `NOT_GATES`,
   `mutants (diff)`, `codeql-result`), a job skipped or cancelled, and a
   failure that passed on a re-run of the same run, or whose job
   `tools/flaky.ron` names for that run. Consecutive runs of one branch
   that fail the same job are one catch: five pushes with one break are
   not five.
3. **Print the table**, the costliest catch first, as Markdown. `--yield`
   writes no file, so the ledger stays what `--measure` writes.
4. **The alerts:** `gh api
   "repos/ibasho-corp/shuyi-engine/code-scanning/alerts?tool_name=CodeQL&state=all&per_page=100"
   --paginate`. For each Rust one: when it was opened, on which ref, and
   whether a pull request fixed it before its merge.
5. **Decide the leg.** When no Rust alert was fixed inside the pull
   request that raised it, `codeql.yml`'s matrix is `["actions"]` on a
   pull request and `["rust", "actions"]` otherwise, picked with
   `fromJSON` as `ci.yml`'s `test` matrix is. The ADR says who reads an
   alert raised on `main`, and `dependency-upkeep` step 6, which reads
   them on the pull request today, says it too. When one was, the leg
   stays and the notes give the alerts.
6. The ADR (`write-adr`): how a job's yield is counted, and the CodeQL
   decision, amending ADR-0037 §4 if the leg moves. The `ci-jobs` lines of
   `main.rs`'s usage and `ci_jobs.rs`'s header.

## Acceptance criteria

- [ ] Fixture tests: one job failing alone; two failing together (alone
      for neither); a failure that passed on a re-run; one break over
      three pushes of a branch (one catch); a cancelled leg; a result job
      that only repeats another's failure.
- [ ] The notes hold the table over 300 runs, or as many as the API still
      gives, with its dates.
- [ ] The notes say how many Rust alerts there were and what step 5
      decided. If the leg moved, a pull request's run shows no
      `analyze (rust)` and `main`'s run shows one.
- [ ] Each job with no failure caught alone has a line in the notes:
      `ticket NNNN`, or why it stays.
- [ ] `cargo xtask ci-jobs --check` passes, and zizmor if a workflow
      changed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the counting over fixtures, through the `gh` function `ci_jobs.rs`
  already takes as an argument.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

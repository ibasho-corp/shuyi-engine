---
id: "4705"
title: "CI reuses an earlier run job by job: a merge whose tree its pull request tested, and a push that changes only tests"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["4260", "4201"]
nick_input: none
completed:
---

# 4705 — CI reuses an earlier run job by job

## Context

From the audit of 2026-12-22. CI's reuse (3991, ADR-0226) is all or
nothing: a run takes every code job from an earlier run, or none. Two
common cases sit between.

**A merge whose tree was already tested.** A pull request's run tests
GitHub's merge of its head with `main`'s tip. When `main` has not moved
since, the squash commit has the same tree, and `main` builds and tests
it all again. Two auditors counted it from commit and run times, not
from tree ids: 20 of the last 48 merges, and 43 of 131 in 7.4 days. A
merge's run takes about 370 job-minutes. Of the first 20, 18 had a
finished run on `main`: 15 green, and 3 red, all three only on `test
(macos-latest)`, the leg a pull request usually skips (4202). So the
repeated jobs found nothing and the skipped leg found everything.

**A push that changes only a crate's tests.** One `.rs` file ends
`decide`'s walk (`scripts/ci-reuse.sh:114`), so a test added to kill a
mutant starts the web builds, exports, templates, skill examples and
evals again. None of them can see it: `gates.rs` says so already
(`test_only` and `builds_a_game`, lines 293 and 309) and skips them
locally. The audit found 5 such pushes in 40 pull requests.

Both need the same thing: a reuse that names the jobs it takes. 4201
gives it, as its `jobs` output says for each code job whether it runs.
4201 also makes this ticket's rule necessary: a job the pull request
skipped has no result to take, so `main` must run it.

**The gain is uncertain.** It is runner minutes, not a shorter wait. And
4201 makes a pull request's run smaller, so a merge has less to take
from it. Step 1 measures again, and may close the ticket.

## Nick input

None.

## Scope

**In:**
- A count, first (step 1), with a rule that closes the ticket.
- `decide` answers a run id **and** the jobs taken from it. The `jobs`
  output is 4201's selection less those jobs, and the `reuse` job's
  `JOBS` is that list, computed instead of written out.
- **The merge case**, on a push to `main`: the run that tested the same
  tree. A job is taken only when every leg `main` would start ran there
  and passed.
- **The tests-only case**, on a pull request: the change since the
  earlier run is only docs and paths under `crates/` (not
  `crates/xtask/`) that `gates::test_only` accepts. The jobs that compile
  or run the crates' tests run again; the rest are taken.
- An ADR amending ADR-0226, and the one 4260 wrote.
- **Either order with 4264** (a clean merge of `main` into the pull request
  reuses its last run): if 4264 is done, the tests-only case compares with
  the earlier head merged with that `main`, as 4264 does, and takes jobs
  across a merge from a green run alone; if not, nothing to do (4264
  changes the comparison).

**Out (do not do):**
- A cache of results by tree hash: ADR-0226 rejected it for the cache's
  size. This stores one small artifact for each run.
- Tests under `examples/` and `templates/`: `shuyi-cli`'s build embeds
  the first (`crates/cli/build.rs`), and a new game is made from the
  second.
- Reusing across a change of any other source: it needs 4201's closure
  between two commits, and its own numbers.

**Estimated size:** about 800 lines (code 330, tests 330, docs 140).

**Split:** past 900 lines, split off the tests-only case (step 5) into a
new ticket.

## Implementation steps

1. **Count again**, with a script over the jobs API, 4201 and 4260 being
   done: for the last 100 merges, how many have a green pull request run
   on the same tree, and how many job-minutes of `main`'s run each would
   take. For the last 40 pull requests, the pushes that changed only
   crates' tests, and theirs. Put the table in the notes. When the two
   together save under 60 job-minutes for each merge on average, close
   the ticket with the table.
2. **Record the tree.** On a pull request, `changes.yml`'s `detect`
   uploads an artifact `tree-<git rev-parse HEAD^{tree}>` holding the
   run's id, kept 7 days.
3. **Find it.** On a push that no docs-only reuse serves (4260), `decide`
   reads `actions/artifacts?name=tree-<HEAD's tree>`. It accepts one
   only from a run of `ci.yml`, on `pull_request`, that finished, whose
   head repository is this one (a fork could write the name), and that
   reused no run itself. Nothing else is compared: the tree holds the
   workflows too.
4. **Take the jobs that passed there.** Always run on `main`: the macOS
   legs of `test` and `export`, the sound gates' `ports` (`ci.yml:1044`),
   `coverage` (SonarCloud's analysis of `main`), `codeql`, and each job
   that never skips on a reuse. A push that changes `Cargo.lock` or a
   manifest runs everything, as only `main` saves caches (ADR-0207).
   `test`'s matrix gains the list with the macOS leg alone.
5. **The tests-only case.** `ci_classify` gets a class `tests`, and a
   test in `ci_reuse.rs` holds it equal to `test_only` over `git
   ls-files`. A row of `tools/ci-jobs.ron` says `tests: true` for a job
   that compiles or runs the crates' tests: at first `lint`, `clippy`,
   `test`, `no-std`, `determinism`, `modules`, `render`, `coverage`,
   `mutants` and `codeql`. Check each other job's steps before leaving
   it out.
6. **The rule.** `check-workflows` rule 5 holds the ledger's rows in
   place of the written `JOBS` list.
7. The ADR. It says why `D-2026-11-28.48` still holds: a release commit
   changes a manifest, and `game-green` refuses a reusing run (4260).

## Acceptance criteria

- [ ] Step 1's table is in the notes, with the decision it gave.
- [ ] Fixture tests of the merge case: the same tree; another tree; a job
      skipped in the pull request's run; a job that failed there; a
      changed `Cargo.lock`; a fork's run; a run that reused another.
- [ ] Guard: a job the pull request's run skipped is always in the push's
      `jobs` output (a test over every row of the ledger).
- [ ] Guard: the shell's `tests` class equals `test_only` over the
      tracked files.
- [ ] The first ten merges that reuse: the tree ids equal, and
      job-minutes before and after, in the notes or a comment on the PR.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: `ci_reuse.rs`'s fixtures above, `ci_jobs.rs`'s rows, rule 5.
- Integration: one tests-only push on the pull request itself.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

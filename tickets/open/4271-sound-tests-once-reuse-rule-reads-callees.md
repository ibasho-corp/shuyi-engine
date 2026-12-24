---
id: "4271"
title: "CI runs xtask's sound tests and the sound budget's check once, against the branch's own base, and the reuse rule reads the workflows a job calls"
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

# 4271 — The sound tests run once, and the reuse rule reads called workflows

## Context

From the audit of 2026-12-22. Three faults in how CI checks the sound
gate's own code. Each was confirmed in the code.

**The reuse rule doesn't look inside a called workflow.** Rule 5 of
`check-workflows` (`crates/xtask/src/workflows/reuse.rs`,
[ADR-0243](../../docs/adr/0243-a-code-jobs-inputs-include-what-its-tests-read.md))
holds each job that skips when a docs-only push reuses an earlier run. Such
a job may not run xtask's tests, and each `cargo xtask` command it runs is
classed in `COMMANDS`. Both checks return early for a job with no `steps`
(`xtask_command_errors`, line 229, and `runs_xtask_tests`, line 382). So
the six reused jobs of `ci.yml` that call a workflow are never read:
`export`, `export-web`, `export-linux`, `sound-parity`, `playtest` and
`compile-times`. Two break the rule while the check is green:

- `sound-parity.yml:68` runs `cargo test -p xtask --locked sound_parity`,
  and `XTASK_ALLOWED` is empty;
- `sound-parity.yml` runs `sound-parity corpus`, `gate`, `port-ready` and
  `perf`, and `compile-times.yml:61` runs `compile-times`. None is in
  `COMMANDS`, where an unclassed command should fail.

No stale result comes of it today: the one sound test that reads tickets
skips itself there, as that checkout has no parent commit. 4236 and 4239
(done) wrote the rule for a job's own steps, so called workflows went round
it.

**The same tests run twice.** `xtask-tests` runs all of xtask's tests on
Linux on every push. The step at `sound-parity.yml:67` runs the sound ones
again in the run's longest job. It took 2.4 minutes in the one run
measured (51211440969). Later steps then build some of what it built, so
expect 1 to 2 minutes.

**The budget's check runs twice, and once against the wrong base.** A limit
of `tools/sound-parity/budget.ron` loosens only with a higher `version` and
a `raises` entry (3364). In `xtask-tests` this is checked by the test
`the_real_budget_passes_against_its_parent`
(`crates/xtask/src/sound_parity/budget/tests.rs:402`) and again by the step
`cargo xtask sound-parity budget --base HEAD^1` (`ci.yml:2220`), which
builds the full xtask for it: up to 1.6 minutes. On a pull request's merge
commit both compare with the same commit.

On a branch the test compares with `HEAD^`, the branch's own last commit.
Example: commit 1 loosens one limit with its entry and moves `version` from
3 to 4. Commit 2 loosens another with its entry and leaves 4, which is
right against `main`. `cargo test -p xtask` then fails with "`version`
stays 4 (the base's is 4): raise it".

## Nick input

None.

## Scope

**In:**
- **Rule 5 follows `uses: ./…`.** For each job that skips on a reuse, the
  called workflow's jobs are read too, to the depth `macos.rs` uses
  (`DEPTH`). An error names the caller, the file and the job. The five
  commands above are classed in `COMMANDS`, each after reading what it
  opens.
- **The step *The gates' own tests* goes** from `sound-parity.yml`.
- **The budget's test uses the branch's base:** the merge base with
  `origin/main` when that ref is there and the merge base isn't `HEAD`
  itself, else `HEAD^`. So a branch of several commits is judged as CI
  judges it, a push to `main` is judged against its parent, and a pull
  request's shallow checkout, which has no `origin/main`, uses the merge
  commit's first parent, the base.
- **The step *Check the sound budget's raises* goes** from `ci.yml`: the
  test in the job before it makes the same comparison. The local fast gate
  `sound budget` (`gates.rs:427`) stays: it runs in a second.
- `ci.yml`'s and `gates.rs`' comments on that step, and ADR-0243's §3,
  which says what the guard reads.

**Out (do not do):**
- The gate's shape and its timing limits: 4222.
- Checking the arguments of the calls to xtask: 3971.
- What the rule asks of a job's own steps.

**From 4222 (done):** the step to delete is in `sound-parity-core`, *The gates' own tests,
and the judge*, which builds the judge beside the tests: the judge's build stays. Of the
five commands, `corpus`, `gate`, `port-ready` and `perf` run as a built program there and
`recordings` and `cells` are new.

**Estimated size:** about 330 lines (code 130, tests 170, docs 30).

## Implementation steps

1. `reuse.rs`: `check_called(root)`, run beside `macos::check(root)` in
   `workflows::run`, over a `check_text(display, text, load)` that takes
   `macos::Load`, so tests pass a map. It reads `ci.yml`, and for each job
   that `skips_on_reuse` and has a local `uses:`, runs
   `xtask_command_errors` and `runs_xtask_tests` on the called file's jobs.
2. See it fail on the repository, naming the step and the five commands.
3. Class the commands. Delete the step in `sound-parity.yml`. If one of
   the commands reads a docs path, say so and keep the rule's answer.
4. `budget/tests.rs`: a small `fn base_rev(root) -> Option<String>` for the
   three cases, and the test renamed for what it does.
5. Delete the `ci.yml` step. Before that, check on the PR's own run that
   the test ran on Linux and didn't print `skipped`. A test over `ci.yml`
   holds the `xtask-tests` checkout to a `fetch-depth` other than 1, so the
   comparison can't be skipped silently there.
6. Search xtask's tests for another comparison of the real repository with
   `HEAD^`. The audit found none.

## Acceptance criteria

- [ ] **Guard:** a fixture of a reused job whose called workflow runs `cargo test -p xtask` fails, and so does one whose called workflow runs a command that isn't classed. A callee of a callee is read too.
- [ ] `check-workflows` passes on the repository, with nothing added to `XTASK_ALLOWED`.
- [ ] **Guard:** a scratch repository of three commits (`main`; one limit loosened at `version` 4; a second loosened at 4) passes against the branch's base. With the second entry missing, it fails.
- [ ] A limit loosened with no entry fails `xtask-tests` (tried once on the PR, the run linked in the notes, then taken back).
- [ ] The notes give the minutes of the sound job and of `xtask-tests (ubuntu-latest)` before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the fixtures of the first box, with a loader over a map, and the
  existing test that each classed command is a real one.
- Integration: the scratch repository, with the tests' `FULL` budget and a
  ticket file for each raise.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*

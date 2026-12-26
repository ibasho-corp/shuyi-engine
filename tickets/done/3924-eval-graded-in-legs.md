---
id: "3924"
title: "The eval grades its references in parallel legs, and a plain template is graded only on the checks that prove it fails"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3924 — The eval grades its references in parallel legs, and a plain template is graded only on the checks that prove it fails

## Context

CI's `eval` job (`.github/workflows/ci.yml`, `eval:`, ticket 3421) is now
its second-longest. `tools/ci-jobs.ron` measured it at 1,155 s (the
median of 20 runs, 2026-12-01). On PR #860 (CI run 48717782882,
2026-12-11) it took 31.2 minutes. Its log
(`gh api repos/ibasho-corp/shuyi-engine/actions/jobs/149756540475/logs`)
says where the time goes:

| Step | From | To | Minutes |
| --- | --- | --- | --- |
| Grade every reference: `box-pushing` (`site/tutorial/10-ship`) | 05:08:32 | 05:17:39 | 9.1 |
| … `snake` (`examples/snake`) | 05:17:59 | 05:22:31 | 4.5 |
| … `tic-tac-toe` | 05:22:31 | 05:28:03 | 5.5 |
| Box-pushing's plain template fails its scenes | 05:28:03 | 05:32:14 | 4.2 |
| Tic-tac-toe's plain template … | 05:32:14 | 05:32:53 | 0.6 |
| Snake's plain template … | 05:32:53 | 05:33:15 | 0.4 |

Before the first task, 05:05:03–05:08:32 went to listing the tasks and
making the games (`skills::make_game`).

- **The references are graded one after another.**
  `eval/reference.rs`' `command` maps `one` over the picked tasks in
  order. Each task is a game of its own folder, and its checks
  (`Gates 2: cargo clippy` 27–63 s, `Gates 3: cargo test` 74–150 s,
  `Web` 42–62 s, `Export linux` 53–130 s, `Responds` and `Replay` up to
  69 s each) build it again. They share one `CARGO_TARGET_DIR`, so they
  can't run at once within one job either: cargo locks the folder.
- **A plain template is graded on every check, but CI reads two kinds.**
  Each "… plain template fails its scenes" step runs
  `eval-reference <task> --template-only` (all the checks: the gates,
  `Web`, `Export linux` …), then reads only the `Check` row (it must
  pass) and the `Scene` rows (each must fail) with `jq`. Box-pushing's
  template took 4.2 minutes for those rows, which take under a second
  themselves. The other checks of a plain template are the `templates`
  job's to run.
- **It built cold.** Its rust-cache step logged "No cache found": 3923
  is why.

The task list grows: the log already lists `platformer` as waiting for
its ticket, and every new reference adds its minutes to the one job.

## Nick input

None.

## Scope

**In:**
- **`--shard <i>/<n>`** on `cargo xtask eval-reference --all`: the
  tasks that have a reference and wait for nothing, sorted by id, are
  dealt round-robin (the `k`th task, from 0, goes to share `k mod n +
  1`), and this run grades the `i`th share. A share with no task passes
  and says so. Without `--shard`, `--all` grades every task, as today.
  `--shard` with a task id, or without `--all`, is refused, and so is
  `--with-template` with `--template-only`.
- **`--with-template`** on `eval-reference`: after grading each task's
  reference, grade its plain template on the `Check` check and the
  `Scene` checks only, write it to `<dir>/<id>.json` under
  `--template-out <dir>` (default `eval-template`, the folder CI's
  steps write today), and fail unless `Check` passed and every `Scene` failed,
  and there is at least one `Scene`: the three `jq` lines of today's
  steps, in Rust, under a test. The plain-template grade's exit code is
  not the run's; the expectation is: `FAILED` when it doesn't hold, with
  a line naming the row, `UNGRADED` when the template can't be graded,
  and the task's code is the worst of its reference's and its
  template's. `--template-out` is relative to the root, as `--out` is.
- **A filter of the planned checks**: `grade::grade` takes which checks
  to run, so the template grade plans only `Check` and the `Scene`
  checks and never builds the gates, `Web` or `Export`. `--template-only`
  alone keeps grading every check, as today, for a person who wants the
  whole picture.
- **The job:** `eval` becomes a matrix of 3 legs (`shard: [1, 2, 3]`,
  `fail-fast: false`, so a failing leg leaves the others to grade and
  report, as `--all` grades every task today before it fails),
  each running `cargo xtask eval-reference --all --shard ${{ matrix.shard }}/3
  --with-template --out eval-results`, its rust-cache key `eval-${{ matrix.shard }}`
  (the legs build different games), and its artifact
  `eval-results-${{ matrix.shard }}`. The three template steps go. The
  summary step stays, per leg. A new task joins a leg with no list to
  keep. The job keeps its name `eval`, so `ci-result`'s `needs`, the
  `eval` gate (`gates.rs:537`) and `tools/ci-jobs.ron`'s row (its longest
  leg) hold.
- The flags are described where `eval-reference`'s options are today:
  `eval/reference.rs`' header comment, `crates/xtask/src/main.rs`' module
  list (line 39) and usage text (line 383), and `evals/README.md`
  (line 70). `tools/ci-jobs.ron`'s `eval` row stays until `cargo xtask
  ci-jobs --measure` measures the legs.

**Out (do not do):**
- When `eval` runs (its filter in `changes.yml`): 3553 (c). **Either
  order with 3553:** if 3553 is done, the matrix job keeps its `if:` on
  `needs.changes.outputs.eval`; if not, nothing to do (3553 changes the
  `if:` of the matrix job as it would the single one).
- The caches: 3923.
- What the eval grades on a reference, or a task's checks.
- Running two tasks at once inside one job.

**Estimated size:** about 700 lines (code 280, tests 300, workflow 60,
docs 60).

## Implementation steps

1. **`Options`** (`eval/reference.rs`): parse `--shard <i>/<n>` (`1 <= i
   <= n`, else an error naming the flag) and `--with-template`; refuse
   `--shard` with a task id. Add `fn shard(picked: Vec<&Task>, i, n)`
   over the tasks sorted by id.
2. **The check filter** (`eval/grade.rs`): a `Checks` choice, `All` or
   `CheckAndScenes`, that `grade` applies to the plan before running it
   (beside `scoped`, line 214). The `Scene` checks are those whose name
   starts with `Scene`, as the `jq` lines read them.
3. **`--with-template`** in `one`: after the reference's grade, grade the
   template as `--template-only` does, with `CheckAndScenes`, write the
   JSON, and turn the expectation into the task's exit code
   (`FAILED` when it doesn't hold, with a line naming the row).
4. **`ci.yml`'s `eval`**: the matrix, the one command, the key, the
   artifacts; delete the three template steps.
5. Measure: put each leg's time over this PR's pushes (at least three
   runs) in the completion notes, with the old single job's 31.2 minutes
   beside them.

## Acceptance criteria

- [x] `eval-reference --all --shard 1/3`, `2/3` and `3/3` together grade
      every task `--all` grades, each once (a test over a list of tasks,
      a waiting one among them).
- [x] `--shard 2/3` with a task id, `--shard 0/3` and `--shard 4/3` are
      refused with an error naming the flag (tests).
- [x] With `--with-template`, a template whose `Check` passes and whose
      every `Scene` fails passes; one whose `Check` fails, one with a
      passing `Scene`, and one with no `Scene` fail (tests over the
      outcome).
- [x] The template grade under `--with-template` runs no gate, `Web` or
      `Export` check (a test with a runner that records the commands).
- [x] The `eval` job runs as three legs and has no template steps, and
      each leg's time is in the notes.
- [ ] ~~The longest leg is 16 minutes or less (box-pushing's grade took
      9.1 of them cold; with `main`'s caches, 3923, it is expected to be
      well under).~~ (not done: moved to 3930)
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`eval/tests.rs`): the shard's deal, the options' refusals, the
  template expectation, and the check filter, with the test runner
  `eval/tests.rs` already has (its `fn run` at line 265).
- CI: the PR's own runs of the three legs.

## Completion notes

- `eval-reference` takes `--shard <i>/<n>` (with `--all` only; `1 <= i
  <= n`, else an error naming `--shard`), `--with-template` (not with
  `--template-only`) and `--template-out <dir>` (default
  `eval-template`, relative to the root). `reference::shard` deals the
  picked tasks, sorted by id, round-robin; an empty share says so and
  passes.
- `grade::Checks` (`All`, `CheckAndScenes`) is a new argument of
  `grade::grade` and `grade::to_file`; the filter drops planned checks
  by name before any runs, and a filtered result says so in its
  `limits`. `eval-grade` and `--template-only` keep `All`.
- With `--with-template`, `one` grades the reference, then the plain
  template on `Check` and the `Scene` checks, writes it to
  `<template-out>/<id>.json`, and holds it to `reference::template_holds`
  (one `Check` row that passed, at least one `Scene` row, none passed),
  the three `jq` lines in Rust. A broken expectation prints `the plain
  template FAILED: <the row>`, a template that can't be graded
  `UNGRADED`; the task's code is the worst of the two.
- `ci.yml`'s `eval` is a matrix of three legs (`fail-fast: false`), named
  `eval (<i>/3)` as `skills (<i>/3)` is, so `ci-jobs`' `key_of` reads
  them as `eval`; each runs the one command, with its own rust-cache key
  `eval-<i>` and artifact `eval-results-<i>`. The three template steps
  are gone; the summary step stays per leg. The job's id, `ci-result`'s
  `needs`, the `eval` gate and `tools/ci-jobs.ron`'s row are unchanged.
- Docs: `reference.rs`' header, `main.rs`' module list and usage text,
  and `evals/README.md`.
- Handed over: 2572's **From 3463** line asked for a `--template-only`
  step for `maze-chase`; it now says the legs grade every template
  (**From 3924**). 1127 gets a **From 3924** line: the platformer's
  plain template must fail its scenes too. 3553's clause on 3924 is
  rewritten as what holds (the `if:` goes on the matrix job).
- Deviation: the test of the recorded commands drives
  `reference::command` end to end with a recording maker and runner
  (`Recorder`), not only `grade::grade`, so it shows the template grade
  inside `--with-template` runs no gate, `Web` or `Export`.
- From review (CodeRabbit): `--with-template` refuses `--out` and
  `--template-out` naming one folder, no result folder may be under
  `target/eval/` (each grade makes its games there again, removing what
  was there), and the plain template is made in
  `target/eval/template/<id>` over `target/eval/template-base/<id>`, so
  the reference's game and base stay beside it
  (tests: `no_result_folder_may_be_under_the_games_each_grade_makes_again`
  and the recording test).
- Leg times, CI run 48734384941 (the PR's first push, a330cc889), every
  leg cold ("No cache found": no `eval-<i>` cache had been saved yet, and
  `main` keeps none until 3923), beside the old single job's 31.2
  minutes:

  | Leg | Task | Job, min | Reference | Template |
  | --- | --- | --- | --- | --- |
  | `eval (1/3)` | box-pushing | 18.5 | 9.3 | 3.0 |
  | `eval (2/3)` | snake | 13.7 | 5.1 | 2.9 |
  | `eval (3/3)` | tic-tac-toe | 8.8 | 4.2 | 0.1 |

  Each leg also spends about 3–4 minutes building xtask and making the
  games before its first grade. Box-pushing's template took 3.0 minutes,
  down from 4.2, with no gate, `Web` or `Export` run.
- Deviation, step 5 and the 16-minute criterion: this PR's runs can't
  restore an `eval-<i>` cache. The keys are new, `main` has none until
  this merges, and a pull request's caches are evicted (3923, #873). So
  its runs measure only the cold build, and leg 1 (18.5 minutes) is over
  the goal. A second or third run would measure the same cold build, so
  one is recorded. The warm measure, the `ci-jobs.ron` row and a fourth
  leg if one is needed go to 3930, which waits for 3923.

Book: none, only xtask's eval commands changed; no engine crate's API.
Skills: none, no schema, template, format or problem code changed.
No break: xtask isn't published.
Coordinated: 3918 (#867 also edits `crates/xtask/src/main.rs`, in hunks apart from `eval-reference`'s; whichever lands second merges `main`)
Coordinated: 3571 (#855 also edits `ci.yml`'s `sound-give-up` job and `main.rs`, apart from `eval`'s; it lands first, this PR merges `main`)
Coordinated: 3084 (#852 also edits `ci.yml`'s `sound-give-up` job, apart from `eval`; whichever lands second merges `main`)
Coordinated: 3928 (#866 also edits `ci.yml`'s `export` job, apart from `eval`; whichever lands second merges `main`)
Coordinated: 3921 (#869 also edits `ci.yml`'s `lint` job and `main.rs`, apart from `eval`'s; whichever lands second merges `main`)
Coordinated: 3931 (it also edits `crates/xtask/src/main.rs`, one `#[cfg(test)]` mod line apart from `eval-reference`'s; whichever lands second merges `main`)
Coordinated: 3599 (it also edits `crates/xtask/src/main.rs`'s usage, apart from `eval-reference`'s; whichever lands second merges `main`)
Follow-ups: 3930

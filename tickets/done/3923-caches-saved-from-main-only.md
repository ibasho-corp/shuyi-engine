---
id: "3923"
title: "A pull request's jobs build from `main`'s warm caches: every cache is saved from the default branch only, and a gate keeps it so"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3923 — A pull request's jobs build from `main`'s warm caches: every cache is saved from the default branch only, and a gate keeps it so

## Context

Every job of a pull request's CI run builds the workspace from nothing.
Measured on 2026-12-11 on PR #860 (a `serde_json` bump, CI run
48717782882):

- **No cache of `main`'s is left.** `gh api
  "repos/ibasho-corp/shuyi-engine/actions/caches?ref=refs/heads/main"`
  gave `total_count: 0`. The 36 entries listed were all pull requests'
  (`refs/pull/855/merge` 7, `858` 4, `860` 8, `862` 14, `863` 3), and
  `…/actions/cache/usage` gave 12,040,447,023 bytes against the
  repository's 10 GB. GitHub evicts the least recently used entries past
  that limit, so the pull requests' caches push `main`'s out, and a pull
  request can restore only its own ref's caches or its base's
  (`main`'s).
- **So every job builds cold.** Each `Swatinem/rust-cache` step of the run
  logged "No cache found". In the `test (windows-latest)` job, `cargo
  test` spent 12 min 17 s compiling ("Finished `test` profile … in 12m
  17s") of its 22.2 minutes. The `eval` job's grading of its first
  reference took 9 minutes, most of it building the engine.
- **Why the pull requests' caches are there.** None of the 35
  `Swatinem/rust-cache` steps of the root's workflows (25 in `ci.yml`,
  6 in `mutants.yml`, 4 in `sound-parity.yml`) and the template's 3
  (`templates/shuyi-default/base/.github/workflows/ci.yml`,
  `engine-changes.yml`, `export.yml`) sets `save-if`, so every run of
  every pull request saves its own copy of about 35 caches of 100–700 MB.
  One PR's run wrote 14 of them (`refs/pull/862/merge`, about 5 GB).
- **A second cause, outside the repository.** `main`'s last push run of
  `ci.yml` is 47499698229 (2026-12-05 08:33Z). The five merges of
  2026-12-05 16:54–16:55Z (#851, #854, #856, #857, #853, merged on
  GitHub) started no workflow run at all, not even `Pages` or
  `Indexes`, so `main` saved nothing since. Nothing here can fix a push
  GitHub never delivered, but each later push to `main` refills its
  caches once this ticket stops the pull requests from evicting them.

This was planned in 3508 (its step 1's rules 2–4, step 4 and step 5),
which also holds the timeouts and the weekly budget. It is split out
because it is the change that makes every other CI job faster and is
small on its own; 3508 keeps the rest.

ADR-0130 rules which caching steps a job with the private files may
have (`cache-targets: ${{ hashFiles('.github/actions/private-files/action.yml') == '' }}`,
`.github/workflows/export.yml:121`, `playtest.yml:201` and the
template's `ci.yml:61` and `export.yml:121`); this ticket keeps that
guard and adds to it.

## Nick input

None.

## Scope

**In:**
- `save-if: ${{ github.ref == format('refs/heads/{0}', github.event.repository.default_branch) || github.event_name == 'schedule' }}`
  on every `Swatinem/rust-cache` step of the root's workflows and of the
  template's (the default branch, not `main`: a game's may be named
  otherwise; a scheduled run always runs on the default branch, and its
  event isn't known to carry `repository`). A pull request then
  restores `main`'s caches and saves none.
- **The guard**, a new gate `cargo xtask check-workflows`
  (`crates/xtask/src/workflows.rs`), listed in `gates.rs` beside
  `check-pins` (fast, no network). It reads every `*.yml` and `*.yaml`
  in each `.github/workflows` folder that `check-pins` walks (reuse its
  walk, `pins.rs`' `all_files` and `is_workflow`), parses it with
  `serde_norway`, and fails, naming the file, the job and the step:
  1. a `Swatinem/rust-cache` step whose `with:` lacks exactly the
     `save-if` above (one constant in the module);
  2. an `actions/cache` step (it saves on every ref), or an
     `actions/cache/save` step whose `if:` lacks the same condition as
     one of its `&&` terms (read with `${{ }}` and surrounding spaces
     stripped and split on top-level `&&`; an `if:` with a top-level
     `||` fails, since it may save on another ref);
  3. a `Swatinem/rust-cache` step whose `workspaces:` names a `matrix.`
     value (the text `matrix.<name>`) that its effective key doesn't
     name, by the same text. The effective key is `shared-key:` when
     the step sets it to a non-empty value, since the pinned rust-cache
     then ignores `key:` (its `src/config.ts`, lines 75–82: `if
     (sharedKey)`), and `key:` otherwise, an empty `shared-key: ''`
     included. Legs that
     build
     different workspaces under one key overwrite each other's cache.
     Legs that build the same thing (`mutants.yml`'s shards, the
     `skills` shards keyed by `strategy.job-index`, a matrix over `os`,
     which the key already holds) are not refused.
  A file that doesn't parse is a failure too.
- **`fuzz.yml`'s own cache.** It saves with `actions/cache/save`
  (line 159) after restoring with `actions/cache/restore` (line 99).
  Its `schedule:` runs (line 31, weekly) run on the default branch and
  keep saving; the save step's `if:` gains the default-branch condition
  as an `&&` term, so the runs `ci.yml` calls on a pull request restore
  and never save.
- **The jobs that run only on a pull request** never save a cache after
  this: `api` (`ci.yml`, `if: github.event_name == 'pull_request' && …`),
  and the jobs of `mutants.yml` that `ci.yml` calls only on a pull
  request (its weekly jobs run on a schedule, on the default branch, and
  save as before). Each gives its
  rust-cache step the `shared-key` of a job that runs on `main` and
  builds the same profile, target and packages where one exists (the
  `cargo` lines must match: mutants' `baseline` runs `cargo nextest run
  --workspace --exclude shuyi-app`, which unifies features differently
  from `test`'s `cargo test --workspace`, so those two are no pair), so
  it restores that job's cache. A
  job with no such twin builds cold, as its first run on each pull
  request does today; the completion notes list which.
- An ADR (`write-adr`, its number from `cargo xtask next-id adr`): CI's
  caches are saved from the default branch only, and why (the 10 GB limit, the measured eviction above, a pull
  request restoring its base's caches). It names ADR-0130 as the rule it
  sits beside, and amends nothing. If 3508 is done, it names 3508's ADR
  (CI's budget) beside it; if not, 3508's ADR names this one (3508's
  step 9).
- The `run-gates` skill's list of gates gets `check-workflows` beside
  `check-pins`; its *A new CI job, or a step of one* (ticket 3593) says a
  new rust-cache step carries the `save-if`. Run `pwsh -File
  scripts/sync-agent-skills.ps1 -Check`.
- What changes for a game: a new game's `ci.yml`, `engine-changes.yml`
  and `export.yml` get the `save-if` (the template). No public API
  changes; a game's own workflows are its own.

**Out (do not do):**
- Timeouts on the jobs, the composite setup action, and the weekly
  budget with its prune of superseded cache generations: 3508.
  **Either order with 3508:** if 3508 is done, `check-workflows` exists
  with its timeout rule and `.github/actions/rust-setup/` holds the
  rust-cache step: add this ticket's three rules to `workflows.rs`, put
  the `save-if` in the composite once (rule 1 then reads the composite
  as well as each workflow), and give the composite a `shared-key`
  input for the PR-only jobs; if not, create `check-workflows` with
  this ticket's rules, and 3508 adds its timeout rule and moves the
  `save-if` into its composite.
- 3502's new `web-tutorial` job. **Either order with 3502:** if 3502
  is done, its rust-cache step gets the `save-if` like every other; if
  not, nothing to do (`check-workflows` makes 3502's new job carry it).
- Why the merges of 2026-12-05 started no run (GitHub's side), and
  whether every push to `main` gets a verdict: 3905.
- Merging jobs' caches under one key, beyond the PR-only jobs' twins.
- Changing what any job checks, or its runner.

**Estimated size:** about 1,000 lines (code 400, tests 350, workflows
120, docs 130).

## Implementation steps

1. **The gate.** Add `crates/xtask/src/workflows.rs`, run as `cargo
   xtask check-workflows` (`main.rs`: its dispatch beside `check-pins`
   at line 621, its usage text and the module list at line 29), and its
   gate in `gates.rs` beside `check-pins` (line 336), and a step of
   `ci.yml`'s `tickets` job beside `cargo xtask check-pins` (line 1901)
   that runs `cargo xtask check-workflows`: CI runs no `cargo xtask
   gates`, so without the step the rules hold only where someone runs
   them. If 3508 made the module first, the step exists. Rules 1–3 of
   Scope, each failure naming the file, job and step.
2. **The `save-if`.** Add it to every `Swatinem/rust-cache` step (35 in
   the root's workflows, 3 in the template's). Keep each ADR-0130
   `cache-targets` guard as it is; the test
   `every_job_with_the_private_files_caches_no_build_and_uploads_none`
   (`crates/cli/src/contract/new/tests.rs`) must still pass. `export.yml`
   stays byte-identical to the template's. Update the template's
   snapshots if they hold the workflows.
3. **The PR-only jobs.** For `api` and each job of `fuzz.yml` and
   `mutants.yml`, find a job that runs on a push to `main` and builds the
   same profile, target and features (compare their `cargo` lines), and
   give both the same `shared-key`. List the pairs, and the jobs left
   cold, in the completion notes.
4. Run `cargo xtask check-workflows` until it passes, then `cargo test
   -p xtask workflows`.
5. **Check it on this ticket's pull request**, through the cache API (the
   pinned rust-cache's post step returns without a word when `save-if`
   is false: its `src/save.ts`, lines 18–21). Once the `save-if` is
   pushed, list the PR's caches (`gh api
   "…/actions/caches?ref=refs/pull/<n>/merge"`). An earlier push of the
   PR, before the `save-if`, may have saved some, and a run can still
   restore those; delete each (`gh api -X DELETE
   "…/actions/caches/<id>"`). Then re-run the PR's CI, and list the
   PR's caches again: the list is still empty. Put both lists and the
   run's id in the completion notes.
6. **Measure, if `main` has caches.** The PR's own runs can show a
   warm build only once a push run of `main` has saved caches (`gh api
   "…/actions/caches?ref=refs/heads/main"`): none had on 2026-12-11.
   If one has by the time the PR is green, re-run its CI and give
   `test (windows-latest)`'s and `eval`'s durations and compile times
   ("Finished … in") beside this ticket's Context; if not, say so in the
   notes, and 3508's weekly budget shows it after the merge.
7. **The ADR and the docs** of Scope.

## Acceptance criteria

- [x] `cargo xtask check-workflows` passes on the repository and is a
      gate of `cargo xtask gates`.
- [x] `ci.yml`'s `tickets` job runs `cargo xtask check-workflows`.
- [x] Each rule has a fixture it refuses: a rust-cache step with no
      `save-if`, one whose `save-if` names `refs/heads/main`, an
      `actions/cache` step, an `actions/cache/save` step without the
      condition, a rust-cache step with `workspaces: ${{ matrix.step }}`
      and no key naming it, one whose `key:` names the matrix value but
      whose `shared-key:` doesn't, a file that doesn't parse; and it passes
      a step with `shared-key: ''` whose `key:` names the matrix value, a
      matrix over `os` only, and shards under one key.
- [x] Every `Swatinem/rust-cache` step of the root's and the template's
      workflows has the `save-if`.
- [x] A run of this ticket's PR, after its ref's earlier caches were
      deleted, saved no cache under that ref: the cache API's list is
      empty after it (step 5, in the notes).
- [x] ADR-0130's test passes unchanged.
- [x] The PR-only jobs' twins and the jobs left cold are in the notes
      (step 3), and step 6's times or why there are none.
- [x] `fuzz.yml`'s save step saves only on the default branch.
- [x] The ADR, and the `run-gates` lines, are written.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not (CI's own checks; a game's template
      changes only its workflows).
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`workflows.rs`): each rule's refusal and pass over small YAML
  fixtures in the test module, and a test that runs it over the
  repository's own workflows.
- Unit: ADR-0130's `every_job_with_the_private_files_caches_no_build_and_uploads_none`,
  unchanged.
- Integration: this PR's own run (step 5) and the three runs of step 6.

## Completion notes

**What was done.**

- `cargo xtask check-workflows` (`crates/xtask/src/workflows.rs`, ADR-0207)
  reads every workflow file `check-pins` reads (its `all_files` and
  `is_workflow`, now `pub(crate)`), parses it with `serde_norway`, and
  fails on the three rules of Scope and on a file that doesn't parse,
  naming the file, the job and the step. It is a step of the `tickets'
  checks` gate beside `check-pins`, and of `ci.yml`'s `tickets` job.
  Fifteen unit tests: each fixture of the criteria, and one over the
  repository's own workflows.
- The `save-if` on all 46 `Swatinem/rust-cache` steps: 43 in the root's
  workflows (25 `ci.yml`, 6 `mutants.yml`, 4 `sound-parity.yml`, and one
  each in `calibrate.yml`, `compile-times.yml`, `export.yml`,
  `flaky-rerun.yml`, `fuzz.yml`, `long-run.yml`, `pages.yml` and
  `playtest.yml`) and 3 in the template's. The ADR-0130 `cache-targets`
  guards are as they were; `export.yml` is still byte-identical to the
  template's. The template's golden plans
  (`crates/cli/src/template/plans.golden`) hold the three workflows'
  hashes, written again with `SHUYI_BLESS=1`; the first pushes left them
  out, and mutants' baseline caught it.
- `fuzz.yml`'s *Save the corpus* step: `if: github.event_name !=
  'pull_request' && (<the condition>)`.
- The PR-only jobs' twins (step 3):
  - mutants' `pr` and `weekly`: `shared-key: mutants`. Both run `cargo
    mutants` over the same tree, whose mutants build in their own copies
    under `/tmp`; what the cache holds for them is the registry and the
    tools' build.
  - mutants' `adapters` and `weekly-adapters`: `shared-key:
    mutants-adapters` (the same `--features wav,vorbis,flac,mp3` and
    files).
  - `fuzz.yml`'s legs already shared `fuzz-<nightly>` with the weekly run.
  - **Left cold:** `api` (nightly rustdoc JSON, cargo-semver-checks and
    cargo-public-api; no job of `main` builds that) and mutants'
    `baseline` (`cargo nextest run --workspace --exclude shuyi-app`:
    `test` runs `cargo test --workspace`, which unifies features
    differently, and `coverage`'s `llvm-cov` instruments its build).
- `tools/sound-parity/footprint.ron`'s quote of `weekly-adapters` carries
  the new lines, so giving up the sound replacement still applies.
- ADR-0207; the `run-gates` skill's list and its *A new CI job, or a step
  of one*; a sentence in `docs/templates.md` on the base's caches.
- 3508 and 3502: their *Either order with 3923* clauses now say what
  holds (**From 3923 (done):** …).

**Deviations.**

- **The condition has a second term.** Scope's `save-if` was `github.ref
  == format('refs/heads/{0}', github.event.repository.default_branch)`.
  A `schedule` event's payload isn't known to carry `repository` (an
  older report of a scheduled run reading the default branch as `null`,
  and no documented field), and the weekly runs of `mutants.yml`,
  `fuzz.yml` and the others are the only savers of their caches. So the
  constant is `… || github.event_name == 'schedule'`: a scheduled run
  always runs on the default branch. Rule 2 reads it as one `&&` term
  in parentheses, or the whole `if:`. Settled by agent, in Scope and
  ADR-0207.
- **46 steps, not 38**: eight workflows beside `ci.yml`, `mutants.yml`
  and `sound-parity.yml` have a rust-cache step too; each got the
  `save-if`.
- **The gate joins `tickets' checks`**, the gate `check-pins` is a step
  of, which is not `--fast`: CI's `tickets` job runs it on every PR.

**Step 5, this PR's own run.** The PR's first push already carried the
`save-if`, so its ref never had a cache to delete. Before its first run,
`gh api "…/actions/caches?ref=refs/pull/873/merge"` gave `total_count:
0`. Run 48738410892 (head `3efd318da`, the fifth push, so the fifth run
of the ref) ran every job but `test (macos-latest)`, which was still
queued; after it the same call gave `total_count: 0` again: none
of the PR's five runs saved a cache.

**Step 6, warm builds.** Measured on run 48738410892:

- `eval` restored `main`'s cache (`Restored from cache key
  "v0-rust-eval-eval-Linux-x64-8b0dcfc0-f29b205b" full match: true`),
  where PR #860's run found none. The job took 23.2 minutes, and grading
  its first reference took 9 min 8 s, as cold (Context: 9 minutes). The
  cache holds the engine's own build: each reference is graded in its
  own folder under `target/eval/grade/`, which the cache doesn't keep.
- `test (windows-latest)` found no cache ("No cache found"): `cargo test`
  compiled for 12 min 20 s (cold: 12 min 17 s). `main` had no Windows
  `test` cache to restore. Its push runs cancel one another
  (`concurrency: ci-${{ github.ref }}`, `cancel-in-progress: true`):
  six of its last nine runs of `ci.yml`, 2026-12-05 to 2026-12-11, were
  cancelled, and a 23-minute job rarely finishes to save. Of `main`'s 28
  caches at 08:15Z, none is a `test` job's. Ticket 3905 (runs on `main`
  never cancelled) is the fix, and now says so (**From 3923
  (done)**).

Book: none, CI's own checks; a game's template changes only its
workflows' `save-if`, which `docs/templates.md` now says.
Skills: none, the shipped skill pack teaches no workflow; the template's
change is one input of its cache steps.
Nick input: none.
Site: none, `pages.yml` builds and checks the site as before; only its cache step saves from the default branch alone.
Coordinated: told 3084, 3571, 3767, 3901, 3918, 3921, 3926, 3928 (`[shuyi-intent]`, all delivered); 3767 and 3901 didn't answer.
Coordinated: 3928 (#866 lands first; this PR merges `main` after it and keeps both sides in `pins.rs` and the `run-gates` lines; its matrix rule stays in `check-pins`)
Coordinated: 3921 (#869's `mod update_locks;` and this PR's `mod workflows;` both follow `mod tutorial_steps;`: the second to land keeps both, in that order)
Coordinated: 3918 (#867 edits `main.rs` beside `pr-size`, apart from `check-workflows`' lines; the second to land merges `main`)
Coordinated: 3926 (#870 adds two jobs that call `export.yml` and two `ci_only` gates, other hunks of `ci.yml` and `gates.rs`; the second to land merges `main`)
Coordinated: 3571 (#855 adds a line to `sound-give-up` and a command to `main.rs`, other hunks; it lands first)
Coordinated: 3084 (#852 edits `footprint.ron`, `sound-parity.yml` and `sound-give-up` in other hunks; the second to land runs `cargo xtask sound-parity give-up` after merging `main`)
Follow-ups: none

---
id: "3905"
title: "Every push to `main` gets a CI verdict: runs on `main` are never cancelled"
type: bug
milestone: MVP
tier: 1
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 3905 — Every push to `main` gets a CI verdict

## Context

The retro of PRs #720–#830 (2026-12-04) found `main` red for about 27%
of its window (2026-11-29 23:00 to 2026-12-04 18:00 UTC), in six
stretches. In most of them, nobody could tell which merge had turned it
red, because CI had not judged most of the commits on `main`.

`.github/workflows/ci.yml:15-17` reads:

```yaml
concurrency:
  group: ci-${{ github.ref }}
  cancel-in-progress: true
```

On a push to `main`, `github.ref` is `refs/heads/main` for every
commit. Each push therefore cancels the run of the push before it.
Merges land in bursts, and the run of the last merge in a burst is the
only one that finishes. `gh run list --workflow ci.yml --branch main
--limit 200 --json conclusion,createdAt,event`, over the push runs since
2026-11-29 23:00, gives 88 cancelled, 18 green and 10 red. So 76% of
the pushes to `main` got no verdict.

- **The red of 2026-12-04.** #819 (3514) merged at 06:24 UTC and #822
  (3282) at 06:49. The run of the ADR index commit at 06:53 (`dba41ed2`,
  run 47284844676) failed: `docs/ROADMAP.md:268: 3282 is done and its
  row isn't marked`, and `llms-full.txt is 400954 bytes, over its budget
  of 400000`. #823, #824, #826, #827, #828 and #830 merged on top. Their
  runs were cancelled, except the last one (`0839c3e5`, run
  47392889844), which failed the same way. #834 (ticket 2876) fixed both
  causes at 22:25: it shrank `llms-full.txt`, added a warning within
  `FULL_MARGIN_BYTES` of the budget (`crates/xtask/src/llms.rs:45`), and
  marked 3282 and 1142. Its own CI run (47437983269) was then cancelled
  by the ADR index bot's commit `9359ca5b`, whose run (47438472661) was
  still pending when this ticket was written. So even the fix got no
  verdict of its own.
- **3551's release check needs this too.** Nick's rule of 2026-11-28
  (`docs/decisions.md`, *a green `main` only at a release*) refuses a tag
  unless CI finished green "on the tagged commit itself (a cancelled or
  skipped run doesn't count)". Today, a commit that was followed by
  another push within its run's hour has no run to count.
- **Nick's choice.** The decisions of 2026-11-28 keep `main` free of
  required checks and an up-to-date rule. They say nothing about
  `cancel-in-progress`. 3553's Out line "`cancel-in-progress` stays as it
  is" was that ticket's own reading. Nick picked this ticket in the retro
  of 2026-12-04. Pull requests keep cancelling their stale runs.

**This keeps coming back.** Earlier fixes of a red `main`: 2026, 2276,
3550, 3565 (#752), 3592 (#773) and 3597 (#809). Each fixed one cause and
said nothing about finding the next one. 3592's `Guard:` line says it
outright: "The race itself has no guard before the merge". 3580 reports
a red `main`, but it can only name the merge that broke it if that merge
has a run. Two other tickets cover the causes:

- the race where two green PRs break the size budget: 2876's margin (#834);
- the race on the roadmap's marks and list: 3906.

This ticket's class is "a commit on `main` without a verdict". Its
guard is a check that fails when any CI workflow could cancel a run of
a push to `main`.

**Either order with 3580:** if 3580 is done, change its workflow
(`.github/workflows/main-red.yml`) for one run per commit:
- its `main-red` issue names the first red commit, the oldest
  first-parent commit on `main` whose run failed after a green one;
- it acts in commit order on `main`, not in the order runs finish, so
  only a green run of a newer commit closes the issue.

Add a test of each on its payload fixtures. If not, nothing to do: 3580
builds this on per-commit runs.

**From 3906 (done):** the adr-index bot's commits on `main` (`Indexes:
refresh after <sha>`, by `shuyi-bot`) now follow most merges, as they
write the roadmap's marks and list too. They are pushes like any other
and each gets its own run: count them in the notes' measurement.

**From 3923 (done):** a cancelled run of `main` also saves no cache, and
since 3923 only the default branch saves one. On 2026-12-11, six of
`main`'s last nine runs of `ci.yml` were cancelled, `main` held no
`test` job's cache, and PR #873's `test (windows-latest)` built cold
(12 min 20 s of compiling). Once runs on `main` finish, each saves its
jobs' caches; measure a pull request's `test (windows-latest)` after
this ticket's first green run on `main`.

## Nick input

None. Nick picked this in the retro of 2026-12-04.

## Open questions

- Q1 [fact] Does `ci.yml:15-17` still read `ci-${{ github.ref }}`? | default: yes | settled by doc: 3991 (ADR-0226 §3) changed it to `ci-${{ github.event_name == 'pull_request' && github.run_id || github.ref }}`: a pull request's run is its own group and `changes.yml`'s `supersede` cancels its stale ones, while a push still shares `ci-refs/heads/main`, cancelling
- Q2 [technical] (needs Q1) Which group for `ci.yml` and the called workflows, now that a pull request's stale runs are cancelled by `supersede`? | default: `<prefix>-${{ github.run_id }}` for every event, `cancel-in-progress: false` | settled by agent: the Scope's first two lines, ADR-0235
- Q3 [technical] Does the guard follow a called workflow's own calls? | default: yes, on down | settled by agent: the Scope's guard line, ADR-0235 §3

## Scope

**In:**
- `ci.yml`'s `concurrency` gives every run its own group, never
  cancelled (Q2): a pull request's stale runs are cancelled by
  `changes.yml`'s `supersede` job since 3991 (ADR-0226), which must leave
  the run a docs-only push reuses:
  ```yaml
  concurrency:
    group: ci-${{ github.run_id }}
    cancel-in-progress: false
  ```
  The group must be unique per run, not only uncancelled. A group holds
  one running and one pending run, and a newer pending run replaces the
  older one even with `cancel-in-progress: false`. `github.run_id`, not
  `github.sha`, so two dispatches or schedules on one commit don't share
  one either; a re-run keeps its run's id.
- The workflows CI calls (`codeql.yml`, `fuzz.yml`, `mutants.yml`, and
  any other `workflow_call` that has a top-level `concurrency`) key on
  `github.run_id` too, with `cancel-in-progress: false`. Then a called workflow keyed on `github.ref` can't cancel
  the job of an earlier `main` run. Their `schedule` and
  `workflow_dispatch` runs key on `github.run_id` too, so no run of
  theirs replaces another.
- **The guard:** `cargo xtask ci-jobs --check` (`crates/xtask/src/ci_jobs.rs`,
  already run by the `tickets` job, the `tickets' checks` gate and an
  xtask test) also reads every `concurrency` of `ci.yml` and of each
  workflow `ci.yml` calls: the top-level one and each job's
  (`jobs.<id>.concurrency`, in its mapping or its plain string form).
  None of their jobs has one today. It fails unless the group holds
  `github.run_id` for every event but a pull request, whatever
  `cancel-in-progress` says, and `cancel-in-progress` is `false` or
  exactly `${{ github.event_name == 'pull_request' }}`. A workflow or
  job with no `concurrency` passes. The error names the file, the job
  if it is a job's, and this ticket.
- The `run-gates` skill's *A new CI job, or a step of one* (ticket 3593)
  says in one line that `main`'s runs are never cancelled, and why.

**Out (do not do):**
- Required checks, an up-to-date rule or a merge queue (Nick,
  2026-11-28).
- `pages.yml` (`cancel-in-progress: false` already; the site only needs
  `main`'s newest build) and `adr-index.yml` (one run at a time on
  purpose, ADR-0182).
- Skipping the code jobs on a push to `main`. `changes.yml` counts every
  push as code, and 3551's release check needs a full run on the tagged
  commit.
- The red `main` issue: 3580. The roadmap race: 3906. The coverage
  flake: 3910. Timeouts and the cache policy: 3508. The weekly mutation
  run and `eval`'s filter: 3553 (its Out names this ticket for
  `concurrency`).

## Implementation steps

1. Edit `ci.yml:15-17` as the Scope says. `ci.yml` calls eight workflows
   with `uses: ./.github/workflows/…`: `changes`, `export`, `sound-parity`,
   `playtest`, `compile-times`, `fuzz`, `mutants` and `codeql`. Of these,
   only `codeql.yml:25`, `fuzz.yml:38` and `mutants.yml:20` have a
   top-level `concurrency` today, each keyed on `github.ref` with
   `cancel-in-progress: true`. Give those three the same two lines, each
   with its own prefix (`codeql-`, `fuzz-${{ github.workflow }}-`,
   `mutants-${{ github.workflow }}-`).
2. In `crates/xtask/src/ci_jobs.rs`, add `concurrency_errors(workflow:
   &str, text: &str) -> Vec<String>` beside `check`. Parse the YAML with
   `serde_norway`, as `ci_job_keys` does. `run` with `--check` calls it on
   `ci.yml` and on each workflow `ci.yml` calls (read from the `uses:`
   lines of its jobs).
3. Tests in `ci_jobs.rs`:
   - the current repository passes;
   - `cancel-in-progress: true` with `ci-${{ github.ref }}` fails, naming
     the file;
   - `cancel-in-progress: false` with `ci-${{ github.ref }}` fails (the
     pending run is replaced);
   - a group on `github.sha` fails (two dispatches on one commit);
   - the Scope's two lines pass, and so does no `concurrency` at all;
   - a called workflow that cancels on `github.ref` fails;
   - a job-level `concurrency` on `ci-${{ github.ref }}`, in `ci.yml` or
     in a called workflow, fails, naming the job; so does its string
     form (`concurrency: ci-${{ github.ref }}`).
4. The `run-gates` line, then `pwsh -File scripts/sync-agent-skills.ps1`.
5. After the merge, measure one burst: the next two or more merges within
   ten minutes each get a finished run (green or red, not cancelled).
   Put the run ids, and the longest time a PR run waited for a runner in
   that hour, in the completion notes.

## Acceptance criteria

- [x] A push to `main` never cancels another push's CI run, CodeQL, Fuzz
      or Mutants jobs; a pull request's new push still cancels its own
      stale run.
- [x] Guard: `cargo xtask ci-jobs --check` fails when `ci.yml`, or a
      workflow it calls, may cancel or replace a run that isn't a pull
      request's (a shared group, cancelling or not; tests in
      `ci_jobs.rs`), and passes on the repository.
- [ ] ~~The completion notes list two or more merges of one burst, each
      with a finished run on `main`, and the queue time measured.~~ (not done: moved to 4212)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`ci_jobs.rs`): the cases of step 3.
- Integration: the burst on `main` after the merge (step 5).

## Completion notes

What was done:

- `ci.yml`'s group is `ci-${{ github.run_id }}`, `cancel-in-progress:
  false`: every run is its own group, so a push to `main` neither cancels
  nor replaces (while pending) the run of the push before it.
- `codeql.yml`, `fuzz.yml` and `mutants.yml`, the three workflows CI
  calls that had a top-level `concurrency`, key on `github.run_id` with
  their prefixes (`codeql-`, `fuzz-${{ github.workflow }}-`,
  `mutants-${{ github.workflow }}-`) and `cancel-in-progress: false`.
  The other five (`changes`, `export`, `sound-parity`, `playtest`,
  `compile-times`) have none, and no job of any of them has one.
- `cargo xtask ci-jobs --check` (`crates/xtask/src/ci_jobs.rs`,
  `concurrency_errors`) reads every `concurrency` of `ci.yml` and of
  each workflow it calls, followed on down through their own `uses:
  ./.github/workflows/…`: the top-level one and each job's, mapping or
  string. It fails a group that isn't one run's own for every event but
  a pull request, and a `cancel-in-progress` other than `false` or
  `${{ github.event_name == 'pull_request' }}`, naming the file, the job
  and this ticket. Tests: the repository passes; a group on the ref fails
  cancelling or not; on the sha, a constant, the 3991 form (run id for a
  pull request, the ref otherwise) and a run id beside the ref fail;
  the per-run forms and no `concurrency` pass; a cancel of another event
  fails; a job's group on the ref fails in both forms, naming the job; a
  called workflow's called workflow that cancels on the ref fails.
- ADR-0235 records it, amending ADR-0226 §3 ("a push to a branch still
  cancels the branch's older run"). `check-workflows`' rule 5
  (`workflows/reuse.rs`) now suggests `ci-${{ github.run_id }}` in its
  message.
- The `run-gates` skill's *A new CI job, or a step of one*
  (`reference/tickets.md`) says `main`'s runs are never cancelled, and
  why.
- 3580 (open) gets the first-red-commit naming and the commit-order rule
  as a **From 3905 (done)** paragraph, in place of its *Either order*
  clause.

Deviations:

- **The Scope's `ci.yml` group was stale (Q1, Q2).** The ticket was
  written on 2026-12-04; 3991 (#980, ADR-0226, 2026-12-15) then made a
  pull request's run a group of its own and moved the cancelling of its
  stale runs to `changes.yml`'s `supersede` job, which leaves the run a
  docs-only push reuses. The Scope's `ci-${{ … && github.ref ||
  github.run_id }}` with `cancel-in-progress` on a pull request would
  have cancelled that reused run. So `ci.yml` and the three called
  workflows key on `github.run_id` for every event, and a pull request
  still loses its stale runs, through `supersede`. The guard still
  accepts the Scope's form, which is safe for `main`.
- **The guard follows calls on down** (Q3), not only `ci.yml`'s direct
  calls: none of the called workflows calls another today.
- **The burst measurement (step 5) moved to 4212.** Only pushes to `main`
  after this merge can show it; 4212 also measures the Windows test
  cache 3923 asked about.

Follow-ups: 4212
Guard: `cargo xtask ci-jobs --check` (the `tickets` job, the `tickets' checks` gate and `ci_and_the_workflows_it_calls_never_cancel_a_push`) fails a `concurrency` of `ci.yml`, or of any workflow it calls, whose group a second run of a push, schedule or dispatch could share, or whose `cancel-in-progress` cancels other than a pull request's run
Book: none, CI's configuration and an xtask check; no public API changed
Skills: none, no schema, template, format or problem code changed
No break.
Nick input: none
Coordinated: see the PR body

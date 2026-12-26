---
id: "3926"
title: "`bench` starts when the packages it reads are made: the web and Linux exports are jobs of their own, and `bench` waits for them alone"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3926 — `bench` starts when the packages it reads are made: the web and Linux exports are jobs of their own, and `bench` waits for them alone

## Context

CI's `bench` job (`.github/workflows/ci.yml`, `bench:`) reads two
artifacts of the `export` job: `package-web` (its step "The web package
the export job made") and `package-linux` (its step "The Linux package
the export job made", for the launcher check of ticket 3361). But it has
`needs: [changes, export]`, and
`export` is a matrix (`windows`, `linux`, `web`, and `macos` on a push)
calling `export.yml`: a job's `needs` on a matrix waits for every leg.

On PR #860 (CI run 48717782882, 2026-12-11):

- `export (linux)` finished at 05:11:58 and `export (web)` at
  05:13:17;
- `export (windows)` at 05:21:41 (18.1 minutes: "Check the package"
  7.9, "Export" 7.8);
- `export (macos)` at 05:39:01, after 21 minutes in the queue for one
  of the account's five macOS runners;
- `bench` started at 05:39:04, 26 minutes after its artifacts were
  ready,
  and runs about 12.7 minutes (`tools/ci-jobs.ron`: 764 s).

3502 named this chain as the next critical path once `web-render` is
shortened, and left it to a ticket of its own (its **Out**): this one.
The macOS leg should not run on a pull request at all
(`ci.yml`'s comment above `export:` and ADR-0058 say macOS exports on
pushes to `main`); that is a separate bug with its own ticket and fix,
and even without it `bench` would wait for the Windows leg.

## Nick input

None.

## Scope

**In:**
- Two new jobs in `ci.yml`, each calling `export.yml` with the same
  `dir` and `check` as the matrix, `needs: changes` and the same `if:`:
  `export-web` (`target: web`, `host: linux`) and `export-linux`
  (`target: linux`, `host: linux`, the matrix's sniper `container`). The
  `export` matrix keeps `windows` and `macos`, and loses the `include`
  entries of the two. `export.yml` names its artifact
  `package-${{ inputs.target }}` whoever calls it, so the names hold.
- `bench`: `needs: [changes, export-web, export-linux]`.
- `ci-result`'s `needs` gains both; `tools/ci-jobs.ron` gets a row for
  each with an `alone` reason (a reusable workflow's contract, as
  `export`'s) and the seconds of the 2026-12-11 run (`export (linux)`
  8.4 minutes, `export (web)` 9.7); `gates.rs` gets their CI-only gates,
  copying the `export` gate's shape, so
  `every_ci_job_is_a_gate_with_its_filter` passes; `cargo xtask ci-jobs
  --check` passes.
- The comment above `export:` says the matrix is what `export --plan`
  says of each exporter: it now says the web and Linux exporters run in
  their own jobs, and why (`bench`).
- Anything that names the checks `export (web) / export (web)` or
  `export (linux) / export (linux)` (none in `flaky.ron`, the `run-gates`
  skill or `docs/` on 2026-12-11; grep again), renamed to the new jobs'.

**Out (do not do):**
- What `bench` measures or checks (its launcher step stays), or
  `export.yml` itself (it is byte-identical to the template's).
- The macOS export leg's condition (its own bug ticket).
- `web-render`'s length: 3502.

## Implementation steps

1. Split the web and Linux legs out of `export` into `export-web` and
   `export-linux` (Scope), and change `bench`'s `needs`.
2. `ci-result`, `tools/ci-jobs.ron`, `gates.rs`; run `cargo test -p
   xtask gates` and `cargo xtask ci-jobs --check`.
3. Rename the check name wherever it is read (Scope's grep).
4. On this PR's run, give `export-web`'s and `export-linux`'s ends
   and `bench`'s start in the completion notes: `bench` should start
   seconds after the later of the two.

## Acceptance criteria

- [x] `bench` needs `export-web` and `export-linux` and not `export`,
      and still downloads `package-web` and `package-linux`.
- [x] On this PR's run, `bench` starts within a minute of the later of
      the two jobs' ends (the times in the notes).
- [x] `ci-result` needs both; `cargo xtask gates --list` lists them as
      CI-only; `cargo xtask ci-jobs --check` passes.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `gates.rs`' `every_ci_job_is_a_gate_with_its_filter`, and the
  `ci_jobs.rs` check, with the new job.
- CI: this PR's run (step 4).

## Completion notes

The `export` matrix keeps `windows` and `macos`. The web and Linux legs
are now jobs of their own, `export-web` and `export-linux`. They call
`export.yml` with the matrix's `dir` and `check`, and the Linux job uses
the sniper container. `bench` needs `[changes, export-web, export-linux]`,
and `ci-result` needs both. `gates.rs` has a CI-only gate for each,
`tools/ci-jobs.ron` has a row for each (504 s and 582 s, from the
2026-12-11 run), and the comment above `export:` says why the two jobs
are separate. The new jobs' checks are `export-web / export (web)` and
`export-linux / export (linux)`. `flaky.ron`, the skills and `docs/` named
neither old check. Four lines named the `export` job for a package that
only one of the new jobs makes: the comment over `eval` (the sniper
image), `docs/targets/desktop.md` (the pinned digest),
`docs/targets/README.md` (the web package `bench` reads) and
`tools/export-check/launcher.sh`. They now name `export-web` or
`export-linux`.

Deviations:
- The ledger rows have no `alone` reason. Both jobs run well over the
  90 seconds under which a job needs one (`ci_jobs.rs`'s `SHORT`), and
  `export`'s own row has none either, so the ticket's note about one was
  wrong.
- `ci_jobs.rs`' `a_name_maps_to_its_key` used the old web check's name.
  It now maps `export (windows) / export (windows)` to `export` and
  `export-web / export (web)` to `export-web`.

Timings on this PR's second run (48736068835, head 90bf1232c, times UTC):
`export-linux` ended at 07:34:33 and `export-web` at 07:37:07. A runner
started `bench` at 07:37:18, 11 seconds after the later of the two, while
`export (windows)` was still running and `export (macos)` was still queued
(the 3928 bug: it runs on PRs until #866 merges).

On the first run (48733692332, head d3b0c137c), GitHub created `bench` at
07:15:56, one second after `export-web` ended (07:15:55). But a runner only
picked it up at 07:22:35, after 6.6 minutes in the account's runner queue
with nine other PRs' runs going at once. That run alone didn't meet the
criterion, which counts the start; CodeRabbit said so on the PR, and the
second run is the evidence.

Book: none, CI's job graph only; no public item, format or chapter changed.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 3928 (#866 also edits the `export` matrix and lands first; this branch merges main after it, keeping its `exclude`, no `include`, `host: ${{ matrix.target }}` and the exact `container: <SNIPER>` line in `export-linux`)
Coordinated: 3084 (footprint.ron quotes `ci-result`'s needs and a Cut of ci.yml: the quoted line is kept and the new jobs lie outside the Cut)
Coordinated: 3571, 3921, 3923 (other hunks of ci.yml and gates.rs; the one that lands second merges main)
Coordinated: 3918, 3767, 3901 told, no overlap answered
Follow-ups: none

---
id: "4206"
title: "bench stops waiting for the exports before it builds, and ci-jobs holds the run's critical path"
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

# 4206 — bench stops waiting for the exports before it builds, and ci-jobs holds the run's critical path

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

CI's `bench` job (`.github/workflows/ci.yml:1841-1845`) has `needs:
[changes, export-web, export-linux]`. It reads `package-web` just before
its first cargo step (`Bench Hello, Grid`), and `package-linux` only near
the end, for the launcher step. So it waits 8.6-13.6 minutes for the
exports and then spends 12-14 minutes building. On run 49700454142, where
bench finished last, the run took 26.4 minutes; with the build overlapping
the exports, about 18.

The fix needs a prebuild step: build the tools program in the
`shuyi-bench` profile and `shuyi-cli` before the wait, then download, then
bench. The runner idles for what is left of the exports.

By itself this moves few runs: `coverage` waits for `web-render` and
`xtask-tests`, a chain of up to about 33 minutes against about 31 for
`export-linux` then `bench` (the maxima of four runs of 2026-12-22, 15.7 +
17.5 and 9.2 + 21.9). With both chains cut, a run without the sound gates
comes down to its longest single jobs, about 20 minutes (the audit's
estimate).

`cargo xtask ci-jobs` (`crates/xtask/src/ci_jobs.rs`, ADR-0188) holds
each job's time but not the run's longest chain of `needs:`.

**Its ledger is stale**, so a chain computed from it would be the wrong
one. `tools/ci-jobs.ron` is from 2026-12-01. It gives `web-render` 1,657
seconds, `eval` 1,155 and `crew` 900, where the longest of the four runs
above took 942, 900 and 390; and `bench` 764 where one took 1,314. `msrv`
(180) and `trails-server` (300) took at most 84 seconds, under ADR-0188's
90, and neither row gives a reason in `alone`: `--check` reads only the
row.

**Either order with 3909:** if 3909 is done, coverage's own short job is
one more chain the critical-path check reads; if not, the first ceiling
holds the chain through `web-render`, and 3909 lowers it.

**Either order with 3908:** if 3908 is done, the sound jobs' chain is in
the critical-path ceiling as it then is; if not, the same with today's
sound jobs.

**Either order with 3553:** if 3553 is done, `mutants.yml` has no weekly
jobs; if not, the check ignores them, since they never run on a pull
request.

**Either order with 3930:** if 3930 is done, its `eval` row is measured
again here with the rest; if not, the same, and the leg over 16 minutes
that *Scope* names is handled here.

**A second job repeats an export.** `web-render` boots a packed web export
of Hello, Grid. Its step *Hello, Grid's packed web export boots*
(`ci.yml:708-721`) installs Binaryen and runs `cargo shuyi export web
--release`: the export that the `export-web` job (`:467-477`) runs, and
`export.yml` uploads as the artifact `package-web`. The step takes 4.4
minutes at most (the audit's step times), so taking the package instead
saves an estimated 3 to 4 job-minutes. It doesn't shorten the run after
3909.

Amended 2026-12-22 (audit): the ledger is measured again first, the wait
gets its permission, `web-render` boots `export-web`'s package, and the
guards are the chain and `bench`'s own `needs:`.

## Nick input

None.

## Scope

**In:**
- First, the whole ledger is measured again: `cargo xtask ci-jobs
  --measure --runs 20`, with no `--branch` (it reads the last 20 pull
  requests' runs). `--measure` counts a failed job's shorter time too, so
  check that no row's median comes from failed jobs. A row that falls under
  90 seconds gets its reason in `alone`, or becomes a step of a host job
  (`msrv` builds with another toolchain; `trails-server`'s arm64 leg needs
  another runner).
- If `eval`'s longest leg is still over 16 minutes with a restored cache,
  and its repeated rebuild of `shuyi-cli` is not the cause, write a ticket
  that grades the plain templates in a leg of their own, on `Check` and the
  scenes (`grade::Checks::CheckAndScenes`, held to
  `reference::template_holds`), not with `--template-only`.
- **`web-render` takes `export-web`'s package.** The step *Hello, Grid's
  packed web export boots* moves to the end of the job. It runs
  `ci-artifact.sh wait package-web`, downloads and unzips it, and keeps the
  `test -f hello-grid.pack`, the `check.py boot` line with its `--coverage`
  and the `bake it again` check. Its Binaryen install and export go.
  `web-render` gets the same `permissions:` and `GH_TOKEN` as `bench`,
  below.
- `bench` drops `export-web` and `export-linux` from `needs:`.
- A prebuild step first, then `scripts/ci-artifact.sh wait package-web
  package-linux`, which polls the run's artifacts (as `scripts/ci-reuse.sh`
  does) and fails fast when the producer job failed or was skipped, then
  the downloads.
- `bench` gets `permissions:` with `contents: read` and `actions: read`,
  and the wait step `GH_TOKEN`: the workflow's top level gives only
  `contents: read`, and the jobs that list runs each ask for `actions:
  read`.
- `cargo xtask ci-jobs --critical-path`: each job's longest `needs:`
  chain (the ledger's seconds, queue left out), longest first. `--check`
  holds the longest against two ceilings in `tools/ci-jobs.ron`:
  `critical_path_seconds`, without the `sound-parity` job, and
  `critical_path_sound_seconds`, with it. Both start at what the new
  ledger gives with this ticket's `needs:`. A comment there says that a
  ticket which shortens the longest chain lowers its ceiling, and that one
  which raises a ceiling says why.

**Out (do not do):**
- The `eval` leg's repeated rebuild (4251 does it).
- Splitting bench into two jobs (a fallback if the wait script can't be
  made reliable; say so in the notes).
- Changing what bench measures.
- A `check-workflows` rule against a job that builds before it reads
  another job's artifact. It would have to model what a script does, and
  it would refuse `coverage`, which runs `cargo llvm-cov` before it
  downloads `web-render`'s and `xtask-tests`' files.
- The chain inside `sound-parity.yml`: the ledger holds a called workflow
  as its caller's one row.

## Implementation steps

1. `ci-jobs --measure --runs 20`, and the reasons `--check` then asks for.
2. `scripts/ci-artifact.sh`: `wait <name>...` lists the run's artifacts
   with `gh api` every 15 s until each exists; reads the producer jobs'
   conclusions and exits 1 with their names on failure; a 30-minute cap.
3. `ci.yml` `bench`: `needs: changes`, its permissions; add `Prebuild`
   (`cargo build --profile shuyi-bench` of the tools program and `-p
   shuyi-cli`) before the wait; keep the downloads where they are.
4. `ci_jobs.rs`: parse `needs:` from `ci.yml`, compute the longest chain
   per job, `--critical-path` prints it, `--check` fails above a ceiling.
   `render` and `merge` keep the two ceilings, as they keep
   `macos_per_pr`.
5. `ci.yml` `web-render`: the packed-export step goes last, waits for
   `package-web` and boots what it unzips (check the archive's layout in
   one downloaded artifact first).

## Acceptance criteria

- [ ] On this PR's CI run, `bench` starts its prebuild before the exports
      finish (the jobs API's step times show it), and its total wall time
      before and after (this run and run 49700454142) is in the
      completion notes.
- [ ] **Guard:** a test over the repository's `ci.yml` fails when `bench`
      needs any job but `changes`. (A ceiling alone can't hold this: the
      exports and `bench` together are shorter than today's longest
      chain.)
- [ ] **Guard:** `cargo xtask ci-jobs --check` fails a fixture whose
      longest chain is above its ceiling, and one with `sound-parity` is
      held to the sound ceiling.
- [ ] `tools/ci-jobs.ron`'s `measured` is this ticket's day, `--check`
      passes, and `--critical-path`'s output is in the notes.
- [ ] `ci-artifact.sh wait` fails within a minute when the producer job
      fails (a test with a stubbed `gh`, or a run on a scratch branch).
- [ ] `web-render`'s packed boot runs on `export-web`'s package, with no
      Binaryen install and no export of its own, and the job fails naming
      `export-web` when that job failed. The notes give the step's time
      before and after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the critical-path computation over a fixture workflow (a diamond,
  a job with no `needs:`, a `needs:` that is one id), and `--measure`
  keeping the ceilings.
- Unit: `bench`'s `needs:`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

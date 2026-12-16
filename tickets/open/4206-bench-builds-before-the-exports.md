---
id: "4206"
title: "bench stops waiting for the exports before it builds, and ci-jobs holds the run's critical path"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4206 — bench stops waiting for the exports before it builds, and ci-jobs holds the run's critical path

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

CI's `bench` job (`.github/workflows/ci.yml:1813-1816`) has `needs:
[changes, export-web, export-linux]`. It reads `package-web` at `:1833-1837`,
just before its first cargo step (`Bench Hello, Grid`, `:1838-1840`), and
`package-linux` only at `:1894-1899`, for the launcher step. So it waits
8.6-13.6 minutes for the exports and then spends 12-14 minutes building.
On run 49700454142, where bench finished last, the run took 26.4 minutes;
with the build overlapping the exports, about 18.

The fix needs a prebuild step: build the tools program in the
`shuyi-bench` profile and `shuyi-cli` before the wait, then download, then
bench.

`cargo xtask ci-jobs` (`crates/xtask/src/ci_jobs.rs`, ADR-0188) holds
each job's time but not the run's longest chain of `needs:`.

**Either order with 3909:** if 3909 is done, coverage's own short job is
one more chain the critical-path check reads; if not, nothing to do.

**Either order with 3908:** if 3908 is done, the sound jobs' chain is in
the critical-path ceiling as it then is; if not, the same with today's
sound jobs.

**Either order with 3553:** if 3553 is done, its weekly jobs are not on a
PR's critical path and the check ignores them (they run on schedule); if
not, nothing to do.

## Nick input

None.

## Scope

**In:**
- `bench` drops `export-web` and `export-linux` from `needs:`.
- A prebuild step first, then `scripts/ci-artifact.sh wait package-web
  package-linux`, which polls the run's artifacts (as `scripts/ci-reuse.sh`
  does) and fails fast when the producer job failed or was skipped, then
  the downloads.
- `cargo xtask ci-jobs --critical-path`: each job's longest `needs:`
  chain (queue + run, from the ledger's seconds), checked against a
  `critical_path_seconds` ceiling in `tools/ci-jobs.ron` by `--check`.

**Out (do not do):**
- Splitting bench into two jobs (a fallback if the wait script can't be
  made reliable; say so in the notes).
- Changing what bench measures.

## Implementation steps

1. `scripts/ci-artifact.sh`: `wait <name>...` lists the run's artifacts
   with `gh api` every 15 s until each exists; reads the producer jobs'
   conclusions and exits 1 with their names on failure; a 30-minute cap.
2. `ci.yml` `bench`: `needs: [changes]`; add `Prebuild` (`cargo build
   --profile shuyi-bench` of the tools program and `-p shuyi-cli`) before
   the wait; keep the downloads where they are.
3. `ci_jobs.rs`: parse `needs:` from `ci.yml`, compute the longest chain
   per job, `--critical-path` prints it, `--check` fails above the
   ceiling.
4. A `check-workflows` rule (`crates/xtask/src/workflows.rs`): a job whose
   `needs:` holds a job other than the classifier (`changes`) and that
   runs a cargo build before the first step reading that job's output is
   refused.

## Acceptance criteria

- [ ] On this PR's CI run, `bench` starts its prebuild before the exports
      finish (the jobs API's step times show it), and its total wall time
      before and after (this run and run 49700454142) is in the
      completion notes.
- [ ] **Guard:** the `check-workflows` rule refuses a fixture job that
      `needs:` an export and builds before downloading its artifact, and
      passes the repository's workflows.
- [ ] **Guard:** `cargo xtask ci-jobs --check` fails a fixture whose
      longest chain is above `critical_path_seconds`.
- [ ] `ci-artifact.sh wait` fails within a minute when the producer job
      fails (a test with a stubbed `gh`, or a run on a scratch branch).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the critical-path computation over a fixture workflow.
- Unit: the new `check-workflows` rule.

## Completion notes

*(Filled in by the session that completes the ticket.)*

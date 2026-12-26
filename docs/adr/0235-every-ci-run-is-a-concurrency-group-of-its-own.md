# ADR-0235: Every CI run is a concurrency group of its own, so no push to `main` cancels another's

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 3905 (this); 3991 (the reuse); 3551 (the release
  check); 3580 (the red `main` issue)
- **Amends:** ADR-0226 §3 (a push no longer cancels the older run of its
  branch: every run of `ci.yml` is its own group)
- **Extends:** ADR-0188 (`cargo xtask ci-jobs --check` also reads the
  `concurrency` of `ci.yml` and of each workflow it calls)
- **Governs:** `.github/workflows/ci.yml`, `.github/workflows/codeql.yml`,
  `.github/workflows/fuzz.yml`, `.github/workflows/mutants.yml`,
  `crates/xtask/src/ci_jobs.rs`

## Context

`ci.yml`'s group was `ci-${{ github.ref }}` on a push, with
`cancel-in-progress: true`. Every push to `main` has the same ref, so each
one cancelled the run of the push before it. Merges land in bursts: over
the window of the retro of 2026-12-04, 88 of `main`'s 116 push runs were
cancelled, and in most of `main`'s red stretches no run named the merge
that turned it red. A cancelled run also saves no cache (ADR-0207), and
the release check (3551) counts only a finished run on the tagged commit.

Turning `cancel-in-progress` off is not enough: a group holds one running
and one pending run, and a newer pending run replaces the older one
whatever `cancel-in-progress` says. A run must have a group of its own.

The workflows CI calls (`codeql`, `fuzz`, `mutants`) had their own
top-level groups on `github.ref`, cancelling: called from a push to
`main`, each cancelled the earlier run's job of the same name.

## Decision

1. **Every run of `ci.yml` is its own group**, `ci-${{ github.run_id }}`,
   with `cancel-in-progress: false`. A re-run keeps its run's id, so it
   stays in its group. A pull request's stale runs are still cancelled,
   by `changes.yml`'s `supersede` job (ADR-0226 §3), which leaves the
   run a docs-only push reuses: that part of ADR-0226 holds as it was.
2. **The workflows CI calls key on `github.run_id` too**, with their own
   prefix (`codeql-`, `fuzz-${{ github.workflow }}-`,
   `mutants-${{ github.workflow }}-`) and `cancel-in-progress: false`.
   Their schedule's and dispatch's runs then replace no other run either.
3. **The guard: `cargo xtask ci-jobs --check`** reads every `concurrency`
   of `ci.yml` and of each workflow it calls, through `uses:
   ./.github/workflows/…` and on down: the top-level one and each job's,
   in its mapping or its plain string form. Each `${{ }}` of a group is
   `github.run_id`, `github.workflow`, or `github.event_name ==
   'pull_request' && <key> || github.run_id` with `<key>` `github.ref`
   or `github.run_id`, and one names `github.run_id`. A pull request's
   `github.ref` (`refs/pull/<n>/merge`) never equals a run id, so its
   group never holds another event's run; a branch name or a number
   could, and is refused. `cancel-in-progress` is `false`, absent, or
   exactly `${{ github.event_name == 'pull_request' }}`, with no text
   around it. A workflow or job with no
   `concurrency` passes. The `tickets` job runs it on every pull request.

## Consequences

- Every push to `main` gets a verdict, and each finished run saves its
  jobs' caches. A burst of merges holds more runners at once: a pull
  request's run may wait longer for one in that hour (4212 measures
  it).
- `pages.yml` and `adr-index.yml` keep their groups: CI doesn't call them,
  and each is shared on purpose (the site needs only `main`'s newest
  build; the index bot runs one at a time, ADR-0182).

## Alternatives considered

- **`group: ci-${{ github.sha }}`**: two dispatches or a schedule on one
  commit would share it, and the newer would replace the older.
- **Keep the ref and set `cancel-in-progress: false`**: a burst of three
  pushes still drops the middle one, replaced while pending.
- **A merge queue or required checks**: Nick keeps `main` free of both
  (decision of 2026-11-28).

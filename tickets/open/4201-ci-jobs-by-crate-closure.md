---
id: "4201"
title: "CI runs only the code jobs a diff's crates can reach (reverse-dependency closure), starting with xtask-only PRs"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3905"]
nick_input: none
completed:
---

# 4201 — CI runs only the code jobs a diff's crates can reach (reverse-dependency closure), starting with xtask-only PRs

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

Today one bit decides almost every CI job: `code`.
`scripts/ci-changes.sh:35` sets `class=code; code=true` for any path under
`crates/`, `crates/xtask` included, and the jobs of
`.github/workflows/ci.yml` gate on `needs.changes.outputs.code == 'true'`
and nothing finer (`test` at `ci.yml:124-127`, `wasm` at `:276-279`,
`web-render` at `:549-552`, `bench` at `:1813-1816`). So a PR that edits
only `crates/xtask/src/` builds the web examples, runs the export jobs,
the bench and a macOS test leg, none of which can see an xtask change.

The finder's numbers (one `main` run and one PR run, not re-measured
here): about 26% of code PRs touch only `crates/xtask`, and for them 44-58%
of the job-minutes are jobs that cannot reach the change; 32 of 73 code
PRs touched a single crate.

3508's *Out* leaves exactly this unticketed: "Skipping a job when the pull
request's crates are outside its dependency closure … when the budget
fails, write that ticket then". The measured share above is the evidence
to write it now.

The ledger of jobs is `tools/ci-jobs.ron` (ticket 3593, ADR-0188), read by
`crates/xtask/src/ci_jobs.rs`; the classifier's path rules live once in
`scripts/ci-changes.sh` (ticket 3991), sourced by
`.github/workflows/changes.yml` and `scripts/ci-reuse.sh`.

Blocked by 3905: once a run on `main` is never cancelled, a job this
ticket wrongly skips on a PR still runs on the push to `main` and fails
there. That is the net that makes skipping safe.

**Either order with 3508:** if 3508 is done, its weekly budget measures
`main`'s push runs, which still run every job, so nothing changes there;
if not, nothing to do either (3508's *Out* line about closures now names
this ticket).

**Either order with 3553:** if 3553 is done, the `eval` job's scoping it
adds becomes this ticket's `builds:` row for `eval` (keep 3553's paths as
path roots); if not, give `eval` the row `builds: ["shuyi-cli"]` and
3553 refines it.

**Either order with 3908:** if 3908 is done, the `sound` output it narrows
stays the gate of the sound jobs and those jobs get no `builds:` row
(they are listed as `sound` jobs); if not, the same: this ticket leaves
`sound` alone.

**Either order with 4204:** if 4204 is done, move its changed-crates
closure into the module this ticket adds (`crates/xtask/src/ci_closure.rs`)
and have `api` read it; if not, 4204 reuses this module.

**From 4236 (done, ADR-0243):** `scripts/ci-changes.sh` classes as `code`
what `shuyi`'s build embeds and the other crates' tests read
(`site/content/learn/`, `site/data/how-do-i.toml`, `THIRD_PARTY_ASSETS.md`,
`.claude/settings.json`): carry them into the `paths` list of each job that
builds `shuyi-cli`, and point `ci_reuse.rs`'s guard
(`the_paths_the_crates_name_are_code`) at this ticket's table. xtask's
tests now run in their own job, `xtask-tests`, on every push; `test` and
`coverage` pass `--exclude xtask`, so an xtask-only change already needs
`xtask-tests` alone of the test jobs.

## Nick input

None.

## Scope

**In:**
- A closure from `cargo metadata` (all features, not `--no-deps`): each
  changed path maps to its workspace crate, and the changed crates'
  reverse-dependency closure (normal, build and dev edges) is the set of
  crates a job may need to rebuild.
- `tools/ci-jobs.ron` gains, per code job, `builds: [<crate roots>]`,
  `paths: [<path roots>]` (for `templates/`, `skills/`, `site/tutorial/`
  and the like) and `xtask: [<subcommands it runs>]`.
- `cargo xtask ci-jobs --select <base> <head>` prints the jobs to run;
  `changes.yml` emits them as a `jobs` output (JSON list), and each code
  job's `if:` reads `contains(fromJSON(needs.changes.outputs.jobs), '<job>')`.
- Push events (and `workflow_dispatch`) run every job, as now.
- **First cut, in the same PR:** an xtask-only diff runs `lint`,
  `clippy`, `test` (ubuntu and windows legs), `checks`, `tickets`, `site`,
  `crew`, and every job whose `xtask:` list holds a subcommand whose module
  changed.

**Out (do not do):**
- The macOS leg's own rule: 4202 (done).
- The `api` job's per-crate listing: 4204.
- The sound filter: 3908.
- Changing what any job checks.

**From 4202 (done):** the `test` job's macOS leg is picked inside its matrix by `needs.changes.outputs.macos` (and not `sound`), not by the job's `if:`. When this ticket's selection lands, the `macos` output (with the scripts that leg runs before its tests, 4243) becomes the `test (macos)` row's rule, and `cargo xtask check-workflows`' rule 6 (ADR-0239) must still count at most one macOS runner on a pull request.

**Estimated size:** about 1,400 lines (code 800, tests 480, docs 120).

**Split:** past 900 lines, split off the general closure (steps 4-6) into a
new ticket and land the xtask-only first cut (steps 1-3 and 7-8) alone.

## Implementation steps

1. `crates/xtask/src/ci_closure.rs`: `fn changed_crates(files: &[String],
   meta: &Metadata) -> BTreeSet<String>` (a path under a crate's
   manifest folder is that crate; `Cargo.lock`, `Cargo.toml`,
   `rust-toolchain.toml`, `.cargo/**` and `.github/workflows/ci.yml` mean
   "everything") and `fn reverse_closure(changed, meta) ->
   BTreeSet<String>` over every dependency kind and every feature.
2. Extend `tools/ci-jobs.ron`'s row type in `crates/xtask/src/ci_jobs.rs`
   with `builds`, `paths` and `xtask` (all `#[serde(default)]`); fill them
   for every job that gates on `code`.
3. The xtask-only rule: a diff whose changed crates are only `xtask`
   selects the first-cut list above plus each job whose `xtask:` names a
   subcommand whose `crates/xtask/src/<module>.rs` (or folder) changed.
4. The general rule: a job runs when its `builds:` roots' dependency
   closure meets the changed crates, or a changed path starts with one of
   its `paths:`, or "everything" was set.
5. `cargo xtask ci-jobs --select <base> <head>` prints the selected jobs,
   one per line, and `--json` the list.
6. `.github/workflows/changes.yml`: a step builds the light xtask (3963's
   `xtask-process` if done, else `cargo xtask`), runs `--select`, and
   sets `outputs.jobs`; on `push` it sets the full list.
7. Each code job's `if:` in `ci.yml` reads the `jobs` output instead of
   `code`; `ci-result` still treats a skipped job as passing.
8. `ci-jobs --check` fails a code job without a `builds:` or `paths:` row,
   and a job whose steps run `cargo xtask <X>` while its row lacks `X`.

## Acceptance criteria

- [ ] On a PR that changes only `crates/xtask/src/gates.rs`, CI starts
      exactly the first-cut jobs plus the jobs whose `xtask:` lists `gates`
      (checked on the PR itself, and listed in the completion notes).
- [ ] On a push to `main`, every job runs (the `jobs` output is the full
      list).
- [ ] **Guard:** `cargo xtask ci-jobs --check` fails a code job with no
      `builds:`/`paths:` row and a job running `cargo xtask X` whose row
      lacks `X` (fixture tests for both).
- [ ] **Guard:** a test replays the file lists of the last 50 commits on
      `main` (read with `git log --name-only` in the test, or a recorded
      fixture of them) and fails if a job whose roots' closure, computed
      from `cargo metadata`, contains a changed crate is not selected.
- [ ] The job-minutes of an xtask-only PR, before and after, are written
      in the completion notes (from the jobs API, `gh run view --json
      jobs`): measured on this PR and on one earlier xtask-only PR.
- [ ] ADR-0188 is amended (or a new ADR written with `write-adr`) for the
      `builds:` rows and the selection rule.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `changed_crates` and `reverse_closure` over a fixture metadata
  (a leaf crate, a crate reached only by a dev edge, a feature-gated edge,
  `Cargo.lock` meaning everything).
- Unit: the xtask-only first cut, and a `crates/core` diff selecting every
  job that builds a crate depending on `shuyi-core`.
- Replay: the last 50 `main` commits, as the guard says.

## Completion notes

*(Filled in by the session that completes the ticket.)*

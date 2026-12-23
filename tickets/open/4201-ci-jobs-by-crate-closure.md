---
id: "4201"
title: "A pull request that changes only xtask's code and its data files skips the CI jobs that can't see it"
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

# 4201 — A pull request that changes only xtask's code and its data files skips the CI jobs that can't see it

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

One bit decides almost every CI job: `code`. `ci_classify`
(`scripts/ci-changes.sh`) sets it for any path under `crates/`,
`crates/xtask` included, and nearly every job of
`.github/workflows/ci.yml` is gated on `needs.changes.outputs.code ==
'true'` and nothing finer. So a pull request that edits only
`crates/xtask/src/` exports Hello, Grid three times, builds every example
for the web and runs the bench. None of those can see the change.

**How often.** Over the last 400 first-parent commits of `main`, 262
non-bot commits change code (counted by the audit, 2026-12-22):

| What the commit changes | Commits | Share |
| ----------------------- | ------- | ----- |
| `crates/xtask` as its only code | 14 | 5% |
| `crates/xtask` with `tools/`, `scripts/` or `.github/` | 55 | 21% |

So the rule must cover xtask's data files too, or it almost never fires.

**What it saves.** The jobs below that run no xtask add up to about 117
of 388 job-minutes, 30%: the longest time of each over four runs of
2026-12-22, against those runs' mean total. The real saving is lower, as
these are longest times.

**Why not a table of crates per job.** This ticket first planned a
reverse-dependency closure: each job lists the crates it builds, and runs
when a changed crate is among them. Most jobs run `cargo shuyi`, so
their closure holds `shuyi-cli` and nearly every crate. Only a few small
jobs would skip more. It also needs an xtask built inside `changes`,
which every job waits for: `changes` takes 7 seconds today, and
`tickets`, which builds the light xtask, 105 (`tools/ci-jobs.ron`).

**Why `test` still runs.** It excludes xtask (`ci.yml:225`), but it reads
xtask's files all the same:

- its Ubuntu leg runs the engine lint, `cargo run -p shuyi-cli -- lint`,
  over all of `crates` (the root `shuyi.ron`);
- `crates/cli/src/test_exe_guard.rs` and `test_port_guard.rs` scan every
  crate's tests (`ROOTS`);
- `crates/cli/src/contract/codes/tests.rs:115` walks every folder of
  `crates/`;
- `crates/cli/src/contract/changes/tests.rs:439` reads a snapshot of
  xtask's.

**Either order with 3508:** if 3508 is done, its weekly budget (or the
ticket it split that into) measures pull requests' runs by group, the
xtask-only ones among them: give that group's numbers before and after in
the completion notes, and lower its ceiling; if not, nothing to do (3508's
*Out* line about closures names this ticket).

`main`'s runs are never cancelled (3905, done) and run every job, so a
job wrongly skipped on a pull request still fails there.

Amended 2026-12-22 (audit): the crate closure is dropped, the cut is one
classifier output that covers xtask's data files, `test` stays, and the
shares are recounted.

## Nick input

None.

## Scope

**In:**
- **One output, `engine`,** in `ci_classify`. It is true for every path
  that sets `code`, but:
  - `crates/xtask/src/*`;
  - the files directly under `tools/` that only xtask reads
    (`tools/ci-jobs.ron`, `tools/flaky.ron`, `tools/layers.ron` and the
    like), each listed by name.

  A path nobody listed sets `engine`. So do `crates/xtask/Cargo.toml`,
  `Cargo.lock` and every workflow.
- **The jobs gated on it:** `msrv`, `wasm`, `export`, `export-web`,
  `export-linux`, `render`, `web-render`, `mcp-client`, `determinism`,
  `bench` and `tutorial`. Their `if:` reads `code == 'true' && engine ==
  'true'`. `code` stays in it because `check-workflows`' rule 5
  (`SKIPS_ON_REUSE`, `crates/xtask/src/workflows/reuse.rs:38`) looks for
  that exact term.
- **Every other job keeps its gate.** They run a `cargo xtask` command, or
  read xtask's code: `clippy`, `test`, `codeql`, `mutants` (xtask isn't
  excluded from either) and `coverage`, whose scan takes xtask's lcov.
  `coverage` then has no JS figure from `web-render` on such a pull
  request. It already goes on without one (`continue-on-error`).
- `engine` is `true` on every event but a pull request where nothing is
  reused, and `false` on a reuse, as `code` is.

**Out (do not do):**
- Reusing a run on a docs-only push to `main` (4260 does it). Such a push
  then skips these jobs by `code`.
- The closure by crate. If one is wanted later, its ticket measures first
  what it saves beyond this one.
- Dropping `test` for these pull requests: the lint step and the four
  tests above would have to move first.
- The `eval` job's own inputs (3553 does it), the `api` job's crates (4204
  does it) and the sound filter (3908 does it).
- Changing what any job checks.

**Estimated size:** about 350 lines (code 120, tests 180, docs 50).

## Implementation steps

1. In `scripts/ci-changes.sh`, start `engine=false`. In the `case` that
   sets `code`, add a first arm for the listed paths (`class=code;
   code=true`), and set `engine=true` in the two arms that set `code`
   today. A `*` in a `case` also matches `/`, so `tools/*.ron` would take
   `tools/sound-parity/*.ron` too: list the names. For each name, grep
   the crates (but xtask), the examples and the gated jobs' steps: a file
   one of them reads isn't listed.
2. In `.github/workflows/changes.yml`, add the output in all four places
   the others have, and a paragraph in the header.
3. In `ci.yml`, change the eleven `if:`s. `bench` needs both exports and
   has the same gate, so it never waits for a skipped one.
4. In `crates/xtask/src/gates.rs`, the gates of those jobs take
   `Filter::Output("engine")`, and its tests that list the classifier's
   outputs learn the new one.
5. Add the check below to `cargo xtask check-workflows`.
6. Amend ADR-0188 with the output and why it isn't a closure. ADR-0243's
   last consequence names a per-job table of this ticket's: correct it.

## Acceptance criteria

- [ ] On a pull request that changes only `crates/xtask/src/` and a
      ticket, the eleven jobs are skipped, every other job runs as before,
      and `ci-result` passes. The completion notes name the run.
- [ ] A change to `crates/xtask/Cargo.toml`, to `ci.yml`, or to a file
      under `tools/` that isn't listed sets `engine`.
- [ ] On a push to `main` that reuses no run, `engine` is `true`.
- [ ] **Guard:** `check-workflows` fails a job gated on `engine` that runs
      a `cargo xtask` command, in `ci.yml` or in a workflow it calls (the
      parser is `reuse.rs`' `xtask_commands`), or that names a listed
      path. A fixture for each.
- [ ] `cargo xtask check-workflows` and `cargo xtask ci-jobs --check` pass.
- [ ] The job-minutes of one such pull request, before and after, are in
      the completion notes (`gh run view --json jobs`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`gates.rs`' `classify` over the script): an xtask source alone, a
  listed data file, an unlisted one, xtask's manifest, xtask with a
  ticket, and xtask with a file of `crates/core`.
- Unit: the guard's fixtures.

## Completion notes

*(Filled in by the session that completes the ticket.)*

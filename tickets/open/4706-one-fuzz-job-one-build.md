---
id: "4706"
title: "One fuzz job builds the fuzz crate once and runs its targets side by side, instead of a job and a build for each target"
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

# 4706 — One fuzz job builds the fuzz crate once and runs its targets side by side

## Context

From the audit of 2026-12-22. `.github/workflows/fuzz.yml:68-71` is a
matrix of one job for each target: `formats`, `pack`, `script` and
`net_messages`. All four are thin wrappers in one package with one
dependency list (`fuzz/Cargo.toml`), so each job builds the same engine
crates with the sanitizer. Each also installs two toolchains and
cargo-fuzz, checks the crate's format and runs cargo-deny on the same
manifest.

In the one run of the audit's sample that fuzzed, the jobs took 5.6, 5.2,
4.3 and 4.3 minutes (19.4). Their `Fuzz` steps took 4.8, 4.4, 3.6 and 3.5
(16.3), and only one minute of each is fuzzing on a pull request
(`SECONDS_TO_RUN`). So about 12 minutes is most likely the same build
four times; the step's log splits it. The cache rarely helps: 3965 found
the key a run saved on 2026-12-13 gone eight hours later.

The jobs run on each pull request that changes `crates/assets`, `core`,
`script` or `net`, `fuzz/`, `Cargo.lock`, `deny.toml` or a workflow they
depend on (`scripts/ci-changes.sh:27`). 2648 adds a fifth target, which
would be a fifth build.

The gain is runners and minutes: an estimated 6 to 7 job-minutes on one
runner against 19.4 on four. No pull request gets faster, as the job ends
about when the slowest leg does today.

ADR-0188 already did this for the tutorial's legs. ADR-0172 §1 says "a
job per target", which an ADR amends.

## Nick input

None.

## Scope

**In:**
- `fuzz.yml` has one job, with the targets in one list in one place.
- One build of every target, then all of them at once, each with its own
  log, corpus and artifact folder. A crash in one stops no other, and the
  job fails naming every target that crashed.
- The weekly run does the same with 900 seconds, then minimizes and saves
  each corpus under today's keys (`fuzz-corpus-<target>-…`), so the
  corpora already kept are still read.
- An ADR amending ADR-0172 §1; `docs/formats.md`'s *Fuzzing* where it
  says how the job runs; the `fuzz` row of `tools/ci-jobs.ron` (228 s).
- **Either order with 2648:** if 2648 is done, its fuzz target joins the
  list; if not, nothing to do (2648 adds it).

**Out (do not do):**
- What a target does, its limits, or the nightly.
- The room wire's target: 2648. The `formats` dictionary: 3833.
- Whether the fuzz cache is kept: 3965.

**Estimated size:** about 220 lines (workflow and script 140, tests 40,
docs 40).

## Implementation steps

1. Read the last run's `Fuzz` step logs and split each into build and
   fuzzing time. When the build is under half of it, close the ticket
   with the numbers.
2. Move the per-target work into `scripts/fuzz-targets.sh`, whose list of
   targets is the only one: `seed` (the workflow's `case` as it is),
   `run` and `minimize`. `run` calls `cargo +"$FUZZ_TOOLCHAIN" fuzz build`
   once with no target (it builds them all), starts `fuzz run <target>`
   in the background for each with its log in a file, waits for each pid,
   prints each log in a `::group::`, and exits 1 with the names of those
   that failed.
3. The workflow: one job. The corpus restore and save steps take a path
   and a key for each target, so they are a step for each. The crash
   upload takes `fuzz/artifacts/` whole.
4. `minimize` keeps the check for `Failed to minimize corpus`
   (`fuzz.yml:159-173`) for each target. A corpus whose target crashed or
   failed to minimize isn't saved; the others are.
5. **Memory.** Four processes at `-rss_limit_mb=2048` hold 8 GiB at the
   worst; `mutants.yml:40` gives the runner 16 GB. Five fit too. Say in
   the script how many run at once, and why.
6. Compare each target's executions in 60 seconds with the run before
   (libFuzzer prints them), and watch for inputs that hit the 10-second
   timeout only because four run at once.

## Acceptance criteria

- [ ] The pull request's own run has one `fuzz` job that compiles each
      dependency once (its log), and the notes give its minutes and each
      target's executions, before and after. Target: 8 minutes or less.
- [ ] A dispatched run (900 seconds each) ends inside the 45-minute
      timeout and saves four corpora; or the notes give the timeout
      chosen and why.
- [ ] A planted panic in one driver, on a scratch branch, fails the job
      naming that target, the other three finish, and its input is
      uploaded (the run's link in the notes).
- [ ] Guard: an `xtask` test fails when the script's list and the
      `[[bin]]` names of `fuzz/Cargo.toml` differ, so a new target can't
      be left out.
- [ ] `cargo xtask ci-jobs --check`, `check-workflows` and zizmor pass.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the script's targets against `fuzz/Cargo.toml`.
- Integration: the pull request's run, a dispatched run, and the planted
  crash.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

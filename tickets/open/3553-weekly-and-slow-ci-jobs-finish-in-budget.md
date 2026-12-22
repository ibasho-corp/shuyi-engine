---
id: "3553"
title: "CI's weekly and slow jobs finish and stay in budget: the full mutation run, eval, fast gates' times, and `crash --symbols` off by default"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3553 — CI's weekly and slow jobs finish and stay in budget

## Context

The retro of engine PRs #489–#680 (2026-11-28) found CI's cost rising
and some of its runs never giving an answer. Each finding was checked
again on 2026-11-28 at `b5f697ce`:

- **The weekly full mutation run has never finished.** The scheduled
  `Mutants` runs of 10-26, 11-02, 11-09, 11-16 and 11-23 (runs
  40317288002, 41457897390, 42635879034, 43882860291, 45219503819) all
  failed. In each, two of the four `mutants (full, shard N)` jobs were
  cancelled at GitHub's 6-hour limit ("The job has exceeded the maximum
  execution time of 6h0m0s"), and the other two failed after 20 minutes
  to 5.5 hours with "The hosted runner lost communication with the
  server", which GitHub gives for a runner starved of memory or disk.
  `gh api repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs` lists them.
  In `.github/workflows/mutants.yml`:
  - the `weekly-baseline`, `weekly` (line 259) and `weekly-adapters`
    jobs have no `timeout-minutes`; the diff jobs have 15, 30 and 90;
  - `weekly` runs `cargo mutants --shard N/4 --baseline=skip` with
    `cargo test`, no `--timeout` and the default sharding, while the
    diff shards (line 159) use `--sharding round-robin`,
    `--test-tool=nextest` (which stops at the first failing test) and
    `--timeout 720`;
  - the mutants step has `continue-on-error: true`, and nothing reads
    the shards' `mutants.out` afterwards: a missed mutant is seen by no
    one.

  **The audit of 2026-12-21** looked again: none of its 8 scheduled runs
  since 26 October succeeded (5 failed, 3 were cancelled). One shard of
  the four, in run 50816324553, listed 13,008 mutants, so the whole run
  is about 52,000. At the diff shards' speed that is an estimated 185 to
  300 hours of runners, so no count of shards finishes it each week on
  GitHub's Free plan.
- **Coverage turned `main` red for reasons outside the code** (a
  corrupt `.profraw`, a SonarCloud outage). That part moved to 3910 (the
  retro of PRs #720–#830, 2026-12-04, saw it twice more on `main`),
  which this ticket no longer touches.
- **`eval` runs on every code change.** The `eval` job (`ci.yml:937`,
  ticket 3421, #555) reads `needs.changes.outputs.code`. It took 8
  minutes when it landed and 14–20 minutes in the runs of 2026-11-28
  (46177333059: 14; 46180238562: 15; 46188375013: 20), the third
  longest after `web-render` and Windows `test`. It grades the eval's
  references (`evals/tasks`, `crates/xtask/src/eval/`) on games built
  from the template, so only a game's inputs, the references and its
  runner change its answer.
- **The fast gates' seconds are missing from the PR bodies of
  #657–#680.** The retro read this as `gates --fast` no longer printing
  them. That is wrong: `gates::summary` (`crates/xtask/src/gates.rs:861`)
  still writes `passed (N s)` and the reason for each gate not needed,
  and #640's body has them. The later bodies were retyped by hand (#680's
  table has `passed` and `not needed` with no reason, and a header the
  code doesn't write). The `run-gates` skill says to paste the block
  (line 29), and nothing makes that easy or checks it.
- **`shuyi crash --symbols` grew every game's tools.** #637 (ticket
  3441) added `addr2line` to `crates/cli/Cargo.toml` (line 103) with no
  feature, and with it `gimli`, `object`, `memmap2`, `typed-arena`,
  `stable_deref_trait`, `rustc-demangle`, `ruzstd` and `twox-hash`.
  `tools/compile-budget.ron`'s `dependencies` went 143 → 149 (3423) →
  150 (2349) → 159 (3441) between 2026-11-25 and 11-27. These crates
  are in the game's tools only (`tools = ["dep:shuyi-cli"]` in the
  template's `crates/game/Cargo.toml.tmpl:28`), so they don't make a
  shipped game bigger; they make every game's tool build compile nine
  crates few games use. `shuyi-cli` already puts such a command behind
  an off-by-default feature: `corners` (ticket 2259), whose command
  without the feature says how to turn it on (`crates/cli/src/lib.rs:781`).
  This follows AGENTS.md rule 13 and ADR-0049's dependency count.

Nick's decision of 2026-11-28: `main` gets no required checks day to
day. Nothing here changes that, or the workflows' `concurrency`: 3905
(the retro of 2026-12-04) makes every push to `main` finish its run.

**Either order with 4201:** if 4201 is done, this ticket's `eval` scoping becomes the `eval` row's path roots in `tools/ci-jobs.ron`; if not, 4201 gives `eval` a `builds:` row and keeps these paths.

**Either order with 4206:** if 4206 is done, the weekly jobs here are left out of its critical-path ceiling (they run on schedule); if not, nothing to do.

## Nick input

None.

## Scope

**In:**
- **(a) The weekly mutation run finishes.** A `timeout-minutes` on
  `weekly-baseline`, `weekly` and `weekly-adapters`; `weekly` sharded
  round-robin over nextest with a fixed `--timeout`, as the diff shards
  are, over as many shards as keep each one well inside its timeout; a
  `weekly-result` job that reads every shard's `mutants.out` and opens
  or updates one GitHub issue labelled `mutants` with each missed and
  timed-out mutant, as `security.yml` does for `advisory`.
- **(b)** moved to 3910: a corrupt `.profraw` or a SonarCloud outage
  no longer fails `coverage`.
- **(c) `eval` runs when its inputs change.** A new output, `eval`, set
  by `ci_classify` in `scripts/ci-changes.sh`, where every path rule is
  since 3991 (`changes.yml` only declares the output and passes it on): a game's inputs (the paths `builds_a_game` reads), `evals/`,
  `crates/xtask/src/eval.rs` and `crates/xtask/src/eval/`, the modules
  the eval calls (`script.rs`, `script/`, `skills.rs`, `skills/` in
  `crates/xtask/src/`), `crates/xtask/src/main.rs`, which dispatches
  `eval-reference`, and the workflows. True on every event but a pull request, as `code` is. The
  `eval` job and its gate in `gates.rs` read it.
- **(d) The fast gates' block reaches the PR as printed.** `cargo xtask
  gates` writes its summary block to `target/gates/summary.md` too, and
  the `run-gates` and `work-ticket` skills say to paste that file
  unedited.
- **(e) `crash --symbols` is a feature, off by default.** `addr2line`
  becomes optional behind a `symbols` feature of `shuyi-cli`. Without
  it, `crash --symbols` answers an error that names the feature and the
  line to add to the game's dependency on `shuyi-cli`; `crash` without
  `--symbols` works as before. `tools/compile-budget.ron`'s
  `dependencies` comes back to 150. No public type changes; the
  `crash` operation's schema is the same.
- **Either order with 2887:** if 2887 is done, the PR that makes the
  weekly full mutation run finish also changes that README section's
  line about it (it now finishes, with a link to the run); if not,
  nothing to do (2887 writes the line as it then stands).

**Out (do not do):**
- Required checks (Nick, 2026-11-28), and the workflows'
  `concurrency`: 3905.
- The `coverage` job and the SonarCloud scan: 3910 (and 3909 for the
  job graph). **Either order with 3910:** if 3910 is done, nothing to do;
  if not, nothing to do either (3910 does it all).
- Timeouts on the other workflows' jobs, the cache policy and the
  weekly CI budget: 3508. **Either order with 3508:** if 3508 is done,
  `check-workflows` already requires a timeout of 1 to 120 minutes on
  every weekly job: keep each shard within it, and lower it if step 3's
  measure allows; if not, set the timeouts here, within 1 to 120
  minutes, and 3508 keeps them (its "`mutants.yml`'s stay").
- The diff run's verdict and its summary of missed mutants: 2055.
  **Either order with 2055:** if 2055 is done, the weekly issue lists
  the missed mutants with 2055's lines (file, line, replacement),
  through the same script or function; if not, write that listing here
  as a function the diff aggregator can call, and 2055 uses it for its
  summary.
- Making `mutants.yml` a workflow a game calls: 3547. It keeps what this
  ticket writes in the weekly jobs, as it keeps the rest of the job
  graph; nothing is left to it.
- The `shuyi-contract` split and the size ratchet: 3517.
  **Either order with 3517:** if 3517 is done, `crash.rs` is in
  `shuyi-contract`: the `symbols` feature and the optional `addr2line`
  go there, and `shuyi-cli` gets `symbols = ["shuyi-contract/symbols"]`
  so a game names one crate; if not, put them on `shuyi-cli`, and 3517
  moves them with `crash.rs` and keeps the forwarding feature.
- How the eval's job runs once it runs (its legs, the plain templates'
  checks): 3924 (done). `eval` is a matrix of three legs (`shard: [1, 2,
  3]`): put the `if:` on `needs.changes.outputs.eval` on the matrix job.
- Changing what the eval grades, or what the weekly run mutates
  (`.cargo/mutants.toml`).
- A check of PR bodies against the printed block.
- A Windows PDB reader for `crash` (3441's *Out*).

**Estimated size:** about 1,000 lines (code 420, tests 320, workflows
and docs 260).

**Split:** first, split off (a), the weekly mutation run (steps 1 to 3, its
criteria and tests, and the clauses with 2887, 2055, 3508, 4206 and 3547),
into a new ticket, and take it out of this one. That ticket starts from
the audit's numbers above: it mutates a part of the crates each week, or
turns the weekly schedule off and leaves the pull requests' own run, which
stays. Then, past 900 lines, split off (e), steps 10–12 (the `symbols`
feature), into a new ticket.

## Implementation steps

1. **Measure the weekly run.** Dispatch `mutants.yml` on this ticket's
   branch with step 2's changes and a provisional 16 shards (GitHub's
   Free plan runs 20 jobs at once). From each shard's
   `mutants.out/outcomes.json`, take the mutants' count and durations.
   Pick the shard count that puts the slowest shard under 60 minutes,
   and put the table (shards, mutants, slowest shard, total) in the
   completion notes.
2. **`mutants.yml`'s weekly jobs.** `weekly-baseline`: `timeout-minutes:
   30`. Today it only lists the mutants (`--baseline=run --list`, which
   runs no test), and the shards skip the baseline, so nothing checks the
   unmutated tree. A new `weekly-unmutated` job runs the suite once
   unmutated, beside the shards (not before them, so the shards don't
   wait): `cargo nextest run --workspace --exclude shuyi-app --profile
   mutants`, as the PR's `baseline` job does, with `timeout-minutes:
   60`. `weekly`: the matrix from step 1's count, `--sharding
   round-robin`, `--test-tool=nextest` with `NEXTEST_PROFILE: mutants`
   (as `weekly-adapters` does, and like it the job installs
   `cargo-nextest` beside `cargo-mutants`), an explicit `--timeout` (start at the
   diff shards' 720; lower it to three times the slowest test binary's
   time step 1 measured, if that is less), and `timeout-minutes: 120`.
   `weekly-adapters`: `timeout-minutes: 30`. If step 1 shows a shard
   losing its runner again, log `df -h` and `free -m` before and after
   the run in that shard and say what was found in the notes.
3. **`weekly-result`.** A job that `needs: [weekly, weekly-adapters,
   weekly-unmutated]`. If `weekly-unmutated` failed, it fails too and
   leaves the open issue as it is: a mutant "caught" by a broken suite
   says nothing. It runs under
   `if: ${{ !cancelled() && (github.event_name == 'schedule' ||
   github.event_name == 'workflow_dispatch') }}` (so a pull request's
   skipped weekly jobs never report), `permissions: issues: write` (only it),
   `timeout-minutes: 10`. It downloads every `mutants-weekly-*` artifact
   and lists each `MISSED` and `TIMEOUT` mutant (file, line, the
   replacement) and each shard that didn't conclude. If there are any,
   it opens an issue labelled `mutants` titled `Weekly mutation run:
   N missed`, or comments on the open one with the run's link, as
   `security.yml` lines 38–44 do; its body says that the session that
   picks it up writes a ticket (`write-ticket`). With none, it closes an
   open one with a comment. The listing is a function (see the 2055
   clause), with a test over a fixture `outcomes.json`.
4. (Coverage: moved to 3910.)
5. (Sonar: moved to 3910.)
6. **The `eval` output.** In `scripts/ci-changes.sh`, `ci_classify` sets
   `eval` beside `crates` and `sound` (false first, then its arms), and
   `changes.yml` declares it (its description, the outputs of `detect` and
   of `workflow_call`, true on other events). The paths are `builds_a_game`'s
   (`GAME_FOLDERS`, `GAME_FILES`, and `crates/*` but not
   `crates/xtask/*`, as `builds_a_game` leaves xtask out), `evals/*`,
   `crates/xtask/src/eval.rs`, `crates/xtask/src/eval/*`,
   `crates/xtask/src/script.rs`, `crates/xtask/src/script/*`,
   `crates/xtask/src/skills.rs`, `crates/xtask/src/skills/*`,
   `crates/xtask/src/main.rs`, `scripts/setup-linux.sh` (the eval
   container runs it),
   `.github/workflows/ci.yml` and `.github/workflows/changes.yml`: in
   the `case`, an arm for the eval runner's files sets `eval=true`, then
   an arm `crates/xtask/*` sets nothing, before the arm holding
   `crates/*`, so `crates/xtask/src/tickets.rs` skips `eval`. The
   `eval` job's `if:` reads `needs.changes.outputs.eval`, and its gate
   in `gates.rs` takes `Filter::Output("eval")`. A test checks that every
   path `builds_a_game` is true for (its table test's paths) classes as
   `eval`, so the two lists stay one.
7. **The summary file.** `gates::run` writes the block it prints to
   `target/gates/summary.md` (create the folder), whatever the outcome,
   and prints its path on stderr after the block.
8. **The skills.** `run-gates` (line 29): paste
   `target/gates/summary.md` into the PR's body as it is; `work-ticket`
   §6 the same. Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
9. **Docs for (a) and (c).** `ci-changes.sh`'s header comment for `eval`; a
   line in `run-gates`' *Mutation testing* for the weekly run and its
   issue, and what a session does with a `mutants` issue (writes a
   ticket from it).
10. **The feature.** In `crates/cli/Cargo.toml`, `addr2line` gets
    `optional = true` and a feature `symbols = ["dep:addr2line"]` with a
    comment as `corners` has; the dev-dependencies stay. In
    `crates/cli/src/contract/crash.rs`, `mod symbols` and the code that
    names frames are `#[cfg(feature = "symbols")]`. Without the feature,
    `crash` with `--symbols` answers an error whose message is "crash:
    this program is built without shuyi-cli's `symbols` feature: turn it
    on in the game's dependency on shuyi-cli (features = [\"symbols\"])",
    under a problem code: reuse one that fits from
    `crates/cli/src/contract/codes.rs`, or add one with its page, as the
    codes' table asks. The `crash` tests that read DWARF are
    `#[cfg(feature = "symbols")]`. CI runs no job with `--all-features`,
    so the workspace's `clippy` step (`ci.yml:55`) and the `test` job's
    `cargo test` gain `--features shuyi-cli/symbols`, and the symbol code
    stays built and tested; a test without the feature covers the error.
11. **The budget.** `cargo xtask compile-times --budget` on a new
    `blank` game: its dependency count is 150; `tools/compile-budget.ron`
    gets 150, its comment saying `shuyi crash --symbols` is behind the
    `symbols` feature (this ticket).
12. **Docs for (e).** Where `--symbols` is documented today
    (`docs/crash-reports.md`, `docs/contract.md`,
    `skills/shuyi-debug-replay/SKILL.md`,
    `site/content/learn/book/targets-and-export.md`) says how to turn
    the feature on; `shuyi --help`'s `crash` line (`crates/cli/src/lib.rs:168`)
    says "(with the `symbols` feature)".

## Acceptance criteria

- [ ] A `workflow_dispatch` run of `mutants.yml` on the branch concludes
      every weekly job within its timeout; its link and step 1's table
      are in the notes.
- [ ] Every job of `mutants.yml` has a `timeout-minutes` from 1 to 120.
- [ ] `weekly-result` opens a `mutants` issue for a fixture with a
      missed mutant, comments on an open one, and closes it for a run
      with none (the function's tests; one real run in the notes).
- [ ] When `weekly-unmutated` fails, `weekly-result` fails and leaves
      the open `mutants` issue unchanged (the function's tests).
- [ ] A pull request that changes only `site/`, `docs/` or
      `crates/xtask/src/tickets.rs` skips `eval`; one that changes
      `templates/`, `evals/`, `crates/core/` or
      `crates/xtask/src/script.rs` runs it, and so does one that
      changes only `crates/xtask/src/main.rs`, and one that changes only
      `scripts/setup-linux.sh` (classifier tests).
- [ ] `cargo xtask gates --fast` writes `target/gates/summary.md`, equal
      to the block it printed (a test of `run` or `summary`).
- [ ] `cargo tree -p shuyi-cli -e normal` has no `addr2line`; with
      `--features symbols` it has.
- [ ] Without the feature, `shuyi crash <report> --symbols <file>` fails
      with the message naming the feature, and `shuyi crash <report>`
      works as before (tests).
- [ ] `tools/compile-budget.ron`'s `dependencies` is 150, and CI's
      `compile-times` job passes on it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the missed-mutant listing over a fixture `outcomes.json` (missed,
  timeout, caught, unviable) and the issue's text.
- Unit (`gates.rs`): `ci_classify`'s `eval` arm; every
  `builds_a_game` path classes as `eval`; the summary file equals the
  printed block.
- Unit (`shuyi-cli`): `crash --symbols` without the feature; the
  existing symbol tests under the feature.
- Integration: the dispatched weekly run (in the notes).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

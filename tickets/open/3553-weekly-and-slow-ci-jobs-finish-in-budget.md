---
id: "3553"
title: "CI's weekly full mutation run is off, `eval` runs only when its inputs change, the gates' summary is pasted as printed, and `crash --symbols` is off by default"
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

# 3553 — CI's weekly full mutation run is off, and the slow jobs stay in budget

## Context

The retro of engine PRs #489–#680 (2026-11-28) found CI's cost rising
and some of its runs never giving an answer. The audits of 2026-12-21
and 2026-12-22 checked each finding again:

- **The weekly full mutation run has never finished, and can't.** None
  of the scheduled `Mutants` runs since 26 October succeeded: shards were
  cancelled at GitHub's 6-hour limit or lost their runner (`gh api
  repos/ibasho-corp/shuyi-engine/actions/runs/<id>/jobs`). One shard of
  the four, in run 50816324553, listed 13,008 mutants, so the whole run is
  about 52,000. At the diff shards' speed that is an estimated 185 to 300
  runner hours, so no count of shards finishes it each week on GitHub's
  Free plan. It costs up to 24 runner hours a week (4 shards x 6 hours).
  Nobody reads what it does find: the mutants step of `weekly` and
  `weekly-adapters` in `.github/workflows/mutants.yml` has
  `continue-on-error: true`, and nothing opens their `mutants.out`.
- **Coverage turned `main` red for reasons outside the code.** That part
  moved to 3910.
- **`eval` runs on every code change.** The `eval` job (`ci.yml:1588`,
  ticket 3421, #555) reads `needs.changes.outputs.code`. It took 8
  minutes when it landed and 14–20 minutes in the runs of 2026-11-28
  (46177333059: 14; 46180238562: 15; 46188375013: 20); since 3924 it is
  three legs. It grades the eval's references (`evals/tasks`,
  `crates/xtask/src/eval/`) on games built from the template, so only a
  game's inputs, the references and its runner change its answer.
- **The fast gates' seconds are missing from the PR bodies of
  #657–#680.** `gates::summary` (`crates/xtask/src/gates.rs:1111`) writes
  `passed (N s)` and the reason for each gate not needed. The bodies were
  retyped by hand. The `run-gates` skill says to paste the block, and
  nothing makes that easy.
- **`shuyi crash --symbols` grew every game's tools.** #637 (ticket
  3441) added `addr2line` to `crates/cli/Cargo.toml` (line 135) with no
  feature. Eight crates in a new game's tree come with it alone:
  `addr2line`, `gimli`, `object` 0.40, `memmap2`, `typed-arena`,
  `rustc-demangle`, `ruzstd` and `twox-hash`. (`stable_deref_trait` came
  with it too, but `yoke` needs it since 3804.) They are in the game's
  tools only (`tools = ["dep:shuyi-cli"]` in the template's
  `crates/game/Cargo.toml.tmpl`), so a shipped game is no bigger; every
  game's tool build compiles eight crates few games use. `shuyi-cli`
  already puts such a command behind an off-by-default feature:
  `corners` (ticket 2259), whose command without the feature says how to
  turn it on (`crates/cli/src/lib.rs:1037`). This follows AGENTS.md rule
  13 and ADR-0049's dependency count.

Nick's decision of 2026-11-28: `main` gets no required checks day to
day. Nothing here changes that, or the workflows' `concurrency`.

**Either order with 4206:** if 4206 is done, nothing changes in its critical-path ceiling: the jobs deleted here never ran on a pull request; if not, nothing to do.

Amended 2026-12-22 (audit): the weekly full mutation run is deleted
instead of made to finish, and `dependencies` falls by the crates only
`addr2line` brings (225 to 217) instead of to 150.

## Nick input

None.

## Scope

**In:**
- **(a) The weekly full mutation run goes.** `mutants.yml` loses its
  `weekly-baseline`, `weekly` and `weekly-adapters` jobs and its
  `schedule` and `workflow_dispatch` triggers, which would then start
  nothing. A pull request's run over its diff stays as it is, the sound
  adapters' job included. Nothing that works is lost. A wider sweep, if
  one is wanted, is a new ticket that names the crates.
- **The two caches only those jobs saved.** `pr` and `adapters` restore
  the shared keys `mutants` and `mutants-adapters`, which the weekly jobs
  alone could save (ADR-0207 §3). With no writer they restore nothing, so
  their rust-cache steps go too. 3965 found those keys missing on
  2026-12-14, so the shards build cold today already.
- **(c) `eval` runs when its inputs change.** A new output, `eval`, set
  by `ci_classify` in `scripts/ci-changes.sh`, where every path rule is
  since 3991 (`changes.yml` only declares the output and passes it on): a
  game's inputs (the paths `builds_a_game` reads), `evals/`,
  `crates/xtask/src/eval.rs` and `crates/xtask/src/eval/`, the modules
  the eval calls (`script.rs`, `script/`, `skills.rs`, `skills/` in
  `crates/xtask/src/`), `crates/xtask/src/main.rs`, which dispatches
  `eval-reference`, and the workflows. True on every event but a pull
  request, as `code` is. The `eval` job and its gate in `gates.rs` read
  it.
- **(d) The fast gates' block reaches the PR as printed.** `cargo xtask
  gates` writes its summary block to `target/gates/summary.md` too, and
  the `run-gates` and `work-ticket` skills say to paste that file
  unedited.
- **(e) `crash --symbols` is a feature, off by default.** `addr2line`
  becomes optional behind a `symbols` feature of `shuyi-cli`. Without
  it, `crash --symbols` answers an error that names the feature and the
  line to add to the game's dependency on `shuyi-cli`; `crash` without
  `--symbols` works as before. `tools/compile-budget.ron`'s
  `dependencies` falls by the crates only `addr2line` brings: 225 to 217,
  read from `Cargo.lock` on 2026-12-22. The job's own count decides. No
  public type changes; the `crash` operation's schema is the same.
- **Either order with 2887:** if 2887 is done, this PR changes the line
  about the weekly full mutation run in `docs/repository.md`'s section
  *How the code is made and checked*: there is none, and each pull
  request's diff is mutated; if not, nothing to do (2887 writes the line
  as it then stands).

**Out (do not do):**
- Required checks (Nick, 2026-11-28), and the workflows'
  `concurrency`.
- The `coverage` job and the SonarCloud scan: 3910 (and 3909 for the
  job graph). **Either order with 3910:** if 3910 is done, nothing to do;
  if not, nothing to do either (3910 does it all).
- Timeouts on the workflows' jobs, the cache policy and the weekly CI
  budget (3508 does them). It finds no weekly mutation job to time.
- Every other cache key (3965 does them).
- The diff run's verdict and its summary of missed mutants (2055 does
  them). There is no weekly listing to share.
- Making `mutants.yml` a workflow a game calls (3547, done). From it: the
  weekly jobs read the caller's inputs, and the sound-parity test counts
  `(7, 2)` lists and runs, so without the two weekly lists and one
  `--features` run it counts `(5, 1)`, not step 1's `(4, 1)`.
- The `shuyi-contract` split and the size ratchet: 3517.
  **Either order with 3517:** if 3517 is done, `crash.rs` is in
  `shuyi-contract`: the `symbols` feature and the optional `addr2line`
  go there, and `shuyi-cli` gets `symbols = ["shuyi-contract/symbols"]`
  so a game names one crate; if not, put them on `shuyi-cli`, and 3517
  moves them with `crash.rs` and keeps the forwarding feature.
- How the eval's job runs once it runs (its legs, the plain templates'
  checks): 3924 (done).
- Changing what the eval grades, or what is mutated
  (`.cargo/mutants.toml`).
- A check of PR bodies against the printed block.
- A Windows PDB reader for `crash` (3441's *Out*).

**Estimated size:** about 700 lines (code 280, tests 210, workflows and
docs 210, about 100 of them the deleted jobs).

**Split:** past 900 lines, split off (e), steps 6 to 8 (the `symbols`
feature), into a new ticket.

## Implementation steps

1. **Delete the weekly run.** The three jobs, the two triggers and the
   two rust-cache steps in `mutants.yml`, with the comments that name
   them. The test in `crates/xtask/src/sound_parity/tests.rs` that reads
   the file (`(lists, runs) == (6, 2)`, line 1963) counts two lists and
   one `--features` run fewer: `(4, 1)`. ADR-0207 §3 names the two shared
   keys as today's pairs: change it as `write-adr` says.
2. **The `eval` output.** In `scripts/ci-changes.sh`, `ci_classify` sets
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
   `eval` matrix job's `if:` reads `needs.changes.outputs.eval`, and its
   gate in `gates.rs` takes `Filter::Output("eval")`. A test checks that
   every path `builds_a_game` is true for (its table test's paths) classes
   as `eval`, so the two lists stay one.
3. **The summary file.** `gates::run` writes the block it prints to
   `target/gates/summary.md` (create the folder), whatever the outcome,
   and prints its path on stderr after the block.
4. **The skills.** `run-gates` (lines 22 and 138): paste
   `target/gates/summary.md` into the PR's body as it is; `work-ticket`
   §6 the same. Run `pwsh -File scripts/sync-agent-skills.ps1 -Check`.
5. **Docs for (c).** `ci-changes.sh`'s and `changes.yml`'s header
   comments for `eval`.
6. **The feature.** In `crates/cli/Cargo.toml`, `addr2line` gets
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
   so the workspace's `clippy` step (`ci.yml:128`) and the `test` job's
   nextest run (`ci.yml:225`) gain `--features shuyi-cli/symbols`, and
   the symbol code stays built and tested; a test without the feature
   covers the error.
7. **The budget.** `cargo xtask compile-times --budget` on a new
   `blank` game counts the crates. `tools/compile-budget.ron` gets that
   number (217 expected), its comment naming the crates that went and
   saying `shuyi crash --symbols` is behind the `symbols` feature (this
   ticket).
8. **Docs for (e).** Where `--symbols` is documented today
   (`docs/crash-reports.md`, `docs/contract.md`,
   `skills/shuyi-debug-replay/SKILL.md`,
   `site/content/learn/book/targets-and-export.md`) says how to turn
   the feature on; `shuyi --help`'s `crash` line (`crates/cli/src/lib.rs:214`)
   says "(with the `symbols` feature)".

## Acceptance criteria

- [ ] `mutants.yml` has no `schedule`, no `workflow_dispatch` and no job
      whose name starts with `weekly`, and `rg -n "shared-key: mutants"
      .github/workflows` finds nothing.
- [ ] This PR's own `mutants` run has the diff jobs it had before
      (`plan`, `baseline`, the shards, `mutants (diff)`).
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
- [ ] `tools/compile-budget.ron`'s `dependencies` is the count CI's
      `compile-times` job measures, lower than before by the crates only
      `addr2line` brought.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`gates.rs`): `ci_classify`'s `eval` arm; every
  `builds_a_game` path classes as `eval`; the summary file equals the
  printed block.
- Unit (`shuyi-cli`): `crash --symbols` without the feature; the
  existing symbol tests under the feature.
- `sound_parity/tests.rs`'s test over `mutants.yml`, with its new counts.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

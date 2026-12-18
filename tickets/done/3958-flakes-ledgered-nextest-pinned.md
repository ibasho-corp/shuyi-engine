---
id: "3958"
title: "A failure that passes on a plain re-run is in the flaky ledger with its fix ticket, and CI's nextest is pinned at the version the ledger's parser reads"
type: infra
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 3958 — A failure that passes on a plain re-run is in the flaky ledger with its fix ticket, and CI's nextest is pinned

## Context

The retro of PRs #838–#941 (2026-12-05 to 2026-12-14) found flakes
re-run by hand and never written down. Each fact below was checked again
on 2026-12-14 at `18d91cffd`.

- **The ledger is empty.** `tools/flaky.ron` has `entries: [ ]`. Its
  header, and the `run-gates` skill's *When CI fails but local passes*,
  ask for an entry and a ticket at a flake's second sighting.
- **Twenty PR runs failed, then passed on a plain re-run.** Of the runs
  in `gh api repos/ibasho-corp/shuyi-engine/actions/runs/<id>` with
  `run_attempt` 2 or more, these 20 had a failed attempt 1 and a
  successful last attempt: 49198236046, 49186178773, 49174838642,
  49172779803, 49155368669, 49154914838, 49145139646, 49143118047,
  49086979282, 49075225528, 48916695438, 48887649850, 48854251082,
  48738866202, 48738083687, 48737817762, 48728582916, 48717782882,
  47491814199, 47457909805. Nineteen were re-run by `Zafnok` (the run's
  `triggering_actor`), one by `github-actions[bot]`. `flaky-rerun.yml`
  re-ran none of them, as no cell was listed.
- **The flakes behind them, each unledgered:**

  | Flake | Where | Runs (attempt 1 unless said) | Fix ticket |
  | --- | --- | --- | --- |
  | `coverage`'s merge refuses a corrupt `.profraw` ("invalid instrumentation profile data (file header is corrupt)") | `coverage`, step `Generate coverage report` | `main` 48989152658, 49138905302; PRs 49154914838, 48854251082, 48738083687, 47457909805, 47507048999, 49174868937 (attempt 2) | 3910 |
  | `compile-times`' ratio over its budget | `compile-times / compile-times (windows-latest)`: 1.491 (`main` 49156628795), 1.502 (49086979282), 1.599 (48916695438), against 1.480; `(ubuntu-latest)`: 1.409 (49198236046) against 1.400 | as listed | 3968 |
  | The Windows sound gate's runner is lost: the job hangs in `Move the default endpoint while music streams` until "The hosted runner lost communication with the server", about 72 minutes after it started | `sound-parity / sound-parity-windows` | `main` 49006521848; PRs 49143118047, 48887649850 | 4009 (done) |
  | `audio::in_house::tests::a_track_run_dry_by_a_burst_of_the_mix_is_heard_again` panics at `crates/app/src/audio/in_house/tests.rs:233`, "the burst ran its ring dry: the case is the one meant" | `sound-parity / sound-macos (macos-15-intel)`, step `The output and the backend, on this architecture` | `main` 49006521848 | none |
  | `contract::attach::serve::tests::through_the_bridge_attach_gets_what_a_direct_link_gets`: its second `attach` reached the bridge before the test's page dialed back in (`SH3006`), as #929's body says | `test (windows-latest)` | 49186178773 | none |
  | The judge's cell `linux-in-house old-new:latency_ms`, "median ratio 0.640, spread 0.055, 9 pairs"; 0.643 to 0.654 in 3999's calibrations, against 0.64 (Linux's sound unchanged by 3999) | `sound-parity / sound-parity`, step `The gate` | 49174838642; calibration runs 49726412012 (job 1 of 17) and 49859477896 (jobs 1, 4, 6 and 10 of 20) | 3385 |

  The other re-run failures (`skills (1/3)`, `tutorial (2/2)`, `bench`,
  `test (ubuntu-latest)`, `tickets`, `export (macos)`, a second
  `test (windows-latest)`, and the `Set up Linux` apt failure 3952 fixed)
  were not looked at; step 6 reads them all.
- **Why nothing was ledgered.** A first sighting lives only in a PR's
  body ("Re-run by hand"), and the next session to see the same failure
  never reads that body. The rule asks a session to know it is the second
  to see a flake, and nothing tells it. A rule in a skill is not a guard
  (AGENTS.md rule 14): this ticket adds a check that counts the
  sightings.
- **Two flakes the ledger can't name today.** A cell is `Job`, `Test` or
  `Matrix` (`crates/xtask/src/flaky.rs:86-99`). The corrupt profile is a
  line in a log: a `Job("coverage")` cell would re-run a real failure of
  `coverage` too, which is why 3910 left the ledger alone. The Windows
  hang leaves no log at all: `gh api
  repos/ibasho-corp/shuyi-engine/actions/jobs/150735486931/logs` answers
  `BlobNotFound`, and the job's only trace is its steps (the hung one's
  `conclusion` is null) and the annotation.
- **nextest is unpinned.** `ci.yml:137-139` installs `tool:
  cargo-nextest` with `taiki-e/install-action`, which takes the newest
  release; `mutants.yml:145`, `:173`, `:237` and `:361` do the same.
  `flaky.rs:314-329` reads nextest's human-readable status words "as
  nextest 0.9.152 gives" them. CI got 0.9.152 on 2026-12-14 (job
  151332074837: "cargo-nextest 0.9.152"), so the two agree only until the
  next release.
- **The `ci` profile's override names its tests verbatim**
  (`.config/nextest.toml`, the `hello-grid-build` group, ticket 3925):
  `test(=mcp::an_agent_starts_hello_grid_steps_into_the_stage_and_looks_at_it)`,
  `test(/^preview::a_visitor_plays_hello_grid_/)` and
  `test(=builds::the_workspaces_games_build_their_tools_from_its_test_build)`.
  A filter that matches no test is no error to nextest, so a renamed
  test leaves the group silently and runs beside the others again. All
  three match today (`crates/cli/tests/it/mcp.rs:130`,
  `preview.rs:51` and `:122`, `builds.rs:94`).

The ledger and its re-run are ticket 2064's. ADR-0206 put CI's `test`
job on nextest (3925).

**Either order with 3910:** if 3910 is done, `coverage` drops a corrupt
profile itself: write no `coverage` entry and no `Log` cell (step 1's
`Log` and step 7's first row go). If not, add both, and 3910's PR
removes the entry.

**Either order with 3968:** if 3968 is done, `compile-times` fails only
past its own noise: write no `compile-times` entry. If not, add the two
legs' entries naming 3968, and 3968's PR removes them.

**Either order with 3385:** if 3385 is done, the Linux in-house latency cell passes at its rule: write no entry for it. If not, add its `Matrix(platform: "linux-in-house", check: "old-new:latency_ms")` entry naming 3385, and 3385's PR removes it.

**From 3990 (done):** the Windows tests run in two legs, `test
(windows-latest, 1/2)` and `test (windows-latest, 2/2)`: write the
`Test` row with the leg its test runs in (`cargo nextest list
--partition hash:M/2` on Windows names it).

## Nick input

None.

## Open questions

- Q1 [fact] Is 3910 done, so `coverage` drops a corrupt profile itself? | default: no |
  settled by doc: tickets/open/3910-coverage-drops-corrupt-profiles.md on `origin/main` (2026-12-17): the `Log` cell and the `coverage` entry are written
- Q2 [fact] Is 3968 done? | default: no | settled by doc: tickets/open/3968-compile-times-noise-missed-weekly.md on `origin/main` (2026-12-17): both `compile-times` entries are written
- Q3 [fact] Has the Windows sound gate's lost runner a fix ticket since 2026-12-14? | default: no |
  settled by doc: 4009 (done 2026-12-16: Scream's shared work item killed the VM; `UseIVSHMEM`, and the step's `timeout-minutes: 5`): no entry and no new ticket
- Q4 [fact] Which Windows leg runs the attach test? | default: 1/2 | settled by doc: job 154101452359's log (run 49993145551, `test (windows-latest, 1/2)`) lists it as PASS
- Q5 [fact] Does `calibrate.yml` read `flaky-failures.sh`'s `jobs.json`? | default: no |
  settled by doc: .github/workflows/calibrate.yml:126 writes its own `{name, conclusion}` list; a test reads it with steps beside
- Q6 [fact] Is block 39 free for the fix tickets? | default: no | settled by doc: tickets/README.md:54 (`39xx` filled on 2026-12-16, `42xx` continues it): 4223, 4224 and 4226
- Q7 [technical] How do the summary's run links name the repository? | default: a `--repo` flag |
  settled by agent: step 5, `flaky sightings --repo`, which the workflow passes `$GITHUB_REPOSITORY`
- Q8 [technical] Where does `NEXTEST` live, read by a test alone? | default: `#[cfg(test)]` in flaky.rs |
  settled by agent: step 3; a `pub` constant no build reads fails clippy's dead code

## Scope

**In:**
- **Two new cells** (only `Step` if 3910 is done: the clause) in `tools/flaky.ron`: `Log(job, text)`, a failure of
  that job whose log holds a line containing `text` and reports no failed
  test; `Step(job, step)`, a failure of that job in that step: its first
  step whose conclusion is `failure`, or, with none, its first step with
  no conclusion (the runner was lost, or the job was cancelled in it).
- **The sightings check.** `cargo xtask flaky sightings` reads the runs
  of CI from the last 14 days whose first attempt failed and whose last
  attempt passed, works out each failed job's cell, and lists every cell
  seen in two runs or more that the ledger doesn't list. A weekly
  workflow keeps one open issue labelled `flaky` with that list, and
  closes it when the list is empty.
- **The entries.** One for each flake of the Context's table (with the
  3910 and 3968 clauses), each with its fix ticket. The flakes with none
  get one, written in this PR (`write-ticket`), one ticket per cause.
- **A ticket-only PR may write `tools/flaky.ron`**, so the session that
  works a `flaky` issue files the fix ticket and its entry in one PR:
  `TICKET_ONLY_PATHS` (`crates/xtask/src/tickets/pr.rs:29`) gains it.
- **nextest pinned** at one version in every workflow that installs it,
  named by a constant in `flaky.rs` that a test holds the workflows to.
- **The `ci` profile's named tests exist**, held by a test.
- The docs: `run-gates`' *When CI fails but local passes*,
  `tools/flaky.ron`'s header, `tickets/README.md`'s and `write-ticket`'s
  ticket-only paths, the docs map's row for the ledger.
- What changes for a game: nothing. No public API changes; xtask and the
  workflows are the engine's own.

**Out (do not do):**
- Fixing any flake: each entry's ticket does. A flake whose fix is
  found while measuring it still goes to its ticket.
- Re-running a flake more than once, or retrying inside a job: the
  ledger's one re-run stays as 2064 made it.
- Local sightings in the ledger, and the list of tests that time the
  machine: 3579.
- Timeouts on CI's jobs: 3508.
- Moving the hello-grid tests' group to a filter that needs no names.

**Estimated size:** about 1,200 lines (code 450, tests 500, workflows
and docs 250).

**Split:** past 1,000 lines, split off steps 5 and 6 (the sightings
check and its workflow) into a new ticket.

## Implementation steps

1. **The cells** (`crates/xtask/src/flaky.rs`). `Cell` gains
   `Log { job: String, text: String }` and `Step { job: String, step:
   String }`, with their `Display` (`log line \`{text}\` of \`{job}\``,
   `step \`{step}\` of \`{job}\``) and `parse`'s checks (a non-empty
   `text` and `step`). `JobRecord` gains `steps: Vec<StepRecord>` (each
   `name` and `conclusion: Option<String>`, `#[serde(default)]`), and
   `Job` gains `log: String` (empty without one) and `failed_step:
   Option<String>`: the first step whose conclusion is `failure`, else
   the first with none (a `skipped` step is neither: a test takes a list
   of `success`, `skipped`, `failure` and null steps). `explain` keeps
   its order (a `Job` entry, a
   matrix job's cells, the failed tests) and then, for a job whose log
   names no failed test, takes a `Log` entry of that job whose `text`
   the log contains, then a `Step` entry of that job naming
   `failed_step`. The unmatched reason names the step:
   "no failed test in its log, and no entry for its step `<step>`".
2. **The facts** (`scripts/flaky-failures.sh`). Its `jq` keeps each
   job's `steps` (`{name, conclusion}`) in `all.json` and in each record.
   `calibrate.yml`'s summary reads the same `jobs.json`: run `flaky
   calibration` on a fixture with steps and check it still reads.
3. **nextest pinned.** A `pub const NEXTEST: &str = "0.9.152";` in
   `flaky.rs`, which the doc comment above `NEXTEST_FAILURES` names. Every
   `tool:` line of `taiki-e/install-action` that names `cargo-nextest`
   names `cargo-nextest@0.9.152` (`ci.yml:139`; `mutants.yml:145`,
   `:173`, `:237`, `:361`, where it shares the line with
   `cargo-mutants`). A test in `crates/xtask/src/flaky/tests.rs` reads
   every `*.yml` under `.github/workflows/` and fails, naming file and
   line, on a `cargo-nextest` with no `@` or another version; its message
   says to read nextest's `reporter/displayer/imp.rs` at the new version
   against `NEXTEST_FAILURES` and `SIGNALS` before moving the constant.
4. **The `ci` profile's names.** A second test reads
   `.config/nextest.toml` (the `toml` crate xtask has), and for each
   `[[profile.*.overrides]]` filter with `binary_id(shuyi-cli::it)`,
   checks that each `test(=a::b)` has a `fn b` in
   `crates/cli/tests/it/a.rs`, and each `test(/^a::prefix/)` a `fn`
   starting with `prefix` there. The filter is nextest's own language,
   not TOML: read `binary_id(…)` and `test(…)` out of the string by
   hand. Another binary id, or another form of `test(…)`, fails the test
   with "teach this test the filter", so a new override is checked too.
5. **The sightings** (`flaky.rs`, `flaky sightings --runs <dir> --days
   <n> --summary <file>`). `<dir>` holds one folder per run,
   `<run id>/jobs.json`, written by `flaky-failures.sh` for attempt 1.
   For each run, each failed job but `ci-result` gives its cells: a
   matrix job's failed cells, else its failed tests, else `Step(job,
   failed_step)` (a job with no step facts gives `Job(job)`). A cell the
   ledger lists by any entry that explains it in `explain` is listed;
   the rest are counted by run. It writes a Markdown list to
   `--summary`: each unlisted cell seen in two runs or more, with its
   runs' links, first; then the cells seen once, under their own
   heading. It exits 1 when the first list isn't empty. Its runner of
   `gh` is a closure, as `ci_jobs.rs`' `Gh` is, so the tests use
   fixtures.
6. **The workflow** `.github/workflows/flaky-sightings.yml`: weekly
   (`cron: "17 5 * * 1"`) and `workflow_dispatch`, `permissions: {}` at
   the top, one job with `actions: read`, `contents: read`, `issues:
   write`, a `timeout-minutes`, pinned actions and `persist-credentials:
   false`. A step lists CI's runs of the last 14 days with
   `run_attempt` above 1 and `conclusion` `success` (`gh api
   "repos/$GITHUB_REPOSITORY/actions/workflows/ci.yml/runs?created=>=<date>"
   --paginate`), keeps those whose attempt 1 concluded `failure`, and
   runs `flaky-failures.sh <run> 1 <dir>/<run>` for each. Then `cargo
   xtask flaky sightings`. On exit 1 it opens one issue labelled `flaky`
   with the summary as its body, or edits the open one's body; on 0 it
   closes an open one with a comment. The issue's body ends: "Work it
   with a ticket-only PR: a fix ticket for each cause and its entry in
   `tools/flaky.ron` (the run-gates skill, *When CI fails but local
   passes*)." GitHub dispatches only a workflow that is on the default
   branch, so the PR can't dispatch the new file: give it a
   `pull_request` trigger on its own paths (the workflow,
   `scripts/flaky-failures.sh`, `crates/xtask/src/flaky.rs`) that runs
   everything but the issue's step, as `crew-watch.yml`'s `dry-run` job
   does (`if: github.event_name == 'pull_request'`), with `issues:
   write` only on the scheduled job. Put the PR run's summary in the
   completion notes.
7. **The entries.** In `tools/flaky.ron`, each with `seen` (its first
   run's date), and `rate` and `runs` from CI's history: `failed` is the
   attempt-1 failures counted in the Context's table (more if step 6's
   run finds more), `runs` the attempts of runs where the job ran in the
   same days (`gh api …/actions/runs/<id>/attempts/<n>/jobs`), and the
   failing runs' ids in `runs`:
   - `Log(job: "coverage", text: "invalid instrumentation profile
     data")`, ticket 3910 (see the clause);
   - `Job("compile-times / compile-times (windows-latest)")` and
     `Job("compile-times / compile-times (ubuntu-latest)")`, ticket 3968
     (see the clause);
   - no entry for the Windows sound gate's lost runner: 4009 fixed it
     (Q3), and a sighting since would come back through step 6;
   - `Test(job: "sound-parity / sound-macos (macos-15-intel)", name:
     "audio::in_house::tests::a_track_run_dry_by_a_burst_of_the_mix_is_heard_again")`,
     and the same test in `sound-parity / sound-parity-windows`, seen in
     run 1 of calibration 50160650942 (4045's notes): ticket 4223;
   - `Test(job: "test (windows-latest, 1/2)", name:
     "contract::attach::serve::tests::through_the_bridge_attach_gets_what_a_direct_link_gets")`
     (Q4): ticket 4224;
   - `Matrix(platform: "linux-in-house", check: "old-new:latency_ms")`:
     ticket 3385 (PR #1041), which explains the Linux latency's drift;
   - and each cell step 6's run lists as seen twice.

   The tests' and the cell's rows, and any from step 6, name fix tickets
   written in this PR with `next-id` (block `42`, Q6): one per cause,
   with this table's runs as their evidence. Check each new ticket's
   `blocked_by` and either-order clauses with `cargo xtask tickets doubt
   <id>`.
8. **The ticket-only paths.** `TICKET_ONLY_PATHS` gains
   `"tools/flaky.ron"`; its tests in `pr.rs` (`in_paths`, and the local
   `t<NNNN>-` branch case) cover it. `tickets/README.md`'s *Pull
   requests* row and `write-ticket`'s *A ticket-only PR* name it.
9. **The docs.** `tools/flaky.ron`'s header: the new cells, and that
   the weekly sightings check finds a second sighting. `run-gates`' *When
   CI fails but local passes*: the `flaky` issue and how it is worked;
   a re-run by hand still goes in the PR's body. `docs/README.md`'s row
   for the ledger: the sightings check beside the lint. Then `pwsh -File
   scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [x] `explain` matches a `Log` entry on a failed job whose log holds the
      text and no failed test, and not on one whose log also names a
      failed test (only if 3910 isn't done: with it, no `Log` cell is
      written, as the clause says); a `Step` entry on a job failed in that step, and on
      one whose step never finished; neither on another job or step
      (unit tests over fixtures).
- [x] `flaky rerun` on the `jobs.json` of run 49143118047's attempt 1
      (as a fixture, its steps from the jobs API) decides a re-run with
      a `Step` entry for its lost step (step 7's plan before 4009 fixed
      that flake, Q3), and decides none without it.
- [x] Guard: `flaky sightings` over fixture runs lists an unlisted cell
      seen in two runs and exits 1; with that cell listed it exits 0; a
      cell seen once is reported and doesn't fail.
- [x] `flaky-sightings.yml`'s dry run ran on the PR and touched no issue
      (link and summary in the notes); zizmor, `cargo xtask check-pins`
      and `cargo xtask check-workflows` pass it.
- [x] Guard: the nextest pin test fails on a workflow line `tool:
      cargo-nextest` or `cargo-nextest@0.9.153`, and passes on the
      repository.
- [x] Guard: the `ci` profile test fails on a fixture override naming a
      test that doesn't exist, and passes on the repository.
- [x] `tools/flaky.ron` holds step 7's entries; `cargo xtask ticket-lint`
      passes, each entry naming an open ticket.
- [x] A ticket-only PR that changes `tools/flaky.ron` passes the
      `tickets` job's title check (a test in `pr.rs`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`flaky/tests.rs`): the new cells' `parse` and `explain` (`Step`
  alone if 3910 is done); a
  `Step` from a record whose step concluded `failure`, and from one
  whose step has no conclusion; `sightings` over fixture folders; the
  nextest pin over the repository's workflows and a failing fixture; the
  `ci` profile's names over the repository and a failing fixture.
- Unit (`tickets/pr.rs`): `tools/flaky.ron` is a ticket-only path.
- Integration: the PR's `pull_request` dry run of `flaky-sightings.yml`
  (step 6); GitHub can't dispatch it before it is on `main`.

## Completion notes

**What was done.**

- `tools/flaky.ron` gains two cells (`crates/xtask/src/flaky.rs`):
  `Log(job, text)`, a failure of the job whose log holds a line with the
  text and names no failed test, and `Step(job, step)`, a failure in that
  step: its first step that failed, else its first with no conclusion (a
  lost runner). `explain` tries them after a job's failed tests, and the
  unmatched reason names the step.
- `scripts/flaky-failures.sh` keeps each job's steps in `jobs.json`.
- nextest is pinned at 0.9.152 on every `taiki-e/install-action` line that
  installs it (`ci.yml`, four in `mutants.yml`); `NEXTEST` in `flaky.rs`
  names it, and `every_workflow_installs_the_nextest_the_ledgers_parser_reads`
  holds the workflows to it and says what to read before moving it.
- `the_ci_profiles_overrides_name_tests_that_exist` reads
  `.config/nextest.toml`'s overrides and finds each named test's `fn`; a
  filter it can't read asks to be taught.
- `cargo xtask flaky sightings` lists each cell no entry lists, seen in
  the first attempts of two runs or more that passed on a re-run, then
  those seen once, and exits 1 on the first list. `flaky-sightings.yml`
  runs it each Monday through `scripts/flaky-sightings.sh` and keeps one
  issue labelled `flaky`; a PR that changes it runs it as a dry run, with
  a token that can't write an issue.
- Fourteen entries in `tools/flaky.ron` (below), with three fix tickets
  written here: 4223 (the in-house dry-ring test, in three jobs), 4224
  (the attach bridge's test), 4226 (CI's downloads of crates and of Rust
  on a runner's network blip). The Linux in-house latency cell names
  3385, written in #1041, which explains its drift from 0.42–0.51 at 3032
  to 0.640–0.654 against its 0.64. This PR merges after #1041: the ledger
  lint needs 3385 open on `main`.
- `tools/flaky.ron` is a ticket-only path (`TICKET_ONLY_PATHS`), with the
  docs: the ledger's header, run-gates' *When CI fails but local passes*,
  `tickets/README.md`'s *Pull requests*, `write-ticket`'s *A ticket-only
  PR*, the docs map's row, and `usage.txt`.

**The sightings over CI's history.** CI's runs of 2026-12-03 to 17: 1,597,
of which 48 passed on a re-run after a failed first attempt. With the
entries, `flaky sightings` over them lists three cells seen twice, each
fixed after its runs, so no entry can name it (the lint holds an entry's
ticket open): `Move the default endpoint while music streams` of
`sound-parity-windows` (4009, last seen 2026-12-16 09:19, merged 19:05),
`Record both backends` of `sound-parity-macos` (4045), and `Set up Linux`
of `tutorial (2/2)` (3952). They leave the 14 days by 2026-12-30, so the
first weekly issues will list them; run-gates says to leave such a cell.
**The PR's dry run** (https://github.com/ibasho-corp/shuyi-engine/actions/runs/50232484414,
`dry run` passed, `sightings` skipped): 44 runs of the 14 days to
2026-12-18 whose first attempt failed, "3 cells failed in two runs or
more and aren't in tools/flaky.ron", and "dry run: would write … to a new
issue labelled flaky": no issue touched (`APPLY=false`, an `issues: read`
token). It said each of five jobs had no log (HTTP 404: lost runners'),
where the old script said nothing. The three are the cells above, the
run's summary page lists them.

The entries' rates count those first attempts against the attempts in
which the job ran in the same days (the ledger's comment says how).

**Deviations:**

- **Every coloured log was lost** (found here): `gh api …/logs` refuses a
  response with terminal escape sequences unless given
  `--allow-escape-sequences`, and CI's logs are coloured
  (`CARGO_TERM_COLOR: always`). `flaky-failures.sh` swallowed the error,
  so a failed job had no log and no failed test: run 49186178773's re-run
  warned that attempt 1's `test (windows-latest)` "failed with no failed
  test in its log", though its log names the attach test. No `Test` cell
  could have matched in CI. The fetch passes the flag and says a missing
  log; `every_log_fetch_keeps_the_logs_colours` fails on any script or
  workflow that fetches a log without it. The ticket's cells needed it.
- No entry for the Windows sound gate's lost runner: 4009 fixed it after
  the ticket was written (Q3). The fixture test of run 49143118047 brings
  its own `Step` entry.
- The fix tickets are in block 42: 39 filled on 2026-12-16 (Q6).
- The sightings leave out `api` and `tickets`, the jobs that read the PR
  as they run (ADR-0208): the history's two `tickets` sightings were a
  retitle and a reservation fixed between attempts, not flakes.
  `the_jobs_left_out_of_the_sightings_are_the_ones_that_read_the_pr`
  holds the list to `ci.yml`'s jobs that run `scripts/pr-title.sh`.
- `flaky sightings` takes `--repo` for its links (Q7), and runs no `gh`:
  the script fetches, so there is no runner closure to stub.
- `NEXTEST` is a `#[cfg(test)]` constant, not `pub` (Q8).
- The runs are listed a day at a time: the runs API gives at most 1,000 a
  query, and CI made 1,597 in 15 days.
- Entries beyond the table, from the sightings: the dry-ring test in the
  Windows leg and in `sound-parity-windows` (4223), the macOS Intel
  runner's network (4226), and the two Windows tests under the job's name
  before 3990 split it, whose runs stay in the 14 days until 2026-12-30.
- The give-up chain (`tools/sound-parity/footprint.ron`) cuts the sound
  gate's entries as one block, removes the run's fixture and cuts its
  test, and quotes `mutants.yml`'s pinned line.
- Size: 1,360 counted lines. The count passed the ticket's split point
  (1,000) at the commit that finished steps 5 and 6, written and tested,
  so they stay (work-ticket §3); under 1,500, it needs no split.

Guard: the pin test, the `ci` profile test, the log-fetch test and the
`READS_THE_PR` test above, and the weekly sightings for the ledger itself.

No break. Nothing public changed; xtask, the scripts and the workflows are
the engine's own. A search of the game for `flaky.ron` finds nothing, and
for `cargo-nextest` only its own CI's prose.

Book: none, no public API or game-facing behaviour changed.

Skills: none, no schema, template, format or problem code changed.

Nick input: none.

Coordinated: 3385 (#1041 writes 3385 for the Linux latency cell; this PR
drops its own 4225 and 3079's clause for it, names 3385 in the entry, and
lands after #1041).
Coordinated: 3359 (#1042 renames `sound-parity / sound-macos
(macos-15-intel)` to `sound-parity / sound-macos`: whichever PR lands
second renames the job in the two `tools/flaky.ron` entries that name it
and in 4223's and 4226's text).
Coordinated: 3363 (its PR adds and removes its own `tools/flaky.ron`
entry, a nil diff to the file; 4223 doesn't touch `capture.py`).
Coordinated: 3385's work (t3385-linux-latency-cause): if #1044 lands
first, its PR removes the Linux latency entry and its comment line and
keeps the two comments the give-up's Cut is bounded by; if it lands
first, #1044 drops the entry at its merge of main.

Follow-ups: 4223, 4224, 4226

---
id: "3910"
title: "A corrupt `.profraw` or a SonarCloud outage no longer fails `coverage`: the profile is dropped with a warning, the scan warns"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3910 — A corrupt `.profraw` or a SonarCloud outage no longer fails `coverage`

## Context

`coverage`'s `Generate coverage report` step
(`.github/workflows/ci.yml`, `cargo llvm-cov --workspace --exclude
shuyi-app --locked --lcov --output-path lcov.info`) runs the tests and
merges their profiles in one command. When one test process's profile is
cut short, `llvm-profdata` refuses the whole merge:

```text
warning: …/target/llvm-cov-target/shuyi-engine-18981-751731663682445586_0.profraw: invalid instrumentation profile data (file header is corrupt)
error: no profile can be merged
error: failed to merge profile data: process didn't exit successfully: `…/llvm-profdata merge -sparse -f …`
```

Every test passed in those runs. Sightings:

- CI run 45478652526 (2026-11-24, #556's push to `main`);
- CI run 46506870358 (2026-11-30 20:30 UTC, `main`, red until 12-01
  02:26);
- CI run 46795917569 (2026-12-02 02:33 UTC, `main`, red until 04:31);
- PR runs re-run by hand for a `coverage` failure: 47249330131 (third
  attempt) and 46744289261 (second).

**Seen again, 2026-12-05 to 12-14** (the retro of PRs #838–#941): 8
failures, each log holding the warning above (read from `gh api
repos/ibasho-corp/shuyi-engine/actions/runs/<id>/attempts/<n>/logs`):

- `main`: CI runs 48989152658 (2026-12-12) and 49138905302 (2026-12-13).
  In each, `coverage` and `ci-result` were the only failed jobs, so they
  were 2 of the 5 red `main` runs of the window.
- PR runs, attempt 1, each passing on a plain re-run by hand:
  49154914838, 48854251082, 48738083687, 47457909805, 47507048999; and
  49174868937's attempt 2.

Other `coverage` failures of the window were not this: 49145139646
failed in `Set up Linux` (the apt source 3952 fixed), and 48738866202 on
a failed test (`export::launcher::tests::run::with_a_desktop_the_same_words_show_in_zenity`).

Along with it, `coverage`'s `SonarCloud scan` step failed on an outage
of SonarCloud's API in CI run 46180238562 (2026-11-28: `sonar-scanner …
failed with exit code 3`), and `ci-result` failed with it.

**The scan again, 2026-12:** CI run 50723944283 on `main` failed on
`Error during SonarScanner Engine execution`, exit code 3, and `coverage`
and `ci-result` were its only failed jobs. Run 50548109461's `coverage`
job ended on `Action failed: Unexpected HTTP response: 403`, the
scanner's own download (a macOS test failed there too). A step's
`continue-on-error` covers that download as well, so it needs nothing
more.

**It was found before and not fixed.** The retro of 2026-11-28 wrote
both as part (b) of 3553, whose milestone is `After MVP`. 3553 bundles
five unrelated parts, so (b) waited behind the weekly mutation run's
work. The retro of PRs #720–#830 (2026-12-04) found two more red
stretches of `main` from it, about 8 hours in all. `tools/flaky.ron` has
`entries: []`, though its header and the `run-gates` skill (*When CI
fails but local passes*) ask for an entry at the second sighting. No
done ticket fixed it (`tickets/done` holds no `profraw`; 3070 was a
timing test under instrumentation, a different failure). This ticket
takes 3553's (b) on its own and puts the drop and retry in tested code,
so the guard outlives the PR.

**No ledger entry meanwhile.** The PR that files this ticket may only
change `tickets/`. Also, a `Job("coverage")` cell (`crates/xtask/src/flaky.rs:93`)
would re-run any `coverage` failure, a real one too, and the ledger has
no cell for a line in a log. This ticket removes the cause instead.

**From 3958 (done):** `tools/flaky.ron` has a `Log(job: "coverage",
text: "invalid instrumentation profile data")` entry naming this ticket:
remove it in this PR (the ticket lint fails it once this ticket is done),
and keep the `Log` cell kind, which other entries use.

**Either order with 3909:** if 3909 is done, the scan is in the `sonar`
job. Put its `continue-on-error` and its warning step there. If not, put
them on `coverage`'s scan step, and 3909 moves them unchanged.

**Either order with 4252:** if 4252 is done, a scan that fails on the network is also re-run once, and nothing changes here; if not, nothing to do.

**Either order with 3553:** if 3553 is done, nothing to do: its (b) was
moved here before it started. If not, nothing to do either: 3553 no
longer touches `coverage` or the scan (its Out names this ticket).

## Nick input

None.

## Scope

**In:**
- **`cargo xtask coverage-report`**, a new command (`crates/xtask/src/coverage.rs`)
  that the `coverage` job runs after `cargo llvm-cov --no-report
  --workspace --exclude shuyi-app --locked`:
  - It runs `cargo llvm-cov report --lcov --output-path lcov.info`.
  - On failure, it reads the stderr for `llvm-profdata`'s "invalid
    instrumentation profile data" warnings.
  - It deletes each `.profraw` named there, prints `::warning::coverage:
    dropped corrupt profile <file>` for each, and runs the report once
    more.
  - Any other failure, a second failure, or a failure that names no
    profile fails the command, with the tool's output.
- **The scan may fail.** The SonarCloud step gets `id: sonar` and
  `continue-on-error: true`. A following step, `if:
  steps.sonar.outcome == 'failure'`, writes `::warning::SonarCloud scan
  failed` and a line in `$GITHUB_STEP_SUMMARY` with the run's link.
- The `run-gates` skill's *Coverage and SonarCloud* says both.

**Out (do not do):**
- The job graph (`coverage` and `web-render`): 3909.
- The weekly mutation run, `eval`'s filter, the summary file and
  `crash --symbols`: 3553.
- A `tools/flaky.ron` cell for log lines: 3958 (done) added it.

**Estimated size:** about 200 lines, 20 of them the scan's.

**Split:** the scan's half may land first in a PR of its own if the
corrupt-profile command proves long. Then split off that command into a
new ticket, with its flaky entry.

## Implementation steps

Do the scan's part of step 2 first: it is about 20 lines.

1. `crates/xtask/src/coverage.rs`:
   - `corrupt_profiles(stderr: &str) -> Vec<PathBuf>`, which parses the
     warning lines;
   - `run(root, args)`, which runs the report through a runner it is
     handed (a closure or a trait, as `ci_jobs.rs`'s `Gh` is), so tests
     need no `cargo llvm-cov`.

   Register `coverage-report` in `main.rs`, with its usage line.
2. `ci.yml`'s `coverage` job: `Generate coverage report` becomes the two
   steps (`cargo llvm-cov --no-report …`, then `cargo xtask
   coverage-report`). Then the scan's `id`, `continue-on-error` and
   warning step (see the 3909 clause).
3. `gates.rs`'s `coverage` gate text, and the `run-gates` section. Then
   `pwsh -File scripts/sync-agent-skills.ps1`.
4. On the branch, show both paths once, then remove the extra steps:
   - a step that truncates one `.profraw` before `coverage-report` (the
     job warns and passes);
   - a bad `SONAR_HOST_URL` (the job warns and passes).

   Put the run ids in the notes.

## Acceptance criteria

- [ ] Guard: `coverage.rs`'s tests fail if a stderr with the corrupt
      warning (the lines quoted in Context) no longer leads to a drop and
      one retry, or if any other failure passes.
- [ ] A coverage run with a truncated `.profraw` passes with a warning
      naming the file (run id in the notes).
- [ ] A scan with a bad host URL leaves the job green with a warning and a
      summary line (run id in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`coverage.rs`):
  - `corrupt_profiles` on the quoted stderr (one file), on two warnings,
    and on an unrelated error (none);
  - `run` with a runner that fails once with the warning and then
    passes (passes, one warning);
  - one that fails twice (fails);
  - one that fails with another error (fails, nothing deleted).
- Integration: the two branch runs of step 4.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

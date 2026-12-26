---
id: "4252"
title: "A CI job that failed on the network is re-run once, and check-workflows no longer checks each download for its retries"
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

# 4252 — A CI job that failed on the network is re-run once

## Context

A runner sometimes can't reach a server for a few seconds, and the job
fails with nothing wrong in the change. The answer so far was retries on
every download, and a check that no download lacks them. That check grew:
4232, 4233, 4235, 4238 and 4243 each taught it one more command.
`crates/xtask/src/workflows/downloads.rs` is 1,596 lines now, and
`retries.rs` 281. It models how `curl`, `apt-get`, `pip` and Playwright
wait, and follows scripts through their variables to find them.

It still missed failures, and the scripts it asked for brought one. 43 CI
runs on `main` from 2026-12-19 to 12-20 failed at `install-tool.sh
cargo-nextest`, 4233's script, because a macOS runner's `sha256sum`
takes no long option (4243).

CI already has the simpler answer. `.github/workflows/flaky-rerun.yml`
re-runs a failed run's failed jobs once, on the first attempt only.
`cargo xtask flaky rerun` (`crates/xtask/src/flaky.rs`, `judge`) decides,
but it knows only the cells of `tools/flaky.ron` and a job that gave its
runner up (`given_up`, 4234). A network error is neither, so an agent or
Nick re-runs it by hand.

One failed job that `rerun` can't explain stops the whole re-run. So the
list of network errors has to hold every kind seen. The audit of 2026-12-22
read the failed jobs of the 600 newest CI runs, and found two kinds beside a
failed connection:

- run 49897969676, attempts 1 and 2: `templates (blank)` and `templates
  (grid)` failed at `Initialize containers` with `Docker pull failed with
  exit code 1`, and `lint` with `Docker build failed with exit code 1`;
- run 50376803286: `render`'s checkout failed with `RPC failed; curl 56
  GnuTLS recv error (-110)`, `early EOF` and `invalid index-pack output`,
  beside six other jobs, most of them a plain `Failed to connect to`.

`downloads.rs` also holds two tests that have nothing to do with retries.
`the_scripts_the_macos_leg_runs_are_macos_paths` is 4243's guard: a pull
request that changes a script of the macOS test leg runs that leg.
`scripts/ci-changes.sh` names it as what holds its list.
`the_scripts_that_check_a_download_use_the_sha256_script` holds that
`install-tool.sh` and `setup-zola.sh` really check their hash.

**Either order with 2028:** if 2028 is done, its `release-api` job keeps `scripts/install-tool.sh`; if not, 2028 uses that script because it retries and checks the hash, with no rule to hold it.

**Either order with 3590:** if 3590 is done, its loop round the Windows sound driver's download stays; if not, this ticket's list holds that download's `618` line, and 3590 leaves the loop out.

**Either order with 3910:** if 3910 is done, a failed SonarCloud scan no longer fails its job, and the Sonar fixture below stays as a test alone; if not, the re-run covers it until 3910 lands.

**Either order with 4283:** if 4283 is done, read the failed step's lines with `ci_log::failed_step` (`crates/xtask/src/ci_log.rs`); if not, 4283 moves this ticket's reading of them into that module.

Amended 2026-12-22 (audit): container pulls and dropped git fetches joined the list of errors, two tests of `downloads.rs` are kept, and whether rule 8 stays is the worker's choice.

## Nick input

None.

## Scope

**In:**
- **One more reason to re-run.** `flaky rerun` treats a failed job as it
  treats a given-up runner when the job names no failed test and its
  failed step's own log lines hold a known network error. Those are: a
  name that wasn't found (`Could not resolve host`), a connection refused
  or timed out (`Failed to connect to`, `Connection timed out`), a
  dropped git fetch (`RPC failed; curl`), a container that didn't pull
  (`Docker pull failed with exit code`), and an HTTP 403, 429, 5xx or 618
  on a download. `Docker build failed with exit code` can be a real error
  in an action's image, so it counts only when the step's lines name a
  failed connection or a registry's error too. The list is a table of
  patterns with, beside each, the run it was seen in.
- The failed step's lines are those from its `##[group]Run` line to the
  job's `##[error]` line, so an earlier step's recovered retry doesn't
  count. The runner's own steps (`Initialize containers`) may have no such
  line: read a real log first, and find their lines too.
- **A re-run for the network waits five minutes first**, in
  `flaky-rerun.yml`: the Docker outage above failed two attempts in a row.
  A re-run for a listed flake waits for nothing, as today.
- `flaky report` warns with the line, and `flaky sightings` counts these
  jobs apart from the flakes, as it does given-up runners.
- **Rules 7 and 9 of `check-workflows` go**, with their code and tests.
  Rule 10 becomes a text search: no line of a workflow or of a script in
  `scripts/` or `tools/` gives `sha256sum` or its kin a long option,
  `sha256.sh` aside.
- **The two tests above stay**, without `scripts_run`:
  - `the_scripts_the_macos_leg_runs_are_macos_paths` moves beside the
    classifier's other guard, in `ci_reuse.rs`. A text search does: each
    `scripts/<name>.sh` named in a step of the `test` job that can run on
    macOS, or in one of those scripts (`install-tool.sh` sources
    `sha256.sh`), is on the `macos=true` line. The comment in
    `scripts/ci-changes.sh` still names it.
  - The search of `install-tool.sh` and `setup-zola.sh` for a call of
    `check_sha256` moves beside rule 10's.
- **Rule 8 (`install.rs`) is the worker's choice**, and the notes say which
  and why. It guards the same class as rules 7 and 9: a rustup fetch that
  fails on a blip.
  - It may go, about 375 lines more (305 of `install.rs`, about 70 of
    helpers), if the table matches rustup's own failure lines (run
    49488286388). `scripts/install-rust.sh` and every call of it stay.
  - If it stays, it takes the helpers it uses from `retries.rs`
    (`command_words`, `unquoted`, `runs_a_command`).
- The retry flags and `scripts/retry.sh` stay where they are. They cost
  nothing, and save a re-run.
- `AGENTS.md` rule 14 gains one sentence: a failure of a runner or the
  network is guarded by the single re-run, until it is seen often. Tell
  Nick in the notes, as the rule came from their request (3574).
- The docs that name the rules: `workflows.rs`' header, `tools/flaky.ron`'s
  header, and `run-gates`' `reference/ci-fails.md` and `tickets.md`.

**Out (do not do):**
- The other rules: caches, macOS runners and reused results (`macos.rs`,
  `expr.rs`, `reuse.rs`).
- A second re-run, or one of a job with a failed test.

This weakens no gate (`AGENTS.md` rule 6): every job runs the same
checks, and must still pass. What goes is a check of how CI's scripts are
written.

**Estimated size:** about 320 lines added, and about 1,800 removed.

## Implementation steps

1. The table and its match in `flaky.rs`, beside `given_up`, with the
   fixtures.
2. `report`, `sightings`, and the wait in `flaky-rerun.yml`.
3. Move the two tests. Then remove rules 7 and 9, settle rule 8, and write
   rule 10 as a search.
4. `AGENTS.md` (3513's byte budget holds it), the headers and the skill
   pages.

## Acceptance criteria

- [ ] Cut-down logs of CI runs 49198236046 and 49488286388 (4226), of
      #1049's two failed connections (4232) and of the SonarCloud 403
      (50548109461) each get one re-run. A log GitHub no longer keeps is
      written from the lines its ticket quotes.
- [ ] The failed jobs of run 50376803286, `render` among them, and of run
      49897969676's first attempt are re-run (`failed`), as fixtures. A
      `Docker build failed` with no connection error beside it is not.
- [ ] The same line beside a failed test gets no re-run, and so does one
      in a step that passed.
- [ ] A job that fails on the network twice stays red.
- [ ] `downloads.rs` and `retries.rs` are gone, and `check-workflows`
      still fails `sha256sum --check` in a script (a test).
- [ ] Guard: `the_scripts_the_macos_leg_runs_are_macos_paths` still fails
      when `scripts/sha256.sh` is taken off the `macos=true` line, and
      `scripts/ci-changes.sh` names it.
- [ ] The notes give the lines added and removed.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the fixtures above, through `judge`, and `sightings` over one of
  them.
- Unit: rule 10's search on a bad line and on `scripts/sha256.sh`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

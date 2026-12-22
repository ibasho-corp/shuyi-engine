---
id: "4252"
title: "A CI job that failed on the network is re-run once, and check-workflows stops reading shell commands"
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

**Either order with 2028:** if 2028 is done, its `release-api` job keeps `scripts/install-tool.sh`; if not, 2028 uses that script because it retries and checks the hash, with no rule to hold it.

**Either order with 3590:** if 3590 is done, its loop round the Windows sound driver's download stays; if not, this ticket's list holds that download's `618` line, and 3590 leaves the loop out.

**Either order with 3910:** if 3910 is done, a failed SonarCloud scan no longer fails its job, and the Sonar fixture below stays as a test alone; if not, the re-run covers it until 3910 lands.

## Nick input

None.

## Scope

**In:**
- **One more reason to re-run.** `flaky rerun` treats a failed job as it
  treats a given-up runner when the job names no failed test and its
  failed step's own log lines hold a known network error. Those are: a
  name that wasn't found (`Could not resolve host`), a connection refused
  or timed out (`Failed to connect to`, `Connection timed out`), and an
  HTTP 403, 429, 5xx or 618 on a download. The list is a table of
  patterns with, beside each, the run it was seen in.
- The failed step's lines are those from its `##[group]Run` line to the
  job's `##[error]` line, so an earlier step's recovered retry doesn't
  count.
- `flaky report` warns with the line, and `flaky sightings` counts these
  jobs apart from the flakes, as it does given-up runners.
- **Rules 7 and 9 of `check-workflows` go**, with their code and tests.
  Rule 8 (`install.rs`) stays, and takes the two helpers it uses from
  `retries.rs` (`command_words`, `runs_a_command`). Rule 10 becomes a
  text search: no line of a workflow or of a script in `scripts/` or
  `tools/` gives `sha256sum` or its kin a long option, `sha256.sh` aside.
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

**Estimated size:** about 250 lines added, and about 1,800 removed.

## Implementation steps

1. The table and its match in `flaky.rs`, beside `given_up`, with the
   fixtures.
2. `report` and `sightings`.
3. Remove rules 7 and 9, move the two helpers, and write rule 10 as a
   search.
4. `AGENTS.md` (3513's byte budget holds it), the headers and the skill
   pages.

## Acceptance criteria

- [ ] Cut-down logs of CI runs 49198236046 and 49488286388 (4226), of
      #1049's two failed connections (4232) and of the SonarCloud 403
      (50548109461) each get one re-run. A log GitHub no longer keeps is
      written from the lines its ticket quotes.
- [ ] The same line beside a failed test gets no re-run, and so does one
      in a step that passed.
- [ ] A job that fails on the network twice stays red.
- [ ] `downloads.rs` and `retries.rs` are gone, and `check-workflows`
      still fails `sha256sum --check` in a script (a test).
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

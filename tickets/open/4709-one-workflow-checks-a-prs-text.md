---
id: "4709"
title: "One small workflow checks a pull request's title and body on each edit, and the machinery that re-runs CI after a retitle goes"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4709 — One workflow checks a pull request's title and body

## Context

From the audit of 2026-12-22. CI reads a pull request's title in five steps
of `ci.yml`: one in `api` (line 2054) and four in `tickets` (`ticket-lint`,
`pr-size`, `docs-rules` and `ticket-commands`, lines 2278 to 2341). A
retitle starts no CI run, so
[ADR-0208](../../docs/adr/0208-a-retitle-re-runs-ci-from-its-completion.md)
(3927) finds and re-runs the jobs that read the old one:

- each read is recorded as an annotation (`scripts/pr-title.sh --notice`);
- `scripts/pr-title-rerun.sh` (167 lines) works out from the run, its jobs,
  its check runs, their annotations and the timeline what is stale;
- `.github/workflows/pr-title.yml` (118 lines) runs it from three jobs, and
  starts one on nearly every completed run of a pull request, retitled or
  not;
- `flaky-rerun.yml`'s last step runs it too, under a condition that must be
  the exact negation of `pr-title.yml`'s;
- `crates/xtask/src/pr_title_rerun.rs` (626 lines) tests all that.

The body has the same trouble and no machinery: `pr-body.yml:7` tells the
author to re-run `tickets` by hand when it failed on the old body. And a
retitle of a green pull request runs `api` again, up to 15.5 minutes, to
read a ticket's id.

**All but one of these commands are light.** `ticket-lint`, `pr-size`,
`docs-rules`, `ticket-commands` and `pr-body` read the diff and the
tickets, and each takes about a second once the light xtask is built. They
don't have to sit in `ci.yml`. They can't be given the ticket's id from the
diff alone: each treats a bot's, a Sonar batch's, a post's, a game's or a
pin's pull request in its own way, by its title (`pr_size.rs:618`,
`docs_rules.rs:253`, `ticket_commands.rs:412`).

**What it saves:** about 900 lines less what replaces them, the re-run by
hand after a body fix, and `api`'s re-run after a retitle. Runner time is
about even: a job of one to two minutes on each push and edit, against
`tickets`' share and the runner each completion starts. How often pull
requests are retitled wasn't measured.

## Nick input

None.

## Scope

**In:**
- **`pr-text.yml`** replaces `pr-body.yml`: on `pull_request` `opened`,
  `synchronize`, `reopened` and `edited`, one concurrency group a pull
  request, cancelling, with read-only permissions. It checks out the merge
  ref, builds the light xtask from the `tickets` cache, reads the title and
  body from GitHub as they are now, and runs the five commands. It fails
  when GitHub can't be asked, or the head moved, as `pr-body.yml` does.
- **`ci.yml`'s `tickets`** drops those steps on a pull request, and keeps
  `ticket-lint` and `ticket-commands --check` on a push.
- **`api` reads no title.** Its ticket is the one the diff adds to or edits
  in `tickets/done/`; with several, any of them may hold the line.
  - A break needs a `Breaking:` line in one of them, as today.
  - An addition needs one of them too, unless the branch is a bot's or a
    Sonar batch's (`dependabot/`, `advisory/`, `sonar/`). Today a
    `Game NNNN:` or a `Crew pin:` title is refused an addition: this
    refuses them without the title, as neither has a done ticket.
  - So a `[NNNN]` pull request whose ticket is still in `open/` fails `api`
    on an addition too. `ticket-lint` fails it already.
  - The `Book:` and `Skills:` lines are read from the same tickets.
- **What goes:** `pr-title.yml`, `scripts/pr-title-rerun.sh`, the
  `--notice` half of `scripts/pr-title.sh`, `pr_title_rerun.rs`,
  `flaky-rerun.yml`'s last step, and their lines in `.github/zizmor.yml`.
- **An ADR** that supersedes ADR-0208 and amends ADR-0092 §5.

**Out (do not do):**
- What any of the five commands asks of a pull request.
- The hook that checks a title before the PR opens (`pr-title --hook`):
  3971.
- The `Size:` and `Coordinated:` lines: 3966.
- Making a check required on GitHub: Nick wants none.

**Either order with 4269:** if 4269 is done, take `api` and `tickets` off
the list its sightings leave out (`READS_THE_PR` before it), as neither
reads the pull request's text now; if not, do the same, and 4269 adds
`reuse`.

**Estimated size:** about 1,350 lines (code and scripts removed 950, code
150, workflows 100, tests 100, docs 50).

**Split:** past 1,500 lines, split off `api`'s ticket from the diff (step
3) and leave `api` its one read of the title in this ticket.

## Implementation steps

1. **Prove it first**, on a scratch pull request with a cut-down
   `pr-text.yml` that fails on a word in the title. Push, see it red,
   retitle, and see what `gh pr checks` and the page show for that head:
   the newest result alone, or the old red one beside it. Do the same with
   `edited` arriving while `synchronize`'s run goes. If the old red one
   stays, stop: write what was seen in this ticket and in ADR-0208's
   *Alternatives*, and close the ticket with the finding.
2. `pr-text.yml`, from `pr-body.yml`. Keep its skip of Dependabot's body.
   `ticket-lint` keeps `--pr-head-repo` and `--base HEAD^1`, so a new
   number's reservation is still read.
3. `api.rs`: `rule` and `home_rule` take the done tickets of the diff
   (`changed_files` has the list) in place of a `Pr`. Drop `--pr-title`
   from the command and `usage.txt`.
4. Remove what goes. Find what else names it: `tickets/README.md`'s last
   line on titles, `run-gates`' `reference/tickets.md`, `pr_body.rs`' and
   `usage.txt`'s words on `pr-body.yml`, `flaky.rs:821` and its test
   `the_jobs_left_out_of_the_sightings_are_the_ones_that_read_the_pr`.
5. Look for readers of `ci-result` alone, as a bad title or body no longer
   turns it red: the skills, `scripts/`, `adr-index.yml`. The skills'
   pages say to read every check (`gh pr checks`).
6. The ADR, then the skills' sync.

## Acceptance criteria

- [ ] Step 1's runs are linked in the notes, with what GitHub shows after an edit.
- [ ] On the PR: a wrong title turns `pr-text` red and a retitle turns it green, with no re-run of a job of `ci.yml`. The same with the body.
- [ ] A fixture for each kind of title (`tickets/pr.rs`) gets from the five commands what it got before.
- [ ] `api` fails an addition with no done ticket in the diff, passes it with one, and passes it on a `dependabot/` branch. A break with no `Breaking:` line fails.
- [ ] **Guard:** a test fails when a step of `ci.yml` reads the pull request's title or body.
- [ ] `grep -rn "pr-title-rerun\|pr_title_rerun\|pr-title.yml"` over the repository finds only tickets in `done/`, ADRs and fixtures.
- [ ] The notes give the lines removed and added, and the minutes of `pr-text` and `tickets` in three runs.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `api`'s rules over the tickets of a diff: none, one, two, an
  edited one, and each exempt branch.
- Unit: the guard over `ci.yml`, and over a fixture that reads the title.
- Integration: the PR's own retitle and body edit.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*

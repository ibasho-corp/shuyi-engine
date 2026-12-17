---
id: "3957"
title: "`crew-status` is seen setting the pinned Shuyi Crew commit's status on `main` once 3905 lands, and a PR never ticks a criterion only a run on `main` can check"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3905"]
nick_input: none
completed:
---

# 3957 — `crew-status` is seen working on `main`, and a PR never ticks a check only `main` can make

## Context

The retro of PRs #838–#941 (2026-12-14, its finding 3) found that
`ci.yml`'s `crew-status` job has never run to completion.

**What it is.** Ticket 3772 (#917, merged 2026-12-13 21:31 UTC) added
`crew-status` (`.github/workflows/ci.yml:2306-2336`). Once `ci-result`
passes on a push to `main`, it sets the commit status `shuyi-engine` on
the commit of the Shuyi Crew release the engine pins (its tag
`v<version>`, the version `Cargo.lock` holds: 3775 moved the pin from
`shuyi-crew.rev` to a version), using
`CREW_STATUS_TOKEN` from the `crew-status` environment. Ticket 3953
(#936, merged 2026-12-14 03:57 UTC) then fixed its `if:`, which had
skipped it whenever a job before `ci-result` was skipped.

**What happened.** Every check below was made read-only on 2026-12-14:

- `gh api repos/ibasho-corp/shuyi-crew/commits/92715055081244bd90110a63fd83cf6d541f0b01/statuses`
  returns `[]`. That commit was the one `shuyi-crew.rev` pinned then;
  since 3775 the pin is Shuyi Crew 0.1.0 (`e27ffc87`).
- The two green `main` runs before #936 merged, 49185800488
  (`09d6d453`) and 49198248496 (`e22828b7`), had `crew-status` skipped.
  3953 fixed that cause.
- Every push run of `ci.yml` on `main` that started after #936 merged was
  cancelled by the push after it: 49208890324 (#936's own commit
  `f5997900`), 49212860042, 49212889519 and 49213338598. In those runs
  `crew-status` was either cancelled or never started. The cause is
  `ci.yml:15-17` (`cancel-in-progress: true` with `group: ci-${{
  github.ref }}`).

**From 3905 (done):** every run of `ci.yml` is its own concurrency
group (ADR-0235), so a push run of `main` after 3905's merge finishes,
and its `crew-status` can run. 4212 (done) read the first burst of such
runs: 3905's merge and the two pushes after it each have a finished run
(49857922732, 49858077662, 49858958882), and no push run of `main` since
was cancelled.

**The class: a check only a run on `main` can make, claimed in the PR.**
Neither PR could see the job work, and each said it would be checked
after the merge:

- 3772 ticked, before #917 merged, the criterion "On `main`, with the
  secret set, the pinned Shuyi Crew commit carries a `shuyi-engine`
  status (checked read-only after the merge)"
  (`tickets/done/3772-the-engine-pins-shuyi-crew.md:183-185`). That
  status has never existed.
- 3953's Scope and completion notes say "the check after the merge …
  is read-only and reported on the PR"
  (`tickets/done/3953-crew-status-skipped-on-main.md:158-160`). #936's
  only comments are CodeRabbit's and SonarCloud's
  (`gh pr view 936 --json comments`). No report was posted, because no
  run of `main` finished.

The ticket lint already checks the criteria of the ticket a PR moves to
`done/`. A struck one must stay unticked and name where it went
(`crates/xtask/src/tickets/criteria.rs`, tickets 2106 and 3554). It
doesn't check a ticked criterion that the PR couldn't have verified.

**Searched for an earlier fix of this class:** `tickets/done` for
"after the merge", "checked after" and "post-merge", and `git log
--all -i --grep='after the merge'`. No ticket guarded the class. Five
done tickets tick a criterion that holds one of the rule's phrases below
outside code spans:
- 3772;
- 3516, 3565 and 3771, whose ADR index row the bot writes after the
  merge;
- 3532, where "commits after the merge" means a merge commit in a test
  repository.

3532 is the one false positive. The rule accepts it: a reworded or
backticked phrase passes, and so does a criterion that names an open
ticket.

## Nick input

None. The `crew-status` environment and its secret are set up: 3953
checked them read-only.

## Scope

**In:**
- **Seeing the job work**, read-only, when the work starts. Take the
  first push run of `ci.yml` on `main` that started after 3905's merge
  and wasn't cancelled. Find it with `gh run list --workflow ci.yml
  --branch main --event push --json
  databaseId,conclusion,headSha,createdAt`, then read its jobs with
  `gh run view <id> --json jobs`. If it shows `crew-status` succeeded,
  and `gh api
  repos/ibasho-corp/shuyi-crew/commits/v<the version Cargo.lock holds>/statuses`
  lists `context: shuyi-engine` with `state: success`, write the run id
  and the status in the completion notes, and nothing else changes in
  `ci.yml`.
- **If it didn't work**, find the cause in that run's log and fix it in
  this PR. The job stays: 3772 decided it, Shuyi Crew's crew#0006 relies
  on it as a record, and 3775 moved it to a version. Neither this ticket
  nor its PR removes it. A fix in `ci.yml` can't be seen working before
  this PR merges (only a run on `main` sets the status), so the
  criterion then stays unticked as `(not done: moved to NNNN)`, where
  NNNN is a ticket you write that checks the status on the first `main`
  run after the fix: the rule this ticket adds, kept by its own PR.
  There is one exception to fixing it here: a token that `gh api`
  refuses (401, 403 or 404) is Nick's setup. In that case the completion
  notes and the PR body give him #917's setup steps again. The
  criterion stays unticked the same way, NNNN checking the status once
  he has done them.
- **The guard** goes in the ticket lint. For the ticket a PR moves to
  `done/`, it fails a **ticked** criterion that meets both of these:
  - its words outside code spans (`Criterion::plain`) hold one of
    `POST_MERGE_PHRASES`;
  - it names no ticket that can still make the check: an open engine
    ticket other than the one moved to `done/`, or a `game#NNNN` or
    `crew#NNNN` one. A done ticket can't check after this merge, so
    `by 3905` passes only while 3905 is open. That the named ticket
    really owns the check is the writer's word, as it is for
    `moved to NNNN`: its criteria should say it, which `write-ticket`'s
    sentence below asks.

  A PR can't verify such a criterion. The error says how to fix it:
  - word it as what the PR itself checks;
  - or leave it unticked as `- [ ] ~~…~~ (not done: moved to NNNN)`,
    where NNNN is a ticket that makes the check after the merge;
  - or name in the criterion the ticket that makes it.

  The rule's phrases are `after the merge`, `after merging`,
  `after it merges`, `after they merge`, `once merged` and `post-merge`,
  matched case-insensitively. Note that "on `main`" alone is not one of
  them: in 21 ticked criteria of `tickets/done/` it means the code on
  `main`, checked in the PR (`cargo xtask api` passes on `main`).
- **A warning for the notes.** A line or bullet of the done ticket's
  completion notes that holds one of `POST_MERGE_PHRASES` and names no
  ticket gets a warning. 3953's "The check after the merge … is
  read-only and reported on the PR" is such a line. This is a warning,
  not an error: notes may rightly say that the bot writes the index
  after the merge.
- Docs: `tickets/README.md`, *Pull requests* (the paragraph on a done
  ticket's criteria), says it in one sentence. The `work-ticket` skill's
  §5, where it tells how criteria are ticked, gets the same sentence.
  The `write-ticket` skill's step 4, under *Acceptance criteria*, adds
  that a check only a run on `main` can make belongs to a follow-up
  ticket blocked by this one. Then run `pwsh -File
  scripts/sync-agent-skills.ps1 -Check`.

**Out (do not do):**
- `ci.yml`'s `concurrency` (3905's).
- Editing done tickets (3772, 3953): they are history. The lint reads
  only the ticket a PR moves to `done/`.
- Holding open tickets to the rule. Writers learn it from
  `write-ticket`, and the lint stops it at the PR that ticks.

**Estimated size:** about 300 lines (code 80, tests 150, docs 70).

## Implementation steps

1. Do the read-only check of *Scope*. Write what it found in the
   ticket's `## Progress` section.
2. If the job failed, fix the cause in `.github/workflows/ci.yml`'s
   `crew-status`. Run `cargo xtask check-workflows`, which holds
   3953's rule 4.
3. `crates/xtask/src/tickets/criteria.rs`: add
   `pub(super) const POST_MERGE_PHRASES: &[&str]` and
   `pub(super) fn check_post_merge_ticks(done: &Ticket, open:
   &HashSet<&str>) -> Vec<String>`, where `open` holds the ids of
   `tickets/open/` but `done`'s own. Model it on
   `check_not_done_targets`, over `criteria(…)`, keeping the ticked ones;
   `names_a_ticket` over `open` (it already accepts `game#` and `crew#`).
   The error starts `<path>:<line>:` and ends `(work-ticket §5)`.
4. `crates/xtask/src/tickets.rs`: call it from `check_prs_done_ticket`
   (line 1486) into `report.errors`. In `check_prose_follow_ups`, warn
   on a notes line with one of `POST_MERGE_PHRASES` (lower-cased, outside
   code spans) that names no ticket. That is the same shape as
   `FOLLOW_UP_PHRASES`, with its own message: "checked after the merge:
   name the ticket that checks it".
5. The docs of *Scope*.

## Acceptance criteria

- [ ] The completion notes name a run of `ci.yml` on `main` where
      `crew-status` succeeded, and the `shuyi-engine` status on the
      pinned Shuyi Crew commit with its `target_url`. Or, after a fix of
      the job or on a refused token, this criterion is moved as *Scope*
      says.
- [ ] `cargo xtask ticket-lint` fails a PR that moves to `done/` a ticket
      whose ticked criterion is 3772's wording, `… carries a
      shuyi-engine status (checked read-only after the merge)`. The
      error names the file and line.
- [ ] The same criterion passes when it names an open ticket that makes
      the check (`… after the merge, by 3957`), when it is unticked as
      `(not done: moved to NNNN)`, and when the phrase is only inside
      backticks. It fails when the ticket it names is done, or is the
      one the PR moves to `done/`.
- [ ] A ticked `` `cargo xtask api` passes on `main` `` passes: "on
      `main`" is not a phrase of the rule.
- [ ] A notes line `the check after the merge is reported on the PR`
      gives a warning; `the bot writes the row after the merge (3565)`
      doesn't.
- [ ] `tickets/README.md`, `work-ticket` §5 and `write-ticket` step 4
      say it, and `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`criteria.rs`): `check_post_merge_ticks` on each case of the
  criteria: each phrase ticked, one naming an open ticket, `game#NNNN`
  and `crew#NNNN` too, one naming a done ticket or the ticket itself
  (fails), one unticked and moved, the phrase in backticks,
  "on `main`" alone, and a criterion over two lines.
- Unit (`tickets.rs`): the notes warning, and no warning on a line that
  names a ticket.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

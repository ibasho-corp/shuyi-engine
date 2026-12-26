---
id: "4264"
title: "A push that only merges `main` into a pull request, with no conflict, reuses its last green CI run instead of starting every job again"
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

# 4264 — A clean merge of `main` reuses the pull request's last CI run

## Context

From the audit of 2026-12-22. It replayed each merge of `main` made into an
open pull request over the last 40 PRs (`git merge-tree --write-tree` on
the merge's two parents, in a scratch clone):

- 14 merges were made after the PR opened. 4 had a conflict (#1080, #1083,
  #1088, #1107). 10 had none (#1080, #1088, #1090 twice, #1093, #1095
  twice, #1096, #1097, #1108).
- 8 of those 10 were in PRs that change code. Each started a full run, about
  387 job-minutes and 26 to 80 minutes of waiting, though the PR's own
  change was the same as before.

That is about 8 × 387 = 3,100 job-minutes in 40 PRs, about 11 % of the
window's CI. The merge counts are measured. The cost is one run's average
times eight.

Some of those merges had a reason (they fetched a fix for a red `main`).
Others came from agreements between sessions that "whichever lands second
merges `main`". GitHub would have merged the branches as they stood, and
Nick asks for no up-to-date branch (`D-2026-11-28.46`).

**Why CI runs again.** `scripts/ci-reuse.sh decide` (3991,
[ADR-0226](../../docs/adr/0226-a-docs-push-reuses-the-last-runs-code-jobs.md))
compares the new head with an earlier run's head by `git diff`. After a
merge, that diff holds everything `main` gained, so `ci_touches_code` says
yes. The ADR's own decision 4 already says that "the merge with a newer
`main` is not a reason to run again": `main`'s run after the merge tests it.
The comparison just doesn't see that the change is `main`'s.

**What to compare instead.** Take an earlier run's head A, the new head B,
and M, the newest commit of `main` that B holds. Merge M into A with git's
own merge. If that has no conflict, its tree is what A would be with the
newer `main`. Where B differs from that tree only in docs, B is A plus
`main`, and A's code jobs already answered for it.

## Nick input

None.

## Scope

**In:**
- **`decide` compares B with A merged with M:**
  1. When B and A hold the same commit of `main`, today's comparison.
  2. Otherwise `git merge-tree --write-tree --merge-base=<A's base> A M`.
     Exit 1 (a conflict), or any error, ends the walk as a code change does
     today.
  3. Otherwise `ci_classify <that tree> B`. If it touches no code, the run
     may be reused.
- **Only a green run, or one still going, is reused across a merge.** A
  merge is often made to fetch the fix of a failure, so an earlier run that
  failed or timed out isn't taken: the walk ends, and everything runs. With
  no newer `main` between them, a failed run is reused as today.
- **Shallow clones:** `detect` checks out with `fetch-depth: 2`, so git can't
  find a merge base. Ask GitHub: `gh api
  repos/<repo>/compare/<base tip>...<head>` gives `merge_base_commit.sha`,
  for A and for B. Fetch the missing commits with `--depth=1`, as the script
  does for a run's head. `merge-tree` with `--merge-base` needs only the
  three trees. An API failure means no reuse, with a warning.
- **The log says it:** `Run <id> (<sha>) is this head without main's
  <n> newer commits: reused.`
- **An ADR** (`write-adr`) amending ADR-0226 §1: the comparison, and why
  only green runs. It names the limit: a merge that git finds clean but that
  breaks the build is first seen by `main`'s run after the PR merges, or by
  the PR's next code push, as for every PR that merges without merging
  `main` first.
- **The headers** of `ci-reuse.sh` and `changes.yml` (its `reuse` text), and
  `run-gates`' `reference/ci-fails.md`.
- **`work-ticket` §6**, one sentence in *Merging `main` into the branch*:
  merge it for a conflict, or for something of `main` the branch needs; an
  agreed order of landing is no reason by itself. (`ci.yml` has no run by
  hand, so a clean merge is retested only with the branch's next code push.
  The ADR says so.)

- **Either order with 4705** (jobs taken one by one from an earlier run):
  if 4705 is done, its tests-only case compares with A merged with M too,
  and takes jobs across a merge from a green run alone; if not, nothing to
  do (4705 does it).

**Out (do not do):**
- Runs on `main`, its own pushes (4260 does it), and the merge queue
  GitHub offers.
- Which jobs a crate's change starts: 4201.
- What counts as docs: `scripts/ci-changes.sh` stays as it is.
- Refusing a merge that had no conflict, in a hook or a check.

**Estimated size:** about 450 lines (script 110, tests 240, docs and the
ADR 100).

## Implementation steps

1. Read `scripts/ci-reuse.sh`, `changes.yml` and
   `crates/xtask/src/ci_reuse.rs`. Its tests run the script on a scratch
   repository under a stub `gh`; extend `History` with a `main` that moves
   and branches that merge it.
2. **Prove the comparison first**, before the script: on #1090, #1095 and
   #1108, do the three commands by hand in a scratch clone and check that B
   equals the merged tree but for docs. If a clean merge often differs in
   code (a session commits a fix with it), write that down: the saving is
   then smaller.
3. Write the comparison as one function, `same_but_main <sha>`, called where
   `decide` calls `ci_classify "$sha" "$HEAD_SHA"`.
4. Keep `wait` as it is: it fails when the reused run ends red.
5. On this ticket's own PR, merge `main` once after a green run, and link
   the run that reused it.

## Acceptance criteria

- [ ] A green run, then a clean merge of `main` that changes code: reused
      (a test).
- [ ] The same with a docs commit on top of the merge: reused. With a code
      commit on top: not reused (tests).
- [ ] A merge that needed a conflict resolved in code: not reused (a test).
- [ ] A run that failed, then a clean merge of `main`: not reused. A run
      still going: reused (tests).
- [ ] `gh`'s compare failing: nothing is reused, with a warning, and the
      script exits 0 (a test).
- [ ] Every existing test of `ci_reuse.rs` passes unchanged.
- [ ] **Measured:** the PR's own merge push starts only the jobs a docs push
      starts. The notes give its job-minutes beside the full run's.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- `crates/xtask/src/ci_reuse.rs`: the acceptance cases, and two merges of
  `main` in a row.
- `check-workflows` rule 5 passes as it is.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

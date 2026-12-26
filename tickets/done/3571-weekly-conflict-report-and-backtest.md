---
id: "3571"
title: "cargo xtask conflict-report replays concurrent ticket PRs, measures per-file conflict rates, and backtests the conflict check"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3568"]
nick_input: none
completed: 2026-12-05
---

# 3571 — The conflict report and the backtest

## Context

Every number behind the north star's conflict model (15.7% of
concurrent pairs conflicting, 61 real conflicts, `blocked_by` catching
none, the registry rule's 61% at 12.6% held back, the word lifts) was
rebuilt by hand from git and GitHub on 2026-11-28, with scripts that
were not kept. Nothing measures it again, so nobody will know whether
3564 to 3569 helped, and the word lifts 3568 holds pairs apart
on rest on 11 to 100 pairs each. Shuyi's rule is that tests
are the review; a scheduler's tests are a backtest on real history.

**From 3568 (done):** `pair` (`crates/xtask/src/tickets/conflicts.rs`)
scores with priors nothing measured: a file both name by its kind
(`RS` 350, `MARKDOWN` 300, `CI` 100, `OTHER_FILE` 200) and a folder
both write in (`FOLDER` 50), constants there. In `tools/resources.ron`,
each lift word has a `p_permille` (its lift times the study's base
rate, about 78.6 permille), `hold_at_permille` is 500 and
`hold_lift_permille` 3000, and `index:cargo-lock` is `Append` from the
recount's "almost never conflicted". The weights this ticket writes
replace those priors where they have support; the matrix on ten ready
tickets (3568's notes) held 17 of 45 pairs apart.

**From the retro of PRs #720–#830 (2026-12-04):** since 3568
(#799), the `work-ticket` skill's §1 switches to another ticket when
`tickets conflicts <picked> --open` says `apart` from an open PR. That
check rests on the unmeasured priors above. On its own trial (3568's
notes), it held **0 of 500** ticket-and-PR pairs apart, the only pairs
the skill asks about, and 17 of 45 ticket pairs. Nothing yet says
whether an `apart` is right. So this ticket comes **before 3569 and
3572**, which build on the verdict, and each of them waits for it.
Its work starts by making `apart` a report and not a reason to switch
(step 1). Its backtest then sets which reasons switch.

**3730** wasn't done when this ticket was: counting its `overlap`
replies as conflicts goes with the learner to 3599, whose clause says
how. **3914** wasn't done either: it reads this ticket's report.

## Nick input

None.

## Scope

**In:**
- `cargo xtask conflict-report [--since YYYY-MM-DD] [--json]` in a new
  `crates/xtask/src/conflict_report.rs`:
  1. merged `[NNNN]` PRs from `gh pr list --state merged --json
     number,title,createdAt,mergedAt,mergeCommit`;
  2. concurrent pairs (open windows overlapping), each replayed from
     the PRs' own heads (`refs/pull/<n>/head`; B's newest first-parent
     commit that doesn't hold A's squash commit), with `git merge-tree
     --write-tree --merge-base=$(git merge-base A0 B0) A0 B0`: a squash
     commit already holds B's merge of A, so a real conflict would
     replay clean.
     - **A B rebased onto A:** when that B0 is an ancestor of A's squash
       commit (`git merge-base --is-ancestor B0 <A's squash commit>`),
       every commit of B's own holds A, and B0 is `main`'s, not B's.
       Then B0 is the `beforeCommit` of B's last
       `HeadRefForcePushedEvent` (GraphQL, the PR's `timelineItems`)
       whose `afterCommit` holds A, when that `beforeCommit` doesn't
       hold A and `git fetch origin <oid>` gets it.
     - **Unreplayable:** a pair whose B0 isn't B's own either way is
       counted unreplayable, never clean. Each such pair is listed by
       its PR numbers, and the report gives its count beside the
       replayed pairs' and leaves it out of every rate and of the
       backtest;
     - **Own files:** a conflict counts only in a file both PRs' squash
       commits change. A0 also holds the `main` A merged, so a conflict
       in a file A's own work left alone is a third PR's;
  3. per-file `P(conflict | both touch it)` with its support;
  4. renumber commits (subjects naming a renumber or "main took");
  5. the registry rule's verdicts (a registry, golden or snapshot
     resource both PRs' files touch) and 3568's on each pair, from the
     tickets' text in `tickets/done/` (the text after the work: an
     approximation, said in the report), with recall, precision and the
     share held apart on the earlier and the later half, and each kind
     of reason's precision on the later half.

  `--clone <dir>` keeps the bare clone for the next run.
- **The backtest fixture** (`--write-fixture`):
  `crates/xtask/tests/fixtures/conflict-pairs.ron`, the pairs to the
  date of this PR, each PR with its ticket's id and its actual files, each
  pair with its conflicted files; and what 3568's footprints read (the
  tracked files, the crates, the last 500 commits' areas), so its test
  predicts as the report did. A test holds the registry rule at its
  recall and held share measured in this PR (0.333 and 0.143), and fails
  when a resource it caught with leaves `tools/resources.ron`; another
  holds 3568's predictor at its measured recall (0.680). `pr-size`
  counts the fixture as generated.
- **The `work-ticket` skill's §1, before anything else.** An `apart`
  from `tickets conflicts <picked> --open` is reported, with its reason,
  in the one sentence about the pick, and the session keeps its pick.
  Once the backtest is in, an `apart` switches tickets only for a reason
  whose measured precision on the later half is at least 0.5: an
  `Exclusive` resource with support of at least 4, a word over
  `hold_lift_permille`, or a score at or over `hold_at_permille`. The
  skill names those reasons, the precision of each and the report that
  measured it. Any other `apart` is still only reported. The measured
  reasons are data as well: `tools/conflict-precision.ron` lists each
  kind of reason with its precision in permille, its support and the
  report's date. `tickets conflicts` marks an `apart` `trusted` by
  the switching rule's own test: its reason's kind is listed at 500
  permille or more, and for an `Exclusive` resource that resource's own
  support is at least 4. 3569's wave holds a ticket only on a trusted
  `apart`. `--write-precision` writes the file.
  `pwsh -File scripts/sync-agent-skills.ps1 -Check` passes.

**Out (do not do):**
- Word lifts, `--write-weights` and the weekly workflow: 3599 (the
  split below).
- Semantic conflicts other than renumbers: the merge queue's (3704).
- What builds on the verdicts: the wave (3569) and claims (3572). Each
  waits for this ticket.
- Changing 3568's hold threshold: a session that reads the report
  may, with the backtest numbers in its PR.

**Estimated size:** about 1,500 lines (code 660, tests 490, fixture
excluded, workflow 50, docs 150).

**Split:** past 1,000 lines, split off the word lifts, `--write-weights`
(step 6) and the weekly workflow (step 8) into a new ticket. This PR
keeps the skill's step 1, the replay, the per-file rates, the predictor
and registry backtests (step 5) and the switching rule built on them
(step 9). 3569 and 3572 wait for those, so they stay here.

## Implementation steps

1. The `work-ticket` skill's §1: an `apart` is reported and the pick is
   kept (the first commit, before any code).
2. The PR list and the concurrent pairs.
3. The replay in a temporary bare clone (`git clone --bare` of the
   checkout), never the worktree.
4. Rates, renumbers and the report text.
5. The predictor backtest through 3568's `pair`, with the precision of
   each kind of reason.
6. The fixture writer (`--write-fixture`) and the two tests.
7. `tools/conflict-precision.ron` from step 5's precisions, the
   `trusted` mark in `tickets conflicts`' text and JSON, and the skill's
   switching rule on it.
8. Docs: `docs/README.md` row; the report's numbers in the completion
   notes beside the study's.

## Acceptance criteria

- [x] On the history to this PR, the report's count of concurrent pairs
      and conflicts is within 5% of the study's (762 and 120 to
      2026-11-28), or the notes say why not.
- [x] Per-file rates list `versions.json`, `contract.rs` and `pack.rs`.
- [ ] ~~The word table lists `sprite` with its lift and support, and the
      notes compare it with the study's 4.8 over 13 pairs.~~ (not done: moved to 3599)
- [ ] ~~`--write-weights` is stable across runs, and 3568 reads it.~~ (not done: moved to 3599)
- [x] The backtest tests fail when the registry rule loses a resource.
- [ ] ~~The workflow runs on `workflow_dispatch` and writes the summary.~~ (not done: moved to 3599)
- [x] The `work-ticket` skill switches tickets only on the reasons whose
      measured precision is at least 0.5, names each with its number,
      and otherwise reports the `apart` and keeps the pick.
- [x] `tools/conflict-precision.ron` lists each kind of reason with its
      precision and support. `tickets conflicts` marks `trusted` exactly
      the `apart` verdicts whose reason is listed at 500 permille or
      more and, for an `Exclusive` resource, whose support is at least
      4. A test on a fixed file has an `Exclusive` `apart` whose kind
      is listed above 500 permille but whose resource has support 3:
      it isn't trusted.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: concurrency from fixed times; rates from fixed pairs; renumber
  subjects; the half split.
- Integration: two branches in a temporary repository replayed to one
  conflict. A B rebased onto A's squash commit replays from its
  pre-rebase head when a fake force-push event gives it. When none
  does, the pair is counted unreplayable and never clean.
- Backtest: the two fixture tests.

## Completion notes

- **What was done.** `cargo xtask conflict-report` replays the merged
  ticket PRs' concurrent pairs from their own heads in a bare clone,
  reports the conflicted pairs, per-file rates, renumber commits and the
  backtest, and writes the fixture (`--write-fixture`) and
  `tools/conflict-precision.ron` (`--write-precision`). `tickets
  conflicts` marks an `apart` `trusted` from that file (text and JSON),
  and the `work-ticket` skill's §1 switches tickets only on a trusted
  one.
- **The report to 2026-12-05:** 607 ticket PRs; 1,497 concurrent pairs,
  1,496 replayed, 1 unreplayable (#14 and #13: #13 was rebased onto #14,
  with no force-push event); 219 conflicted (14.6%), 125 of them outside
  `tickets/` and `docs/adr/`.
- **Against the study, to 2026-11-28:** 767 concurrent pairs (the
  study's 762, the recount's 768: within 1%). 110 conflicted, against
  the ticket's 120 (8% under, outside the 5%): the recount found 106 to
  112 at that cut by two methods, and 110 sits inside it. 56 of them
  conflict outside `tickets/` and `docs/adr/`, against the study's 61,
  which the recount matched only without those files.
- **Per-file rates** (the report lists every file with support of 4 or
  more): `versions.json` 13 of 13 (the study's 8 of 8), `pack.rs` 7 of
  8 (7 of 9), `contract.rs` 1 of 9 (7 of 8: the version now lives in
  `versions.json`), `plans.golden` 20 of 42, the ADR index 109 of 132
  (before its bot), `tools/sound-parity/footprint.ron` 15 of 49 (no
  resource lists it), `docs/ROADMAP.md` 19 of 257, `Cargo.lock` 2 of 31.
- **Renumbers:** 62 commits on any ref name one (narrow match plus
  `main took`), 32 of them in the week of 2026-11-23. The recount's
  broad match read 78 by 2026-12-01.
- **The backtest** (halves cut at 2026-11-28; the later half's base
  rate 0.146):
  - the registry rule: recall 0.363 at 0.155 held (earlier), 0.302 at
    0.132 (later). Only to 2026-11-28 and only of the conflicts outside
    `tickets/` and `docs/adr/` does it come near the study's 0.61 at
    0.126: 0.589 at 0.151;
  - 3568's predictor: recall 0.663, precision 0.202, held 0.482
    (earlier); recall 0.697, precision 0.161, held 0.629 (later), barely
    above the base rate;
  - each reason on the later half: `Exclusive` 0.130 over 169 pairs
    (`registry:contract-version` 0.116 over 163, `registry:api-listing`
    0.666 over 3), a word 0.178 over 28, the score 0.178 over 285. None
    reaches 0.5, so no `apart` is trusted, and the skill says so with
    each number.
- **Deviation: the split.** At the ticket's **Split:** point, the word
  lifts, `--write-weights` (and the read in `conflicts.rs`) and the
  weekly workflow moved to 3599, with the *Either order with 3730*
  clause. Their criteria are struck through above. "Trained on the
  earlier half" belonged to the weights: the backtest reports both
  halves, and 3599 scores the later half with weights learned on the
  earlier.
- **Deviation: a conflict counts only in a file both PRs' squash commits
  change.** As written, the replay merged A's head, which holds the
  `main` A merged, so 118 pairs gained conflicts of a third PR (in
  `.cargo/mutants.toml` alone, 112 of 116 such files): 288 conflicted
  pairs instead of 219.
- **Deviation: the registry rule's test bounds.** The ticket asked for
  recall ≥ 0.61 and held ≤ 0.13 on the fixture; the fixture gives 0.333
  and 0.143, so the test holds those (`REGISTRY_RECALL`,
  `REGISTRY_HELD`), and fails when `golden:template-plans` leaves the
  resources. 3568's predictor is held at 0.680.
- **Deviation: the fixture keeps what 3568's footprints read** (the
  tracked files, the crates, the last 500 commits' areas), so the
  predictor's test predicts as the report did whatever `main` becomes.
  It and `tools/conflict-precision.ron` are written by the command:
  `pr-size` counts them as generated.
- **Fact settled in the question pass:** zizmor runs in CI only
  (`gates.rs`), not in `gates --fast`; it goes with the workflow to
  3599, whose text says so.
- **Not trusted:** a ticket's own open PR (`already open as #N`) is no
  conflict, so nothing measured trusts it.
- Coordinated: no peers to tell (`tickets peers` listed none working an
  open ticket of this repository).
- Coordinated: 3767 (3571 lands first; 3767 adds a sentence to §2 of the
  `work-ticket` skill, which 3571 leaves alone, after it).
- Coordinated: 3918 (3571 lands first; #867 keeps `pr_kind`'s signature, which `tickets::conflicts::pr_ticket` calls, and edits §6 of the `work-ticket` skill, not §1).
- Coordinated: 3921, 3923, 3924, 3925, 3926, 3927 and 3928 (told: each edits other jobs of `ci.yml` or other parts of `main.rs` than 3571's one pathspec and `conflict-report` command; 3571 lands first, and none answered with a concern).
- Book: none, an xtask command and a skill: no public API changed.
- Skills: none, no schema, template, format or problem code changed.
- **The sound give-up scan** (`give_up::HISTORY` and CI's
  `sound-give-up` grep) leaves the fixture out, as the record of what
  happened: it lists merged PRs' files, the sound chain's among them.
- Sound parity: none, the gates themselves are unchanged; only the
  record the give-up scan skips grew by the fixture.
- Size: 2,299 counted lines, past the 1,500 after the split at its
  **Split:** point (the word lifts, the weights and the workflow went to
  3599). What is left can't land apart: the backtest, the fixture's tests
  and the `trusted` mark all read the replay, and the skill's switching
  rule reads the backtest's numbers. All of it is finished and tested.
- Follow-ups: 3599

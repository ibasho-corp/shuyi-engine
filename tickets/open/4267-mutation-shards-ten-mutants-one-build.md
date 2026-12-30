---
id: "4267"
title: "A pull request's mutation shards hold about 10 mutants each and build the dependencies once: about 10 minutes, not 18"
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

# 4267 — A pull request's mutation shards hold about 10 mutants each and build the dependencies once

## Context

From the audit of 2026-12-22. The mutation shards are among the longest
jobs of a pull request: 16.5 to 19.0 minutes at most over the audit's
runs. An agent often pushes again because of what they say (2055 counts
it), so their time is waited for.

Two causes, both in `.github/workflows/mutants.yml`:

1. **The shard rule is coarse.** 1 shard up to 40 mutants, 4 up to 160,
   then 8 (lines 115 to 121). A shard may hold 40. In run 51185651728 one
   held 31: a median of 34 s to build and 19 s to test each, two at a
   time, `31 mutants tested in 18m`.
2. **Each shard builds everything cold, twice.** `--jobs 2` copies the
   tree to two folders under `/tmp`, and cargo-mutants leaves `target/`
   out of a copy. So the two copies compile every dependency side by
   side. In run 51173559694 (48 mutants, 4 shards) the first builds took
   362 and 437 s, 372 and 445, 248 and 290, 254 and 305: 2,713 of the
   shards' 3,768 build seconds (72%). Later mutants built in 17 to 52 s.

**A cache alone would not help.** 3965 says every PR's shards build cold
because only the weekly run saves the `mutants` key. But what rust-cache
restores into the job's `target/` is never copied to `/tmp`, so a saved
key would give a shard the registry and nothing else. Nor can a shard use
the `test` job's cache as it is: `ci.yml:34` sets `RUSTFLAGS: -D
warnings`, which is part of every unit's hash, and `mutants.yml` sets
none. Don't set it here: a mutant that leaves a warning would stop
compiling, and count as unviable instead of tested.

The shards are outside `ci-result`, and `bench` still ends later. The
gain is the time to the mutants' answer.

**From 3547 (done):** `mutants.yml` is a workflow a game calls. It runs its
scripts from `$SHUYI_CI` (the workflow's own commit), so step 1's script is
called from there and takes no file of the caller's. The shards still build
for themselves: handing them one build, or the baseline's, is this ticket's.
A game with private files must get no cache or artifact of a build
(ADR-0130).

## Nick input

None.

## Scope

**In:**
- **The shard count:** one for every 10 mutants, rounded up, from 1 to
  16, in a small script beside `.github/mutants-diff.sh`, with why the
  number is 10.
- **One build of the dependencies for each shard**, by the shorter of two
  ways measured on one branch (step 2).
- The comments in `mutants.yml` that say why (lines 94 and 183).

**Out (do not do):**
- The `baseline` job: 3909 takes it up with the Linux test runs.
- The weekly full run: 3553.
- `workflow_call` inputs for games: 3547.
- The verdict, and the list of missed mutants: 2055.
- The caches' keys and their ceiling: 3965.
- What is mutated, the timeout and the memory caps.

**Estimated size:** about 200 lines (workflow and script 80, tests 80,
docs 40).

## Implementation steps

1. `.github/mutants-shards.sh <mutants>` prints `of=<n>` and
   `shards=[0,…]`. The `plan` job calls it. This step stands alone: at
   run 51185651728's speeds a shard of 10 takes about 1 minute of set-up,
   4.4 of cold build and 10 × 53 s / 2 = 4.4 of mutants, so about 10.
2. **Measure two ways to build once**, on a scratch branch whose diff has
   40 to 60 mutants. Check first that the pinned cargo-mutants (27.1.0)
   has the flags (`cargo mutants --help`).
   - **A, copied:** build the tests of the mutants' packages in the job's
     own `target/` (`cargo nextest run --no-run`, with the `-p` flags and
     features the `-vV` log shows cargo-mutants use, and the same
     `CARGO_INCREMENTAL`), then `--copy-target=true`. It works only when
     cargo finds the copy fresh, which depends on the copied files'
     times: count the `Compiling` lines of the first mutant.
   - **B, in place:** `--in-place --jobs 1`, one build and no copy, but
     one mutant at a time.

   Take the one whose slowest shard ends first. When neither saves 2
   minutes, keep today's build and land step 1 alone, with the numbers.
3. Compare the outcomes of the two runs of one diff, before and after:
   the same mutants caught, missed, timed out and unviable
   (`mutants.out/outcomes.json`).
4. Say the shard rule in `run-gates`' `reference/mutants.md` in one line,
   then `pwsh -File scripts/sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] The script gives 1 shard for 0, 1 and 10 mutants, 2 for 11, 13 for
      124, 16 for 160 and for 1,000 (an `xtask` test runs it).
- [ ] The notes have a table: today, step 1 alone, A and B, each with its
      slowest shard, the first mutant's build time, and the total
      job-minutes. More shards cost more minutes (an estimate for 124
      mutants: about 130, or 90 with one warm build, against 71): say
      what it came to.
- [ ] Target: on a diff of over 40 mutants, the slowest shard ends within
      11 minutes of `plan`.
- [ ] Step 3's outcomes are equal, or each difference is explained.
- [ ] Guard: the test of the script fails when a shard may hold more than
      10 mutants below 160, and a test that reads `mutants.yml` fails
      when the `pr` job loses the flag step 2 chose.
- [ ] zizmor passes on the workflow.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `xtask`'s clippy and tests pass locally.

## Tests required

- Unit: the shard script's table (Unix only, as `ci_reuse.rs`'s script
  tests are).
- Integration: the pull request's own mutants run, and step 2's branch.
  Never `cargo mutants` on Nick's machine.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

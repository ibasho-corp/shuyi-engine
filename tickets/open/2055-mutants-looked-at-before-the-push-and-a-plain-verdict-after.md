---
id: "2055"
title: Mutants looked at before the push, and a plain verdict after
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2055 — Mutants looked at before the push, and a plain verdict after

## Context

Mutation testing runs in CI only (`AGENTS.md`: never on Nick's
machine). In the retro of engine PRs #254–#313 (2026-11-08), it was the
biggest source of extra pushes:

- **Missed mutants:** 166 in 21 PRs. 5 of 6 first pushes failed in
  #272–#277 and in #266–#271. #274 took three rounds.
- **In book snippets:** 44 of the 166 were in `site/snippets` (#257,
  #274, #284, #285).
- **Equivalent mutants:** the same pattern cost a round in #297 and #301.
  A provided default method returning `None`, an empty `Vec` or `false`
  is equivalent to its own mutant.
- **False red:** the `mutants (diff)` aggregator reports failure when
  its shards were only cancelled by a newer push (#259, #277, #279,
  #296). The game's `codeql-result` does the same, 11 false reds there.
- **Turnaround:** CI's answer comes in about 9 minutes and the fix loop
  has a median of 16 minutes. The cost is the extra full CI run each
  round, about 51% of all job-minutes went to replaced, failed or
  cancelled runs.

The gate is good: it found real gaps, `||` → `&&` and an unreached clamp
(#278, #313). What's missing is a look before the push. `cargo mutants
--list --in-diff` only lists mutants and runs nothing.

**A cancelled run is not a shard cut off by its time limit.** GitHub
marks a job past its limit cancelled too: that is how five weekly runs'
shards ended at the 6-hour limit (3553's Context). The diff shards have
`timeout-minutes: 90`. A shard cut off there has mutants nobody tested,
so it must stay a failure. The two are told apart by the run: a newer
push cancels the whole run (the `supersede` job of `changes.yml`,
ADR-0226 §3), so `cancelled()` is true; a job's time limit leaves the
run going, so it is false. This is read from the workflows, not run: the
scratch-branch run in Acceptance proves it.

Amended 2026-12-22 (audit): only a cancelled run goes quiet, a shard
that ran out of time still fails, and the equivalent mutants' section
shrinks to a few lines.

## Nick input

None.

## Scope

**In:**
- A `run-gates` and `work-ticket` §4 step: before the first push, run
  `cargo mutants --list --in-diff <(git diff origin/main)` (it lists,
  it runs nothing) and name, for each listed mutant in new code, the
  test assertion that kills it. Add a test for any with none.
- A few lines in `.claude/skills/run-gates/reference/mutants.md` on
  equivalent mutants: the pattern (a provided default returning `None`,
  `Vec::new()`, `false` or `()`, and a `Debug` impl), and that one is
  excluded in `.cargo/mutants.toml`'s `exclude_re` with its reason, in
  the same commit. That file already holds dozens, each with why: link
  it, don't copy it.
- **The result jobs go quiet only on a cancelled run.** `mutants-result`
  (`mutants.yml`) and `codeql-result` (`codeql.yml`) use `!cancelled()`
  in place of `always()`, so a run a newer push cancelled leaves them
  skipped. A needed job that is `cancelled` while the run goes on still
  fails, and the message says it ran out of time or was cancelled alone.
  Never read a cancelled shard as neutral.
- **`ci-result` too, if it is safe there.** It is the check `main`'s
  ruleset can require, and GitHub counts a skipped required check as
  passed. First check on a scratch PR what a run cancelled by hand on
  the PR's newest head leaves; if that could count as a pass, `ci-result`
  keeps `always()`, with a comment saying why. `crew-status` reads
  `ci-result` as `success` on pushes to `main` only, so a skip changes
  nothing there.
- The aggregator writes each MISSED mutant (file, line, replacement) to
  the job summary and as an annotation on the diff.
- **From 2053 (done):** the summary also gives the PR's counted lines
  (`cargo xtask pr-size --base HEAD^1`, the first line of its report),
  so how missed mutants follow a PR's size can be read from the runs.
  2053 measures; counting mutants against size is this ticket's.
- An ADR, or a line in an existing one, saying whether `site/snippets`
  stays under the diff mutants gate.

**Out (do not do):**
- Running mutants locally.
- Weakening the gate or adding `#[mutants::skip]` to pass it.
- The game's workflow (game#0150 does it).

**Either order with 3553:** if 3553 is done, there is no weekly full
mutation run, so the listing of missed mutants serves the diff run alone;
if not, the same: write it for the diff run.

**From 3547 (done):** `mutants.yml` is a workflow a game calls: put the
verdict step in its `mutants-result` job so a game's call gets it too. The
job's `needs` now has `gate`, and a caller's `save` job uploads outcome
lists of `caught` and `unviable` only, so the missed list needs its own
upload.

**Either order with 3740:** if 3740 is done, put the diff mutants'
verdict beside its `bites` summary, so a test no mutant reaches is
named next to it. If not, nothing to do (3740 links them).

## Implementation steps

1. Confirm that `cargo mutants --list --in-diff FILE` runs no tests and
   builds nothing (read the cargo-mutants docs for the version pinned in
   CI), and say so in `run-gates`.
2. Edit `mutants-result` in `.github/workflows/mutants.yml`: its `if:`
   and its message (Scope), and write `missed.txt` lines to
   `$GITHUB_STEP_SUMMARY` and as `::warning file=…,line=…::`
   annotations.
3. Change `codeql-result` the same way. Try `ci-result` on a scratch PR
   first (Scope).
4. Write the `run-gates` and `work-ticket` text, then run `pwsh -File
   scripts/sync-agent-skills.ps1`.
5. Decide `site/snippets` with an ADR (`write-adr`).

## Acceptance criteria

- [ ] A push that cancels a running diff-mutants run leaves the older
      run's `mutants (diff)` skipped, not failed (shown by a run link in
      the notes).
- [ ] A shard cut off by `timeout-minutes` leaves `mutants (diff)`
      failed, its message saying so (shown by a run on a scratch branch
      with a one-minute limit, linked in the notes).
- [ ] A missed mutant shows in the job summary with file and line.
- [ ] `run-gates` has the list-before-push step and the lines on
      equivalent mutants.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Workflow change shown by a CI run on the branch.
- zizmor stays clean.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

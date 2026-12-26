---
id: "3740"
title: "A guard is seen failing: cargo xtask tickets bites runs a fixed bug's guard tests at its PR's merge base, where they must fail, a done bug ticket carries a Bites: line, and the worker sees each new test fail before it counts"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3740 — A guard is seen failing

## Context

`AGENTS.md` rule 14 (ticket 3574): a fixed problem leaves a guard that
fails when it comes back, named on a `Guard:` line that
`crates/xtask/src/tickets/guard.rs` asks of a done bug ticket. Nothing
checks that the guard ever failed. A test that passes with the fix
reverted guards nothing.

Ticket 2925's report (`docs/research/2925-skills-as-glue.md`, row 46)
found the same habit in Lauren Tan's verification skills (each property
shown failing on a broken copy of the code), in Matt Pocock's ticket
and debugging skills (each criterion able to fail at the start), and in
Everything Claude Code's defect pipeline (all MIT). In our own words: a
check counts only after it is seen failing without the change, and
passing with it. Nick chose it on 2026-12-03 (`docs/decisions.md`,
*which of others' agent habits the studio's loop takes*).

The report budgets one CI build, at the base. The head needs none: a
guard that fails there already fails its own test job. A `Guard:` line is
free text today. It names a test by its bare name, or a `cargo xtask`
check, a clippy rule or a CI step, which this command can't run as a
test.

Amended 2026-12-22 (audit): CI runs only on a fixed bug's PR, builds only
the base, and is timed on real PRs; other tests are the worker's to see
fail.

## Nick input

None.

## Scope

**In:**
- **`cargo xtask tickets bites <id> | --pr <n>`**:
  - It reads the done ticket's `Guard:` lines. A Rust test is named
    `` `<package>::<path of the test>` ``. Any other guard is reported as
    "not a test", which its `Bites:` line settles by hand. A Python test
    is one of those.
  - In a temporary worktree at the PR's merge base, it overlays the
    test files the PR added or changed and their support files (the
    fixtures, test helpers and data under the tests' folders), and runs
    the named tests, building only their packages (`cargo test -p
    <package> <path>`).
  - Each test ends in one of three outcomes:
    - **bites**: it fails at the base;
    - **doesn't bite**: it passes at the base;
    - **inconclusive**: it doesn't compile at the base, it doesn't run on
      this system, it sits in a file that also changed code outside
      tests, or its base failure is in its setup rather than its
      assertion (a missing file, a panic before the test body's first
      check).

  An inconclusive test may be settled by a `Bites:` line naming the
  planted break (the hunk reverted) and its failing output.
- **A `bites` CI job**, on Linux, advisory at first. It runs only on a PR
  that moves a `bug` ticket whose `Guard:` line names a Rust test to
  `done/`, beside the fuzz and mutants jobs, with the shared cache. It
  waits on no other job. It writes its outcomes to the job summary. It
  never runs on Nick's machine (ADR-0166).
- **The two lines.** The ticket lint warns when a done `bug` ticket on
  the PR has a `Guard:` test but no `Bites:` line, and when its `Guard:`
  line names a Rust test the PR adds without its package. Older done
  tickets are left alone. The first warning becomes an error in a later
  PR, after about 30 PRs show how often it fires falsely.
- **`work-ticket` §3 and §4:**
  - each new guard or acceptance test is run once with the fix reverted
    (or before it exists), and the failing output's first line goes in
    the Progress note. For an acceptance test this is the whole check:
    CI's job reads guards only;
  - a "never", "always", "at most" or "after a crash" promise is
    written as a property or an exhaustive test over the real pure
    function, not as one example;
  - a counterexample found while working is fixed and kept as the guard
    (a named test of the shrunk value, a replay, a test bound; a
    `proptest-regressions` file alone is no guard: its line is only a
    seed, and draws another value once the strategy changes), never
    weakened away.
- **`write-ticket`:** a bug or concurrency ticket's *Tests required*
  names the property and its bound.
- Shuyi Crew's validator (crew#3714) may run `bites` on each box whose
  evidence is a test; nothing here waits on it.
- **Either order with 2055:** if 2055 is done, the `bites` job's summary
  sits beside the diff mutants' verdict, and `bites` reads that verdict
  to name a test no mutant reaches. If not, nothing to do (2055 links
  them).
- `sync-agent-skills.ps1 -Check`.
- **Either order with 3912:** if 3912 is done, the CI job and the
  `Bites:` warning ask of every done ticket `guard::needs_guard` says
  needs a guard (a `bug`, or one with `fixes:`), not only a `bug`; if
  not, nothing to do (3912 makes them call `needs_guard` when it lands).

**Out (do not do):**
- Mutation testing on Nick's machine, or as this job.
- A gate that fails a PR on `bites` alone, before the ratchet.
- Building the head, or judging a test that fails there: its test job is
  red.
- Rewriting old `Guard:` lines.

**Estimated size:** about 800 lines (code 380, tests 290, skills and
docs 130).

## Implementation steps

1. `tickets bites`: the `Guard:` lines read, the base worktree, the
   overlay, the three outcomes; the flaky list (`tools/flaky.ron`)
   excluded.
2. Fixture tests: a PR whose guard bites, one whose guard passes at the
   base, and one with a test that doesn't compile there.
3. The CI job and its summary. Time it on three merged bug PRs.
4. The warnings in `guard.rs`.
5. The skills' sections; `sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] On a fixture PR whose guard test passes at the base, `bites`
      reports "doesn't bite" for that test and no other.
- [ ] A test that doesn't compile at the base is inconclusive, not a
      bite.
- [ ] A `Guard:` line that names a `cargo xtask` check is "not a test",
      and nothing is built for it.
- [ ] A done bug ticket on the PR with a `Guard:` test and no `Bites:`
      line warns in the ticket lint.
- [ ] The CI job doesn't run on a PR that closes no bug ticket.
- [ ] On three merged bug PRs named in the completion notes, one with a
      guard in `shuyi-cli`, the job takes under six minutes each.
- [ ] `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the outcome rules; reading a `Guard:` line (a test, a check,
  several lines); both warnings.
- Integration: the three fixture PRs in a temporary repository.

## Completion notes

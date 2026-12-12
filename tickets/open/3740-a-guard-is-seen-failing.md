---
id: "3740"
title: "A guard is seen failing: cargo xtask tickets bites runs a PR's guard and evidence tests at its merge base, where they must fail, a done bug ticket carries a Bites: line, and the worker sees each new test fail before it counts"
type: infra
milestone: "Engine: studio"
tier: 2
model: opus-5.5 / gpt-6.1-sol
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

## Nick input

None.

## Scope

**In:**
- **`cargo xtask tickets bites <id> | --pr <n>`**:
  - It reads the done ticket's `Guard:` line and, for an engine ticket,
    the tests its acceptance evidence names.
  - In a temporary worktree at the PR's merge base, it overlays the
    test files the PR added or changed and their support files (the
    fixtures, test helpers and data under the tests' folders), and
    runs those tests.
  - Each test ends in one of four outcomes:
    - **bites**: it fails at the base and passes at the head;
    - **doesn't bite**: it passes at the base;
    - **inconclusive**: it doesn't compile at the base, it sits in a
      file that also changed code outside tests, or its base failure
      is in its setup rather than its assertion (a missing file, a
      panic before the test body's first check);
    - **broken at head**: it fails at the head, whatever it does at the
      base. This is reported as an error to fix, not a result about
      the guard, and has its own fixture.

  An inconclusive test may be settled by a `Bites:` line naming the
  planted break (the hunk reverted) and its failing output.
- **A `bites` CI job**, on Linux, advisory at first. It runs only on a
  PR that adds a `Guard:` or acceptance evidence, beside the fuzz and
  mutants jobs. It writes its outcomes to the job summary. It never runs
  on Nick's machine (ADR-0166).
- **The `Bites:` line.** The ticket lint warns when a done `bug` ticket
  has a `Guard:` test but no `Bites:` line. The warning becomes an
  error in a later PR, after about 30 PRs show how often it fires
  falsely.
- **`work-ticket` §3 and §4:**
  - each new guard or acceptance test is run once with the fix reverted
    (or before it exists), and the failing output's first line goes in
    the Progress note;
  - a "never", "always", "at most" or "after a crash" promise is
    written as a property or an exhaustive test over the real pure
    function, not as one example;
  - a counterexample found while working is fixed and kept as the guard
    (a `proptest-regressions` file, a replay, a test bound), never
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
- **Either order with 3912:** if 3912 is done, the `Bites:` warning asks
  of every done ticket `guard::needs_guard` says needs a guard (a `bug`,
  or one with `fixes:`), not only a `bug`; if not, nothing to do (3912
  makes it call `needs_guard` when it lands).

**Out (do not do):**
- Mutation testing on Nick's machine, or as this job.
- A gate that fails a PR on `bites` alone, before the ratchet.

**Estimated size:** about 900 lines (code 450, tests 300, skills and
docs 150).

## Implementation steps

1. `tickets bites`: the base worktree, the overlay, the three outcomes;
   the flaky list (`tools/flaky.ron`) excluded.
2. Fixture tests: a PR whose guard bites, one whose guard passes at the
   base, and one with a test that doesn't compile there.
3. The CI job and its summary.
4. The `Bites:` warning in `guard.rs`.
5. The skills' sections; `sync-agent-skills.ps1`.

## Acceptance criteria

- [ ] On a fixture PR whose guard test passes at the base, `bites`
      reports "doesn't bite" for that test and no other.
- [ ] A test that doesn't compile at the base is inconclusive, not a
      bite.
- [ ] A done bug ticket with a `Guard:` test and no `Bites:` line warns
      in the ticket lint.
- [ ] The CI job takes under six minutes on the fixture.
- [ ] `sync-agent-skills.ps1 -Check` passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the outcome rules; the `Bites:` warning.
- Integration: the three fixture PRs in a temporary repository.

## Completion notes

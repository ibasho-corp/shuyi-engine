---
id: "4750"
title: "CI's budget for the debug heap counter confirms a miss with a second measurement before it fails"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/alloc-count/benches/threads.rs"]
---

# 4750 — The heap counter's budget confirms a miss before it fails

> **For 0.2.0.**

## Context

CI's `test` job runs `cargo bench -p shuyi-alloc-count --bench threads --
--check` on Windows and Linux (the step *The heap counter's cost is in its
budget*, `.github/workflows/ci.yml`). It fails when the debug heap counter
costs more than its budget, which catches threads that write the same words
again ([ADR-0263](../../docs/adr/0263-the-heap-counter-counts-in-a-lane-for-each-thread.md),
ticket 4592, #1144).

On 2026-12-31 it failed by a hair on three pull requests that touch nothing
of the counter, and a rerun passed each time:

| Pull request | Runner | Measured | Budget |
| ------------ | ------ | -------- | ------ |
| #1279 | Windows | 11.4 ns | 11.3 ns |
| #1228 | Linux | 11.3 ns | 11.0 ns |
| #1282 | windows-latest | 8.8 ns | 8.0 ns |

Both sides of the comparison are measured, so both move: `over_budget`
(`crates/alloc-count/benches/threads.rs`) takes the budget on one thread as
`ALONE` (1.25) times what the old design adds in the same run, and on
several as `TOGETHER` (3.0) times what the counter adds on one. Each is the
middle of 21 turns. The regression the check is for is far larger than
these misses: 4592 measured 300 to 680 ns on 4 threads before its fix, and
about 10 to 23 ns after.

**From 4742 (done):** the budget is no longer measured against the old
design. It is a share of what the system's allocator takes in the same run
([ADR-0325](../../docs/adr/0325-the-heap-counters-budget-is-a-share-of-the-systems-allocator.md)):
`ALONE` and `TOGETHER` are gone, the rules are in
`crates/alloc-count/benches/threads/budget.rs`, which already returns the
thread count of each miss, and `crates/alloc-count/tests/budget.rs` tests
them. The tables of the three jobs above pass there, each by a quarter or
more. So no known miss is left for a second measurement to confirm: start
this only if the step fails again on a pull request that leaves the counter
alone, and drop it otherwise.

## Nick input

None.

## Scope

**In:**
- With `--check`, a run over its budget is measured a second time, in full
  and in the same process. The check fails only when the second measurement
  is over its own budget on a row of the same thread count.
- Both measurements' rows are printed, with a line that says the first was
  over and whether the second confirmed it, so a log still shows how often
  it happens.
- The decision is a pure function of the two lists of misses, tested with no
  clock.

**Out (do not do):**
- Loosening `ALONE` or `TOGETHER`, or a fixed allowance in nanoseconds.
- A second measurement when the first is in its budget.
- An entry in `tools/flaky.ron`: a rerun of the job would hide a real miss
  as well as this does, for far more time.

## Implementation steps

1. Split the measuring loop of `main` into a function that prints and
   returns the rows of every thread count.
2. Have `over_budget` return the thread count beside each message, and add
   the function that keeps the misses both measurements have.
3. In `main`, with `--check` and a miss, measure again and ask it.
4. Put the counter's old design (`SHARED`) in place of `COUNTING` in a local
   run and see that the check still fails.

## Acceptance criteria

- [ ] A miss that the second measurement doesn't repeat passes, and the log
      says so; one on the same thread count in both fails.
- [ ] A miss on 1 thread and then another on 4 passes, with both printed.
- [ ] `ALONE` and `TOGETHER` are unchanged.
- [ ] Step 4's run fails, its output quoted in the notes.
- [ ] Twenty runs of the step on each CI runner that has it pass, or the
      notes say what still misses and by how much. `calibrate.yml` can't run
      this step (it is part of `ci.yml`'s `test` job), so one commit of the
      pull request runs it twenty times in a row in `ci.yml`, and a later
      commit takes that out before the merge.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crate's clippy and tests pass locally.

## Tests required

- Unit: the function that confirms a miss, over the cases above. A bench
  target has no test harness here, so either the function runs its cases
  when the bench is started without `--bench` (as `cargo test
  --all-targets` does), or it lives where the crate's tests reach it.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Follow-ups:` line and a `Guard:` line.)*

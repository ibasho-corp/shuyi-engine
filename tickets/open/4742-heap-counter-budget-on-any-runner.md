---
id: "4742"
title: "The heap counter's budget fails a shared write on any runner, and passes an unchanged counter on any runner"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: none
completed:
---

# 4742 — The heap counter's budget on any runner

## Context

CI's `test` job runs *The heap counter's cost is in its budget*
(`.github/workflows/ci.yml`: `cargo bench -p shuyi-alloc-count --bench
threads --locked -- --check`, Ubuntu and Windows). It fails pull requests
that change nothing it measures. Upkeep: no release waits for it.

**The failure.** Pull request 1184 (ticket 3373) changes
`crates/app/src/audio`, `crates/sound`, `tools/sound-parity/README.md` and
tickets. At `c8cf3c380`,
[job 162019012857](https://github.com/ibasho-corp/shuyi-engine/actions/runs/52380302239/job/162019012857)
(`ubuntu-26.04`, 2026-12-28) failed: on 1 thread the counter added 16.9 ns
of CPU a call, over a budget of 11.6 ns, 1.25 times the 9.3 ns `shared
words` added in the same run. The run was steady: `counting` took 29.2 to
29.4 ns in 21 turns, `system alone` 12.2 to 14.9. On 4 threads the counter
added 16.2 ns, within its budget. A rerun of the job
([162035337606](https://github.com/ibasho-corp/shuyi-engine/actions/runs/52380302239))
passed: on 1 thread the counter added 10.2 ns and the shared words 27.7.

**The rules** (`over_budget` and its two constants,
`crates/alloc-count/benches/threads.rs`; [ADR-0263](../../docs/adr/0263-the-heap-counter-counts-in-a-lane-for-each-thread.md)
§7; ticket 4592, done). Each number is what an allocator adds to the
system's, the middle of 21 turns taken in turn:

1. On 1 thread, `counting` adds at most `ALONE` = 1.25 times what `shared
   words` (the design before ADR-0263, kept in the benchmark) adds.
2. On more threads, at most `TOGETHER` = 3 times what `counting` adds on 1.

**The regression the step was added for** is threads that write the same
words again, and so wait for each other: what 4592 removed, from the shared
counts and from `std`'s thread-local guard on `windows-gnu`. **Rule 2 is
what catches it:** on a runner's 4 threads `shared words` adds 78 to 600 ns
where `counting` adds 8 to 23. Rule 1 can't see it, as an atomic word that
only one thread writes is cheap. Rule 1 holds 4592's second bound, that
counting costs no more on one thread than the old design did.

**Why rule 1 moves.** Its yardstick is mostly atomic changes, whose cost
depends on the runner's processor; `counting` on one thread makes few
(ADR-0263, *Consequences*). Read from 24 passing jobs of 12 runs of `main`
and other branches on 2026-12-28:

| Runners | `shared words` over, 1 thread | `counting` over | Ratio |
| ------- | ----------------------------- | --------------- | ----- |
| atomics dear | 21.7 to 30.3 ns | 5.2 to 10.1 ns | under 0.45 |
| atomics cheap | 6.3 to 9.4 ns | 7.1 to 10.6 ns | 1.12 to 1.16 |
| the failed job | 9.3 ns | 16.9 ns | 1.82 |

So the budget itself moved from 7.9 to 37.9 ns, and on a runner with cheap
atomics an unchanged counter passes with under a tenth to spare. Why the
failed job's `counting` was 6 ns above any other seen is not known.

**Rule 2 has two weaknesses of its own**, both from using a small, noisy
1-thread number as its base:

- The passing jobs used up to 87% of its budget: a low 1-thread number
  leaves little room on 4.
- ADR-0263 §7 says one shared word adds 20 ns or more and is past it. With
  16.9 ns on 1 thread the budget on 4 was 50.7 ns, which such a word on top
  of 16.2 would pass.

**Seen before.** 3070 (done) was another timing assertion failed by where it
ran; 4732 (open) is the sound gate's mixer cell on a stalled runner. Neither
touches this benchmark, and this is the first failure of it that a ticket
records.

## Nick input

None.

## Scope

**In:**
- Both rules, so that each verdict depends on the counter's code and not on
  the runner's processor.
- A guard that proves both directions, in a test and on a runner.
- ADR-0263 §7 amended with the new rule, its numbers and why
  (the `write-adr` skill).

**Which way (the worker chooses, from numbers of both kinds of runner):**

| Way | For | Against |
| --- | --- | ------- |
| Counted instructions, as the bench gate does ([ADR-0081](../../docs/adr/0081-the-bench-callgrind-dumps-at-each-frames-end-a-profile-of-its-own-and-scenarios-as-test-inputs.md)) | For rule 1: the same number on each processor | A thread that waits for a cache line runs no more instructions, so it **cannot** replace rule 2. valgrind is Linux only, so Windows needs another answer for rule 1 |
| Another yardstick or a fixed bound for rule 1: one measured in the same run that costs what `counting` costs (not mostly atomics), or nanoseconds with the measured spread as the reason | Small change, both systems | A fixed bound follows the runner's speed; a new yardstick has to be shown steady on both kinds of runner |
| A wider `ALONE` | Smallest | The failed job needs 1.82 or more, which on a runner with dear atomics lets the counter cost 40 to 55 ns a call. Alone it guards little |
| More turns, or another statistic | | Doesn't answer this failure: it was 21 alternating turns with a tight spread. The number differs between machines, not between turns |

The likely shape, not a decision: rule 1 by instructions on Linux or by a
yardstick that doesn't follow the price of an atomic; rule 2 kept in time,
where the regression is many times the good number, with a base that a low
or high 1-thread run can't move (a floor, or a bound in nanoseconds).

**Out (do not do):**
- Removing the step or a system from it, `continue-on-error`, or a retry
  until it passes (`AGENTS.md` rule 6).
- A looser rule with no case that still fails.
- Changing the counter (`crates/alloc-count/src`). If a profile shows that
  16.9 ns is a real cost of the code, file it as a ticket.
- The sound gate's timings (4732, 4723).

**Estimated size:** about 350 lines (code 150, tests 150, docs 50).

## Implementation steps

1. Move the rules (`Cost`, `Row`, `ALONE`, `TOGETHER`, `over_budget`) into a
   file that a test target can include too, such as
   `benches/threads/budget.rs` with `#[path]` from a file under `tests/`: a
   `harness = false` benchmark runs no `#[test]`.
2. Add to the benchmark a deliberately slow allocator: the counter with one
   word that each call changes and all threads share, and a flag that judges
   it in `counting`'s place.
3. Take the numbers of `counting` and of the slow one on CI's Ubuntu and
   Windows runners, over enough runs to meet both kinds of processor (print
   the processor's name in the output, so a later failure says it).
4. Choose, change `over_budget`, and amend ADR-0263 §7. Correct the module's
   docs and the step's comment in `ci.yml`.
5. Run the slow allocator's check in the step or in a test, whichever is
   steady: it must fail there for the job to pass.

## Acceptance criteria

- [ ] A test feeds the rules the failed job's table (in Context) and it
      passes.
- [ ] The test passes a table of each kind of runner, and one whose 1-thread
      number is the lowest seen (5.2 ns) with 4 threads at the highest
      (22.5 ns).
- [ ] The test fails the table of one shared word on 4 threads, on a runner
      with cheap and with dear atomics, with 1 thread as high as 16.9 ns.
- [ ] The test fails a 1-thread cost that rule 1 is there to catch, and the
      notes say what that bound now is and why.
- [ ] On a runner, on both systems, the deliberately slow counter fails the
      check (the run linked).
- [ ] 20 runs of the step on each system pass, with their numbers and
      processors in the notes.
- [ ] The completion notes have a `Guard:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the rules on recorded and made-up tables, at, under and past each
  bound.
- CI: the slow counter failing, and the 20 passing runs.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:` line
naming the tickets it leaves or saying `Follow-ups: none`.)*

## Progress

- Steps 1 to 4's code is done: the budget is a share of the system's
  allocator's cost (`benches/threads/budget.rs`), tested in
  `tests/budget.rs`. Left: 20 runs of the final check with `calibrate.yml`,
  ADR-0325, the step's comment, taking `heap-counter` out of
  `calibrate.yml`, the notes.

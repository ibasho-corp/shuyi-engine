# ADR-0325: The heap counter's budget is a share of what the system's allocator takes

- **Status:** Accepted
- **Date:** 2027-01-01
- **Related tickets:** 4742 (this), 4592 (the counter's lanes and the first
  budget)
- **Amends:** ADR-0263 §7 (what the budget is measured against, its two
  bounds, and a check that it still tells)
- **Governs:** `crates/alloc-count/benches/`, `crates/alloc-count/tests/budget.rs`

## Context

- CI's `test` job holds what the heap counter adds to a call to the
  allocator, in nanoseconds of CPU (ADR-0263 §7). On one thread the bound was
  1.25 times what the design before it adds; on several, 3 times what the
  counter adds on one.
- **The first bound followed the price of an atomic change.** The old design
  is mostly those, and the counter has few. On CI's runners the old design
  adds 6 to 15 ns on some processors and 20 to 32 on others, where the
  counter adds 5 to 11 on all. On the first kind an unchanged counter had
  under a tenth to spare. Four jobs failed pull requests that changed nothing
  near: one read 16.9 ns, and three were over by under 1 ns (ticket 4750).
- **The second stood on a small number.** With 16.9 ns on one thread, 50.7 on
  4 were allowed, and a counter with one shared word would pass.
- Measured on 2027-01-01 with `calibrate.yml`, 20 runs on each system
  ([run 53194223919](https://github.com/ibasho-corp/shuyi-engine/actions/runs/53194223919)),
  on six kinds of processor on Windows and seven on Linux, and 20 more of the
  check as it is now
  ([run 53196438613](https://github.com/ibasho-corp/shuyi-engine/actions/runs/53196438613)).
  On one thread, over 620 processes on each system. Shares are of what a call to the system's
  allocator takes in the same run, on as many threads:

  | Added to a call | Linux | Windows |
  | --------------- | ----- | ------- |
  | 1 thread: the counter | 0.57 to 0.91 | 0.28 to 0.43 |
  | 1 thread: the old design, atomic changes dear | 2.04 to 2.78 | 0.95 to 1.48 |
  | 1 thread: the old design, atomic changes cheap | 0.58 to 1.21 | 0.26 to 0.59 |
  | 4 threads: the counter | 0.29 to 0.46 | 0.19 to 0.39 |
  | 4 threads: the counter with one word that all threads change | 0.67 to 2.66 | 0.62 to 1.67 |

  In 122 jobs of CI before it, the counter's share on 4 threads was 0.27 to
  0.43, and the old design's 2.8 or more.
- The job of 16.9 ns read 1.36 on one thread and 0.38 on 4. None of the
  1,240 processes came near the first number, so its cause isn't known. The
  three others read 0.89 on Linux, and 0.38 and 0.47 on Windows.

## Decision

1. **The yardstick is the system's allocator**, measured in the same run on
   the same number of threads. A runner's speed moves both alike, and the
   price of an atomic change moves neither.
2. **On several threads** the counter may add 0.55 of what the system's
   allocator takes, on both systems: between the counter's most, 0.46, and
   the least with one shared word, 0.62.
3. **On one thread** it may add 1.6 of it on Linux and 0.75 on Windows, whose
   allocator takes about twice as long. Each is at least 1.6 times the most seen
   but for the job of 16.9 ns, to leave room for one like it. It holds ADR-0263's promise where that
   matters: a counter as dear as the old design was where atomic changes are
   dear is over.
4. **The check also fails when the budget can't tell.** The old design is
   measured in the same run and must be over on several threads.
5. The rules are in `benches/threads/budget.rs`, which takes numbers and
   gives words. `tests/budget.rs` feeds it the runners' tables, both those
   that must pass and those that must not.
6. `-- --check --slow` judges the counter with one shared word in the
   counter's place, and fails. CI doesn't run it: its least share, 0.62, is
   too near the bound to hold on every run, where the old design's is five
   times it.
7. The benchmark prints the processor's name, so a failure says where it
   was.

## Consequences

- A pull request that leaves the counter alone passes on every processor
  CI's runners were seen to have.
- On one thread a cost that grows by less than about 1.6 times passes,
  and a counter that counts each call twice passes on most runners (a share
  of 1.1 to 1.63 on Linux, 0.62 to 0.82 on Windows).
- A new system, or a system with a new allocator, needs its own numbers.

## Alternatives considered

- **Counted instructions on one thread:** the same on each processor, but
  valgrind is Linux's alone, and a thread that waits runs no more
  instructions, so several threads need a time anyway.
- **The old design with plain loads and stores as the yardstick:** it adds
  only 2 to 5 ns, so the counter's share of it goes from 2.0 to 4.7, and a
  counter that counts twice reads as little as 3.8.
- **A bound in nanoseconds:** follows the runner's speed. On 4 threads the
  counter adds 8 to 25 and one with a shared word 23 to 118, so no number
  parts them.
- **Only a wider first bound:** the failed job needs 1.82 times the old
  design, which allows 40 to 55 ns where atomic changes are dear.

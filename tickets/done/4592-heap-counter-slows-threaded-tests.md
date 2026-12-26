---
id: "4592"
title: "Investigate the debug heap counter's cost when threads allocate at once, and choose a way that keeps a game's tests fast"
type: feature
milestone: MVP
tier: 1
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-24
touches: ["crates/alloc-count/**", "crates/app/src/backend.rs", "crates/cli/src/contract/session.rs", "crates/cli/src/bench.rs", "skills/shuyi-test/SKILL.md", "skills/shuyi-perf/SKILL.md"]
---

# 4592 — The debug heap counter when many threads allocate

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle). Nick asked for this
   ticket on 2026-12-24. The request is this engine ticket; no game ticket
   goes with it.
2. **The job:** a game's tests run on several threads without the engine's
   heap counter making them cost several times the CPU.
3. *(No friction review: a cost found by measuring.)*
4. **The generic shape:** a count of the heap that threads can add to at
   the same time without waiting for each other, or that is off where
   nothing reads it.
5. **An example from another genre:** a platformer plays each of its
   levels in a test of its own through the `Harness`. `cargo test` runs
   them on one thread a core, all in one process.

### What the code does

Read on 2026-12-24 at `cc9bea84d`. `crates/alloc-count/src` is the same
there as at `aec241574`, the revision that was measured.

- `global.rs` holds the program's one `#[global_allocator]`, a
  `CountingAlloc<System, Tagged>`. It is there when `debug_assertions` are
  on and `--cfg shuyi_no_heap_count` isn't given.
- `shuyi-app` and `shuyi-cli` turn that `global` feature on, and the
  `shuyi` crate's default `app` feature brings `shuyi-app`. So a game's
  debug test program has the counter too.
- Every count is one `AtomicUsize` shared by the process (`Word`,
  `counter.rs`), changed with `fetch_add`, `fetch_sub` and `fetch_max`,
  all `Relaxed`:

  | Call | Atomic writes to shared words |
  | ---- | ----------------------------- |
  | an allocation | 7: the calls, the live bytes, the peak; then the tag's live bytes, peak, blocks and allocated bytes |
  | a free | 3: the live bytes; the tag's live bytes and blocks |
  | a reallocation | 8 when it shrinks, 9 otherwise |

- `fetch_max` is called at every allocation, also when the peak doesn't
  rise.
- Nothing pads the words. A tag's four are 32 bytes together
  (`TagWords`, `counter/tagged.rs`), and the three totals are fields of
  one struct.
- The current tag is per thread (`counter/tags.rs`), but its counts are
  not. A thread that entered no tag counts under tag 0, `other`, and so
  does every other such thread.
- The per-thread calls (`counter/calls.rs`, `global::thread_reading`) are
  a `thread_local!` and share nothing.
- Each block also gets a header of `max(align, 8)` bytes for its tag.

**Inferred, not measured apart:** each of those writes needs its cache
line to itself on one core, so threads that allocate at once pass the
same few lines back and forth. The measurements below fit that, but no
profile was taken. How much is the peak, the totals or the tag's words is
not known either.

### What it costs

Measured on 2026-12-24 on the game's integration tests, at the engine's
`aec241574`. Windows 11, 24 logical cores, the game's crates at opt-level
2. Other builds ran on the machine at the time, so read the numbers as
rough. The same 21 tests, which draw many frames, in seconds of CPU:

| Build | 1 thread | 4 threads |
| ----- | -------- | --------- |
| counting | 42.9 | 88.9 |
| `--cfg shuyi_no_heap_count` | 32.4 | 32.3 |

- On one thread the counter adds about a third (10.5 s on 32.4). On four
  the run costs 2.75 times the CPU.
- The counting build run as 4 processes of one thread each took about
  47 s a process, close to the 42.9 s of one thread alone. So most of the
  extra cost on four threads comes from sharing one process.
- The whole suite, 276 tests on 4 threads: 543.6 s counting, 164.6 s
  without. The counting run was of a test program built one build earlier,
  so the two aren't an exact pair.
- With 24 threads, a build of the suite at opt-level 0 took 1,992 s of CPU
  against 781 s on one thread. How much of that is the counter was not
  measured.

### The way round today

A game can build with `--cfg shuyi_no_heap_count`. It loses the heap in
`cargo shuyi perf`, by tag and in total, and `bench` can't count its
instructions. Two more problems, found by reading:

- **Nothing points to it for this.** The `shuyi-perf` skill,
  `docs/contract.md` and `shuyi-app`'s docs name it only for a game with a
  global allocator of its own. The `shuyi-test` skill and the book's page
  on testing don't name it, or the cost.
- **The recipe they give may do nothing on Windows.** They say to put it
  under `[build]` as `rustflags`. A new game's `.cargo/config.toml` has
  `rustflags` under `[target.x86_64-pc-windows-gnu]`, and by Cargo's
  documentation a matching `target` entry is used in place of `build`'s,
  not added to it. A `RUSTFLAGS` variable replaces both, and so drops the
  template's linker flags. Not run: step 1 checks it.

### Who else pays

By reading only:

- **Any game on the default features** has the counter in its debug test
  programs, so it pays when they run on several threads of one process, as
  plain `cargo test` does. How much depends on how often it allocates.
- **The engine's own tests:** the test programs that link the counter
  (`shuyi-app`'s, `shuyi-cli`'s, Hello, Grid's and the allocation tests of
  other crates) share it the same way under `cargo test`. CI's `test` job
  runs them on nextest, a process for each test (`.config/nextest.toml`),
  so there the threads of different tests share nothing.

### Beside 4579

4579 found the same counters by reading and asks what they cost a parallel
`playtest`. Its fix leaves the pool's worker threads uncounted. A test
program has no such pool, so that fix doesn't reach it. 4579 also has
`Word::max` read before it writes, which would help here a little, and it
leaves counts per thread out of its scope, because they change what a peak
means. This ticket reopens that choice, since its threads are the test
harness's and the engine doesn't start them.

The two change the same files, so don't work them at the same time.
Neither needs the other: this ticket takes no work from 4579 and leaves it
none. The choice made here may change what 4579's fix can still gain, so
the notes say what the benchmark shows about it.

## Nick input

None.

## Open questions

- Q1 [technical] Which direction, or which two together? | default: the one that meets the budgets of Scope with the least change to what the numbers mean, chosen from step 2's numbers | settled by agent: A and D, ADR-0263
- Q2 [technical] (needs Q1) If the counts are split, what is the peak of a process with several threads? | default: exact while one thread allocates; with more, a stated bound on the error, written in `docs/contract.md` | settled by agent: ADR-0263 §3

## Scope

**In:**
- **A benchmark in the engine** of the counting allocator against the
  plain system allocator, on 1 thread, 4 threads and one a core. It
  allocates, grows and frees, some blocks freed on another thread, and
  gives CPU time and wall time for each. It has a budget, first proposed
  here and settled from step 2's numbers:
  - on 4 threads and on every core, the counter's overhead for each
    allocation is at most 1.5 times what it is on 1 thread;
  - on 1 thread it is no more than before.

  Settled (ADR-0263 §7): on 1 thread no more than before, but for a quarter
  of noise; on 4 and one a core at most 3 times what the counter adds on 1
  thread in the same run.
- **The choice** between the directions below, with the numbers, in an ADR
  that amends ADR-0046. They are directions, not decisions, and may be
  combined:
  - **A. Counts by thread or by shard, summed when read.** Each shard on
    cache lines of its own. The live bytes, blocks, calls and allocated
    bytes add up exactly, also when a block is freed on another thread
    (one shard goes below zero, the sum doesn't). The peak doesn't: the
    most live at once isn't the sum of each shard's most, and a peak
    looked for only at a reading misses a rise between two. A thread that
    ends must leave its counts behind. The tags' table is 256 rows, so
    its size times the shards matters.
  - **B. Count only when something reads it:** `perf`, a session, `bench`,
    the game's window, a budget test. A switch that is only read costs the
    threads no shared write. Blocks made while it was off have to be known
    when they are freed (their header can say so), and the live bytes then
    leave them out, or the switch has to be on before the first one.
  - **C. Off by default in test programs.** A dependency can't see that it
    is built for a game's tests (`cfg(test)` is the tested crate's alone),
    so this needs B's switch, a feature or a cfg the template sets. A test
    of the heap by tag, or of a budget, must be able to turn it on.
    `global::thread_reading` shares nothing and may stay on.
  - **D. Words:** a line in the book's page on testing and in the
    `shuyi-test` and `shuyi-perf` skills, saying what the counter costs,
    how to turn it off, and what is lost.
- **D is done whatever else is chosen**, for what cost is left, with a
  recipe that works on each host the template builds on.
- For the game: nothing breaks. `shuyi_no_heap_count` stays. The game's
  PR that moves the pin follows this one and takes its own cfg out.

**Out (do not do):**
- The playtest pool's threads left uncounted: 4579.
- The speed of the system's allocator, or another allocator in its place.
- Fewer allocations in the engine's frame: 3221.
- Turning `debug_assertions` off in test programs to lose the counter: the
  tests need them.
- Running a game's tests on nextest by default.

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. Check what Context calls inferred or not run: a profile of threads
   allocating under the counter, on Windows and Linux; and whether
   `[build]`'s `rustflags` reach a new game's build on each host.
2. Write the benchmark and take the numbers before any change, on a quiet
   machine. Measure the parts too: without the peak, without the tags,
   with only the totals.
3. Try A and B as far as the benchmark needs, choose, and write the ADR
   (the `write-adr` skill).
4. Build the choice in `crates/alloc-count`: `Word` in `counter.rs`,
   `Tagged` in `counter/tagged.rs`, and `global.rs`. A target without
   atomics keeps its plain cells, and the Playdate's one counter
   (`crates/playdate/src/device/alloc_sdk.rs`) its counts.
5. If the counting can be off, turn it on where it is read: `shuyi-app`'s
   `backend.rs`, `contract/session.rs` and `bench.rs`. An answer that
   wasn't counted says so in `limits`, never a zero.
6. Hold the budget in a check that runs in CI. Compare the two allocators
   in the same run, so another machine's speed doesn't matter.
7. Correct the docs: ADR-0046's consequences, `docs/contract.md`,
   `shuyi-app`'s crate docs, the book's page on testing and the two
   skills.

## Acceptance criteria

- [x] The notes hold the benchmark's table, before and after, for 1
      thread, 4 and one a core, on Windows and Linux.
- [x] The benchmark is in the repository with its budget, and CI fails
      when the overhead goes past it.
- [x] An ADR says which directions were chosen, why, and what each
      number means with several threads.
- [x] The numbers `cargo shuyi perf` gives stay right: on a run with known
      allocations, the live bytes, the peak and the rows by tag are what
      they were before, and the tests of a session, `bench` and `perf`
      pass with their expected values unchanged.
- [x] Threads that allocate, grow and free at once, some blocks freed on
      another thread and some threads ended, leave the live bytes and
      every row exact.
- [x] A build or a run that doesn't count says so, and shows no zeros.
- [x] The book's page on testing and the `shuyi-test` and `shuyi-perf`
      skills say what the counter costs a test program and how to turn it
      off, with a recipe checked in a new game on Windows and Linux.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the counts of one thread, exact, the peak too; a block freed on
  another thread; a thread that ends with blocks still live.
- Property: the model test in `counter/tests.rs`, extended to the chosen
  design.
- Integration: `perf` and a heap snapshot on the toy game, with the same
  numbers as before; if the counting can be off, that each reader turns
  it on.
- The benchmark's budget, in CI.

## Completion notes

**Chosen: A and D** (ADR-0263). Each thread counts in a lane of its own,
with plain loads and stores, and a reading adds the lanes up. The live bytes
keep a shared part that a lane moves its change to at 32 KiB.

**The cause was two things, not one.** The shared counts were what the
ticket read. The other was the thread-locals the ticket says share nothing:
on `windows-gnu`, `std` 1.100 changes one word of the whole process at each
use of a `thread_local!`, and the counter used three a call. A counter that
counts nothing and reads its tag cost 760 ns a call on 24 threads there. So
the counter now keeps its thread's state behind a slot of its own on
Windows.

**The benchmark.** Nanoseconds of CPU a call to the allocator takes; "over"
is what it adds to the system's allocator in the same turn. Each number is
the middle of 21 turns, and each cell gives three such runs. "Before" is
`e2b54c0cf`'s counter under the same benchmark. Local: Windows 11, 24 cores,
`windows-gnu`, with other sessions' cargo builds and a vendor tool running
(94 to 100% load); the runs of before and after alternate. CI: hosted
runners, four virtual processors, before and after on one runner.

| Machine | Threads | Before, over | Now, over |
| ------- | ------- | ------------ | --------- |
| Local | 1 | 51.3, 46.5, 50.4 | 8.4, 4.3, 4.6 |
| Local | 4 | 510, 449, 680 | 9.1, 6.2, 9.1 |
| Local | 24 (one a core) | 2,505, 2,445, 2,899 | 9.4, 5.5, 3.3 |
| CI Linux | 1 | 29.5, 29.6, 28.6 | 9.9, 9.9, 9.9 |
| CI Linux | 4 (one a core) | 348, 357, 340 | 22.8, 22.4, 23.2 |
| CI Windows, msvc | 1 | 27.5, 27.4, 24.3 | 6.8, 6.9, 6.9 |
| CI Windows, msvc | 4 (one a core) | 182, 181, 168 | 12.1, 13.3, 12.7 |
| CI Windows, gnu | 1 | 22.3, 21.1, 20.6 | 9.0, 9.1, 9.2 |
| CI Windows, gnu | 4 (one a core) | 338, 325, 314 | 19.0, 19.3, 21.0 |

The parts of the old design, over, locally, the middle of three runs on 1, 4
and 24 threads: all of it 49.2, 595, 2,844; without the peaks 42.7, 504, 2,355;
without the tags 34.8, 485, 2,343; two totals alone 31.4, 452, 2,132;
the header alone 1.2, 1.3, 8.6. Each part here still used the old thread-locals.
With thread-locals that share nothing, in an earlier form of the benchmark:
24, 300 and 1,361 for all of it, 8, 147 and 729 for two totals alone.

On macOS (Apple silicon, one run, by the clock, as the benchmark can't read
the CPU time there): on one thread 3.9 before and 7.5 now, on 4 threads 61.7
and 3.2.

**Hello, Grid's 129 tests** at opt-level 2, seconds of CPU, three runs
alternating, local:

| Threads | Before | Now |
| ------- | ------ | --- |
| 1 | 3.7, 4.4, 3.3 | 2.2, 2.1, 2.4 |
| 4 | 6.9, 6.1, 5.2 | 3.0, 2.0, 2.4 |
| 24 | 19.8, 12.7, 14.6 | 2.8, 2.2, 2.3 |

Tarrowby Idle's own tests were not run.

**The recipe:** in a new blank game on Windows, `rustflags` under `[build]`
did nothing: the heap was still counted. Under `[target.'cfg(all())']` it
turns the counter off, keeps the template's linker flags, and `run --perf`
says the heap isn't counted. The same on CI's Linux. The game's tests pass
on both.

**4579:** a thread left uncounted would save about 6 ns a call. 4579 says so
now, and its step 3 has nothing left to save.

**One lane** (the web, no `std`): the counter's tests that need no thread now
run on `wasm32-wasip1` in CI's `determinism` job, and it builds for
`thumbv7em`.

Deviations:
- The profile of step 1 is the benchmark's parts, each measured alone, not a
  profiler's.
- The budget on several threads is not 1.5 times the counter's own cost on
  one thread. On 4 threads it is 1.1 to 2.0 locally and 1.8 to 2.3 on a
  runner, where the system's allocator alone takes 2 to 4 times the CPU too.
- On one thread it is no more than before on the machines of the table, and
  a little more on some of CI's runners, whose atomic changes are cheap: 10.2
  against 8.9 (Linux) and 10.1 against 9.6 (Windows, msvc), in the pull
  request's own runs. On 4 threads there it is 16.2 against 215 and 20.4
  against 181. On Apple silicon it is more too, as above.
- A peak is no longer exact when another thread allocates or frees between
  two readings: off by at most 64 KiB for each thread that does
  (`a_peak_is_within_its_bound_when_another_thread_frees`).
- B was measured only as the header alone, its least cost.
- Nick moved the ticket into 0.1.0 (`D-2026-12-24.2`): `milestone: MVP`,
  `tier: 1`, and 2005's `blocked_by`.

For Nick: a game gets this by moving its engine version. Tarrowby Idle then
takes its own `shuyi_no_heap_count` out, if it has one.

Size: 2,480 counted lines, as over 540 are the benchmark and 550 the tests of threads at once, and the design can't land without either.
Guard: the `test` job's *The heap counter's cost is in its budget* on Windows and Linux, and `threads_at_once_count_in_lanes_of_their_own` in `crates/alloc-count`.
Follow-ups: none
Behaviour: shuyi-alloc-count, shuyi-app, shuyi-cli: the heap's peak, in total and by tag, is exact while one thread allocates and frees between two readings, and otherwise within 64 KiB for each thread that does; live bytes, blocks, allocated bytes and calls stay exact.
Behaviour: shuyi-alloc-count, shuyi-app, shuyi-cli: each thread that allocates in a debug build takes 8 KiB for its counts, uncounted.
Coordinated: told 2005 (`aeb4799ed191dab3c`) before the first edit

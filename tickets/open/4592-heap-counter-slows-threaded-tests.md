---
id: "4592"
title: "Investigate the debug heap counter's cost when threads allocate at once, and choose a way that keeps a game's tests fast"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
blocked_by: []
nick_input: none
completed:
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

- Q1 [technical] Which direction, or which two together? | default: the one that meets the budgets of Scope with the least change to what the numbers mean, chosen from step 2's numbers | open
- Q2 [technical] (needs Q1) If the counts are split, what is the peak of a process with several threads? | default: exact while one thread allocates; with more, a stated bound on the error, written in `docs/contract.md` | open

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

- [ ] The notes hold the benchmark's table, before and after, for 1
      thread, 4 and one a core, on Windows and Linux.
- [ ] The benchmark is in the repository with its budget, and CI fails
      when the overhead goes past it.
- [ ] An ADR says which directions were chosen, why, and what each
      number means with several threads.
- [ ] The numbers `cargo shuyi perf` gives stay right: on a run with known
      allocations, the live bytes, the peak and the rows by tag are what
      they were before, and the tests of a session, `bench` and `perf`
      pass with their expected values unchanged.
- [ ] Threads that allocate, grow and free at once, some blocks freed on
      another thread and some threads ended, leave the live bytes and
      every row exact.
- [ ] A build or a run that doesn't count says so, and shows no zeros.
- [ ] The book's page on testing and the `shuyi-test` and `shuyi-perf`
      skills say what the counter costs a test program and how to turn it
      off, with a recipe checked in a new game on Windows and Linux.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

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

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

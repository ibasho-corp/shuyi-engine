# ADR-0263: The heap counter counts in a lane for each thread, summed when read

- **Status:** Accepted
- **Date:** 2026-12-24
- **Related tickets:** 4592 (this), 4579 (the playtest pool's threads),
  3064 and 3065 (the counter and its tags), 3929 (a thread's own calls)
- **Amends:** ADR-0046 §9 (how the counting allocator counts, and what its
  peak means with several threads)
- **Governs:** `crates/alloc-count/`

## Context

- Every debug build of a game counts its heap (ADR-0046 §2, §9), so its
  test programs do too. `cargo test` runs a game's tests on one thread a
  core of one process. Tarrowby Idle's tests cost 2.75 times the CPU on 4
  threads that they cost uncounted (ticket 4592).
- **The counts were words the whole process shared.** An allocation
  changed seven, a free three. A core needs a cache line to itself to
  change it, so threads that allocate at once wait for each other.
- **The thread-locals were shared too, on `windows-gnu`.** That target has
  no native thread-locals. In Rust 1.100 each use of a `thread_local!`
  there runs `std`'s `guard::enable`
  (`library/std/src/sys/thread_local/guard/windows.rs`), which adds to and
  takes from one atomic word of the process. The counter used three a
  call: the current tag, and the thread's own calls. Found by measuring a
  counter that counts nothing and reads the tag: on 24 threads it cost
  760 ns a call.
- `crates/alloc-count/benches/threads.rs` measures it: nanoseconds of CPU
  added to a call to the allocator, the middle of 15 to 21 runs, taken in
  turn with the system's allocator alone. On Windows 11 (24 cores,
  `windows-gnu`, other builds running); ticket 4592's notes have the
  whole tables, Linux's too:

  | Threads | Before | Of it, shared counts | Now |
  | ------- | ------ | -------------------- | --- |
  | 1 | 50 | 34 | 5 to 8 |
  | 4 | 477 | 290 | 6 to 9 |
  | 24 | 2,549 | 1,221 | 9 |

- Among the shared counts no part is the cause: without the peaks 4
  threads still cost 199 ns, without the tags 177, with only two totals
  136.
- The standard library lets a global allocator use `thread_local!`
  (`GlobalAlloc`, *Re-entrance*).

## Decision

1. **A lane for each thread** (`counter/lanes.rs`). A thread takes a free
   lane at its first call and gives it back as it ends. It counts there
   with plain loads and stores, on cache lines no other thread writes, and
   a reading adds the lanes up. The next thread to take a lane goes on from
   the counts it finds, so nothing is moved when a thread ends. There are
   64, and one more for the threads past those and for a thread being torn
   down, changed atomically.
2. **The live bytes keep a shared part.** A lane holds back under 32 KiB
   (`STEP`) of change and then moves it to a word the threads share. Small
   blocks seldom do; a block of 32 KiB or more does each time.
3. **What each number means with several threads:**

   | Number | With several threads |
   | ------ | -------------------- |
   | live bytes and blocks, allocated bytes, calls | exact, also for a block freed on another thread or by a thread that ended; a reading taken while others allocate may miss what they are counting |
   | the peak, in total and by tag | exact while one thread allocates between two readings; otherwise within 64 KiB, either way, for each thread that does |
   | a thread's own calls | exact, as before |

   `App` reads the counter each frame, so a game whose other threads
   allocate nothing in a frame has an exact peak.
4. **Tags' tables are made when needed.** A lane's counts by tag take 8
   KiB, asked of `System` the first time the lane counts in a counter.
5. **Our own slot on `windows-gnu`** (`counter/thread.rs`). What a thread
   keeps (its tag, its calls, its lane) is one `thread_local!`. There, its
   address is also kept in a slot of `TlsAlloc`'s, read with
   `TlsGetValue`, so `std`'s guard runs once a thread and not three times a
   call.
6. **One thread, one lane.** Without `std`, without atomics, or on the web
   there is one lane and its table is inside the counter: the Playdate's
   counts are as they were.
7. **The budget is a check.** `cargo bench -p shuyi-alloc-count --bench
   threads -- --check` runs in CI's `test` job on Windows and Linux. The
   yardstick, measured in the same run, is the old design kept in the
   benchmark. On one thread the counter may add no more to a call than it
   did, and on 4 and one a core at most 1.5 times that. The ticket first
   proposed 1.5 times the counter's own overhead on one thread: it is met
   (table above), but a few nanoseconds are too near a runner's noise to
   fail a build on.

## Consequences

- A game gets it by moving its engine version. No public item changes, and
  `--cfg shuyi_no_heap_count` stays for a game with an allocator of its
  own, or for the few nanoseconds left.
- A peak with several busy threads is no longer exact to the byte.
- A counter that isn't the program's global one is 20 KiB, and each thread
  that allocates adds 8 KiB, which the counter doesn't count.
- `unsafe` grows by three Windows calls and a pointer to a thread-local
  that lives until the thread ends.
- More than 64 threads allocating at once share the last lane, and wait
  for each other there as all did before.
- Other `thread_local!`s used on a hot path cost the same shared word on
  `windows-gnu`; this decision covers the counter's alone.

## Alternatives considered

- **Count only when something reads it** (the ticket's B): free where
  nothing reads, but the live bytes leave out the blocks made before the
  switch, each reader has to turn it on first, and a test that reads the
  heap makes the whole process pay again. Its cost off, a header and a
  tag, is 1 to 3 ns a call, against 5 to 9 for counting always.
- **Off by default in test programs** (C): a dependency can't see that it
  is built for a game's tests, so each game would have to set it.
- **Lanes shared by several threads, changed atomically:** no owner to
  track, but every change is an atomic one, most of today's cost on one
  thread, and two threads in a lane wait for each other.
- **The peak from the sum of each lane's own peak:** far too high once
  threads take turns; **from readings alone:** misses a rise between two.
- **Padding the shared words apart:** each is still written by all.
- **Finding the thread by its stack or `std::thread::current`:** the first
  is a guess, and the second is a thread-local too.

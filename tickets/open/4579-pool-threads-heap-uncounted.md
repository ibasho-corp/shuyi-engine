---
id: "4579"
title: "Measure what the debug heap counter costs a parallel playtest, and leave the pool's threads uncounted if it is over a tenth"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/alloc-count/src/counter/tagged.rs", "crates/alloc-count/src/counter/tags.rs", "crates/alloc-count/src/counter.rs", "crates/cli/src/pool.rs"]
---

# 4579 — The heap counter under a parallel playtest

## Context

Found by the audit of 2026-12-22, by reading the code. **The cost is not
measured, so step 1 may end this ticket.**

`cargo shuyi` in a new game runs its tool program as a debug build
(`templates/shuyi-default/base/.cargo/config.toml`). A debug build's
global allocator is `CountingAlloc<System, Tagged>`
(`crates/alloc-count/src/global.rs:37-39`, ADR-0046). `playtest` and
`autobalance` then play their tries on one thread a core in that process
(`crates/cli/src/pool.rs`).

Each allocation changes seven process-wide atomic words
(`counter/tagged.rs:61-67,160-185`): the calls, the live bytes and their
peak, then the tag's live bytes, peak, blocks and allocated bytes. Each
free changes three, and a reallocation eight or nine. A thread that
entered no tag counts under tag 0, so every thread of the pool writes the
same few cache lines at each allocation. Only one core can write a line at
a time, so rules that allocate often (a cloned state, a `Vec` of events
for each command) may gain little from more threads.

Neither operation reads these counts. Their readers are the sessions
(`contract/session.rs:677,688`), `bench` and the game's window
(`crates/app/src/backend.rs`).

What is unknown: how often a real game's rules allocate at opt-level 0,
and how much the system's allocator limits the threads by itself.

**From 4592 (done):** the paragraphs above describe the counter before it.
Each thread now counts in a lane of its own (ADR-0263), so the pool's
threads no longer write the same words. On 24 threads the counter adds 6 to
11 ns of CPU to a call where it added about 2,500, and a block's header
alone, which stays when a thread is uncounted, is 1 to 3 ns of it. So step
1's measurement will probably end this ticket. A peak is now touched only
when a lane moves bytes on: step 3 has nothing left to save. Steps 4 to 6, if they are done, change
`counter/tagged.rs` as it is now.

## Nick input

None.

## Scope

**In:**
- The measurement of step 1, in the completion notes.
- If the counter costs over 10%: a tag whose blocks are counted nowhere,
  entered by the pool's worker threads.

**Out (do not do):**
- Counts per thread, summed when read: 4592 did them.
- The counts of a session, `bench`, `perf` or the window: they stay exact.
- The per-thread calls (`counter/calls.rs`): they share nothing, and tests
  read them.
- Building the tool program optimized (3342, 3384).

## Implementation steps

1. **Measure, on a quiet machine, before any code.** One entrant at a
   time, so that how the pool shares out entrants plays no part:
   - Snake with `--entrant lookahead`, which clones its state, and Hello,
     Grid with `--entrant walk`;
   - each with `--threads 1`, `4` and one a core, `--no-history --json`,
     and enough tries for 5 seconds or more on every core;
   - each in the normal debug build, then built with
     `RUSTFLAGS="--cfg shuyi_no_heap_count"`.

   Compare the stage's `seconds`, the middle one of three runs. The second
   build is the most this ticket can gain.
2. **If it gains under 10% on every core in both games**, write the numbers in the notes and in ADR-0046's consequences, and mark
   the criteria of steps 4 to 6 `(not done: dropped, <the numbers>)`.
3. Nothing left to do since 4592.
4. `tags::UNCOUNTED: u16 = u16::MAX`, a new public constant. Test for it
   before `slot`, which folds every number over 255 into `OVERFLOW`:
   - `alloc_tagged` writes the tag in the block's header, and changes no
     shared word;
   - `dealloc` of a block marked so subtracts nothing;
   - `realloc` has four cases. Counted to counted is as now. Uncounted to
     uncounted changes nothing. Counted to uncounted takes the whole old
     size away. Uncounted to counted adds the whole new size.

   The header decides, so a block made on a worker and freed on the main
   thread, or the other way round, leaves the counts exact.
5. `tags::enter` keeps `UNCOUNTED` as the current tag when it is already
   current, and returns it. Otherwise a span or a decode inside a try
   would turn the counting on again.
6. `pool::run_until`'s workers enter it as they start, when
   `global::COUNTING` and there is more than one thread. Fix the docs that
   say the counter counts every thread (`global.rs:21`, `OVERFLOW` in
   `tags.rs:41`, ADR-0046).

## Acceptance criteria

- [ ] The notes hold a table of `seconds` for both games, both builds and
      the three thread counts, and the decision of step 2.
- [ ] If steps 4 to 6 were done: on every core, the normal build is within
      5% of the `shuyi_no_heap_count` build.
- [ ] A test holds that two threads allocating, growing and freeing under
      `UNCOUNTED`, some blocks freed on the other thread, leave
      `live_bytes`, `peak_bytes` and every row as they were.
- [ ] A test holds that a tag entered under `UNCOUNTED` counts nothing.
- [ ] `a_tag_past_overflow_counts_there` passes unchanged (`slot(1000)` is
      still `OVERFLOW`).
- [ ] The counts of a session, `bench` and `perf` are as before: their
      tests pass unchanged.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `realloc`'s four cases.
- Property: the model test in `counter/tests.rs` with `UNCOUNTED` added to
  `RUN_TAGS` (line 491), its blocks in no row.
- Unit: the pool's workers run under `UNCOUNTED` with two threads. This is
  the check that keeps the gain.

## Completion notes

*(Filled in by the session that completes the ticket.)*

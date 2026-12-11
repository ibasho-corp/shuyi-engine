---
id: "3929"
title: "A test that counts the heap's calls counts its own thread's, so libtest's main thread can't fail it"
type: bug
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-11
---

# 3929 — A test that counts the heap's calls counts its own thread's, so libtest's main thread can't fail it

## Context

On PR #870 (CI run 48733692332, head `d3b0c137c`, job 149808902060,
`test (ubuntu-latest)`), `shuyi-sound`'s
`render_allocates_nothing_and_a_stream_costs_the_same_however_long`
(`crates/sound/tests/mix_alloc.rs`, line 113) failed: "a render
allocated", left 4, right 0, "finished in 0.00s". The PR changed only
CI workflow files; the test passed three runs out of three on Windows.

Why: the global heap counter (`shuyi_alloc_count::global`, ticket 3064)
counts the whole process, and `Counts::allocs` is every thread's calls.
The test's header says "One test: the counter is the whole process's,
so nothing runs beside it", but something does: libtest runs the test
on a thread of its own, and its main thread keeps working after it
spawns it (it records the running test, its timeout, and blocks on its
channel, which allocates its waiting context on first use). The failure
came on the first counted render, 0.00 s in: the main thread's
bookkeeping landed inside the window. Which thread wins depends on the
scheduler, so Linux lost and Windows didn't.

Every test that asserts an exact count of the process-wide calls has
the same race (a grep of `global::reading` in test files, 2026-12-11):

- `crates/sound/tests/mix_alloc.rs`: `allocs == 0` and `live_bytes`
  unchanged around a render;
- `crates/assets/tests/walk_alloc.rs`: `allocs() == 0` around ten
  walks (ticket 2268);
- `crates/assets/tests/lang_load.rs`: `allocs() == 2` around
  `Lang::new`.

3064's notes chose a whole-process counter because counting by thread
"would need thread-locals inside the allocator". The memory tags
(`crates/alloc-count/src/counter/tags.rs`) since put one there: the
current tag, a `const`-initialized `Cell` with no destructor, which the
allocator reads on every call. A per-thread count of calls costs the
same. None of this was fixed before (`tickets/done`, `git log`: no
earlier flake of these tests); `tools/flaky.ron` doesn't list them.

The fix can't be `harness = false` for the three tests: ticket 3925
moves CI's `test` job to nextest, which lists a binary's tests through
libtest's `--list`, and the mutation gate's baseline already runs
nextest over `shuyi-sound` and `shuyi-assets`.

## Nick input

None.

## Scope

**In:**
- `shuyi-alloc-count`: a per-thread count of the calls each thread makes
  to a `CountingAlloc` (any one, tagged or not): `alloc`,
  `alloc_zeroed` and `realloc` as `allocs`, `dealloc` as `frees`. With
  `std` a `thread_local!` `Cell` with a `const` initializer and no
  destructor, as the current tag's; without `std` one static, as the
  current tag's. Read and reset by `calls::take()` in a new public
  module `calls`, returning a new `ThreadCalls { allocs, frees }`
  (`#[non_exhaustive]`, a constructor of ADR-0039 that takes no two
  neighbouring numbers, ADR-0151: `ThreadCalls::new()` and
  `with_allocs`/`with_frees`).
- `global::thread_reading()`: `Some(calls::take())` in a build that
  counts, `None` otherwise, as `global::reading()`.
- The three tests above count with `global::thread_reading()`, and their
  headers no longer say nothing runs beside them.
- The guard: a test in `xtask` that reads every test file of the
  workspace (`tests/` folders and `tests.rs` files under `crates/` and
  `examples/`) and fails on one that calls `global::reading`, naming
  `global::thread_reading` instead; and a unit test in `global` where a
  second thread allocates throughout while this thread's count stays 0.
- The crate's docs say what a thread's count is for.

**Out (do not do):**
- Per-thread live bytes or peaks; a per-thread count in `FrameRecord`
  or the contract's heap counts.
- `harness = false` (Context).
- Tests that read tags' rows (`global::rows`) under a tag of their own:
  a tag is entered per thread, so another thread never adds to it.

## Implementation steps

1. `crates/alloc-count/src/counter/calls.rs`: the thread-local cells,
   `allocated()`, `freed()` and `take()`; `pub mod calls` re-exported
   from `lib.rs`. `ThreadCalls` in `lib.rs` beside `Counts`.
2. Count in `CountingAlloc`'s two `GlobalAlloc` impls (`counter.rs`,
   `counter/tagged.rs`): each `alloc`, `alloc_zeroed`, `realloc` and
   `dealloc` call.
3. `global::thread_reading()` and its unit test.
4. The three tests move to it.
5. The xtask guard test.

## Acceptance criteria

- [x] `global::thread_reading()` stays at zero allocs while another
      thread allocates (unit test).
- [x] `mix_alloc`, `walk_alloc` and `lang_load` count their own thread.
- [x] The xtask test fails on a test file that calls `global::reading`.
- [x] The book's chapter is updated (2802), or the completion notes have
      a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-alloc-count`): a thread's count ignores another
  thread's calls; a tagged and an untagged counter both count.
- Unit (`xtask`): the guard over the workspace.

## Completion notes

What was done:

- `shuyi-alloc-count`: a public module `calls` counts each thread's own
  calls to a `CountingAlloc`, tagged or not (`counter/calls.rs`): a
  `thread_local!` pair of `Cell<u32>` with `const` initializers and no
  destructor, as the current tag's, or one static each without `std`.
  `calls::take()` reads and resets them as a `ThreadCalls { allocs,
  frees }` (`#[non_exhaustive]`, `new()`, `with_allocs`, `with_frees`).
  Both `GlobalAlloc` impls count each `alloc`, `alloc_zeroed`, `realloc`
  and `dealloc`. `global::thread_reading()` gives it in a build that
  counts.
- `mix_alloc`, `walk_alloc` and `lang_load` count their own thread.
  `mix_alloc`'s check that a render's live bytes stay the same became
  "no `dealloc` on this thread" beside "no `alloc`": the same promise,
  read without the other threads.
- Why it failed: libtest's main thread allocates after it spawns the
  test's thread (its record of the running test and its timeout, its
  channel's waiting context), and on Linux CI that work landed inside the
  first counted render, 0.00 s in. `lang_load`'s `parse_count` was
  already per thread.
- The cold read raised 14 questions (9 technical, 5 fact); all were
  settled in the code (the live-bytes check, `parse_count`, the
  no-`std` static, the guard's own needle) or need no change (no Book or
  skill page names the counter's API; `ThreadCalls` is
  `#[non_exhaustive]`). None is left open.

Guard: `xtask`'s `heap_counts::no_test_counts_every_threads_calls`
fails on any test under `crates/`, `examples/` or `templates/` (a test
file, a `*_tests.rs`, or an inline `#[cfg(test)]` module) that names
`global::reading`, by path or in a `use global::{…}` group; `global`'s
`a_threads_reading_counts_only_its_own_calls` fails if a thread's
reading counts another thread's calls.

Breaking: none (additive: `calls`, `ThreadCalls`,
`global::thread_reading`).

Book: no chapter names the heap counter's API.

Skills: no skill names the heap counter's API.

Follow-ups: none.

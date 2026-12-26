---
id: "4501"
title: "playtest and autobalance give each try to the next free thread, so a slow bot is no longer held to a fixed share of the cores"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/pool.rs"]
---

# 4501 — The pool hands out the next try

## Context

Found by the audit of 2026-12-22, by reading the code. Six auditors found
it independently. Nothing was timed.

`pool::run_until` (`crates/cli/src/pool.rs:69`) splits its work list by a
fixed stride: thread `w` takes items `w`, `w + threads`, `w + 2 × threads`
and so on. `played` (`crates/cli/src/contract/playtest.rs:703-706`) lays
the list out seed by seed, every entrant of a seed together. So item `i`
belongs to entrant `i mod E`, and when the number of entrants `E` divides
the number of threads, **each thread plays one entrant for the whole
run**. In general an entrant's tries reach only `threads / gcd(E, threads)`
of the threads.

Snake shows it (`examples/snake/src/tools.rs:68-77,131-141`). It has two
entrants. `random` taps a direction. `lookahead` tries 5 moves of 30 steps
every 4 steps, about 37 more simulated steps for each real one. On 24
threads, 12 play every `lookahead` try while the other 12 finish their
`random` tries and stop.

Where it costs:

- `playtest`: with `E` dividing the threads, a slow bot taking `s` a try
  and the others `f` each, the tries take `N·s·E / T` today and
  `N·(s + (E − 1)·f) / T` when they are shared out. The ratio is
  `E·s / (s + (E − 1)·f)`: 20/11 = 1.8 for two bots, one 10 times slower;
  40/13 = 3.1 for four bots, one 10 times slower. It is at most `E`.
- `autobalance` calls `played` for each evaluation
  (`crates/cli/src/contract/autobalance.rs:190`), so it pays at each.
- `--time`: only the first seeds that every entrant finished are judged
  (`playtest.rs:716-720`). The slow bot gets a part of the threads, and
  the fast bot's tries past its progress are thrown away.

Bots that cost the same gain nothing. A run with few tries for each thread
gains less, since its longest try bounds it: `autobalance`'s quick runs
play a fifth of the tries.

The stride came with 2532 (done), whose list was entrant by entrant. 3785
(done) made it seed by seed, for `--time`, which lined the stride up with
the entrants. No ADR names the stride as a choice.

## Nick input

None.

## Scope

**In:**
- `pool::run_until` hands out indexes from one shared `AtomicUsize`. A
  free worker takes the next one.
- The promises in its docs stay: answers in the work list's order, the
  first error in that order, every item before a failed one played, no
  item started past `until`, a panic resumed on the calling thread, and a
  report that never depends on the thread count.
- The doc comment of `run` (lines 20-26), which describes the stride.

**Out (do not do):**
- A panic in a try as an answer that names its seed (4078 does it, in
  `played`).
- The games' own worker pool (3344).
- Playing several `autobalance` settings at once.
- The order `played` lays the tries out in: `--time` needs it.

## Implementation steps

1. Measure first, on a quiet machine with at least 8 threads: Snake's
   `playtest --tries 200 --no-history --json`, three runs. Note the
   stage's `seconds` and each entrant's `seconds_per_try`. The second pair
   gives `s` and `f`, and so the ratio to expect.
2. In `run_until`, add `let next = AtomicUsize::new(0)` beside `failed`.
   Each worker loops:
   - `let i = next.fetch_add(1, Ordering::Relaxed)`;
   - stop when `work.get(i)` is `None`, when `i > failed`, or when
     `late()`;
   - else play, time and push the item as now.

   Indexes go out in rising order, so every item before a failed one has
   been taken already. A worker never skips an index under `failed`, so
   the first error stays the first.
3. Update the docs of `run`. The module's own text stays right.
4. Write the guard test, then measure again as in step 1.

## Acceptance criteria

- [ ] The guard test below fails on the stride and passes on the counter.
- [ ] The pool's tests of the order, the first error, the count heard, the
      time limit and the panic pass unchanged.
- [ ] Snake's report is equal on `--threads 1`, `2`, `3` and `8`, the
      times left out.
- [ ] The completion notes give `seconds` before and after, the threads
      and the expected ratio. The measured ratio is at least three
      quarters of the expected one, or the notes say what holds it back.
- [ ] `grep -n "2 × threads" crates/cli/src/pool.rs` finds nothing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit, the guard (`pool.rs`): 16 items on 4 threads. An odd item returns
  at once. An even item adds its thread's id to a shared set and waits on
  a `Condvar` until the set holds 3 ids, or returns an error after 30
  seconds. Under the stride only threads 0 and 2 ever take an even item,
  so it fails; it must not hang and must not compare wall times.
- Unit: with a limit already past, nothing starts (there today).
- Integration: the equal reports on several thread counts, if no test in
  `contract/playtest/tests.rs` holds it already.

## Completion notes

*(Filled in by the session that completes the ticket.)*

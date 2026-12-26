---
id: "3579"
title: A test that times the machine is listed with its margin, and the flaky ledger takes local sightings
type: bug
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3579 — A test that times the machine is listed with its margin, and the flaky ledger takes local sightings

## Context

Tests that judge wall-clock time, or the load of the machine, have
failed one after another, each fixed alone (the survey in 3574):

- `a_fight_draws_fast` (3056): a ratio of times, failed on the wasm job
  (2396) and then under coverage (3070);
- `perf_on_an_attached_session_answers_as_on_a_headless_one` (2555)
  failed under load, with 3,824 frames dropped (3431, done);
- the preview's 200 ms deadline (3542, done).

`tools/flaky.ron` (2064) takes CI's sightings only, so the local ones
each became a ticket with no record, and nothing tells the writer of
the next timing test about the others.

**Most time limits in tests are harmless.** A search of `crates/` on
2026-12-22 finds about 20 asserts that `elapsed()` is under a bound. Most
bounds are 10 to 20 s and only stop a test waiting forever. The ones a
loaded machine can break are few: 500 ms in `crates/app/tests/net.rs`
(lines 338 and 351) and `crates/app/src/link/tests.rs:271`; 1 to 4 s in
`net.rs` (219 and 402), `crates/cli/src/mcp/child/tests.rs` (509 and 539)
and `crates/cli/src/test_port_tests.rs:50`; and `a_fight_draws_fast`'s
ratio. A list that mixes the two kinds tells the next writer nothing.

**One more test of 3431's kind.** `perf_follow_writes_a_line_for_each_frame_the_build_ran_and_sums_them_up`
(`crates/cli/src/contract/attach/tests.rs:414`) follows a live `LinkHost`
for a real second and asserts that no frame was dropped. The host runs
about a frame a millisecond and a read holds 600, so a client held up for
0.6 s fails it. It has no recorded failure. It names no clock, so no
finder of `elapsed()` sees it.

**From 3958 (done):** the ledger's cells are `Job`, `Test`, `Matrix`,
`Log(job, text)` and `Step(job, step)`, and `cargo xtask flaky
sightings` (weekly in `flaky-sightings.yml`) counts CI's sightings from
the runs' first attempts. Local sightings, and the timing tests' list,
stayed out of it for this ticket.

Amended 2026-12-22 (audit): limits of 10 s or more pass unlisted, so the
list holds only the risky tests, and the follow test is fixed here.

## Nick input

None.

## Scope

**In:**
- A finder in `crates/xtask`, run as one of its tests, over the tests of
  `crates/`. It finds an assert that a time is under a bound: `elapsed()`,
  or a variable set from it in the same function, or the timeout of a
  `recv_timeout` whose failure fails the test. Then:
  - a bound of 10 s or more is a hang guard and passes;
  - a lower bound (`elapsed() >= 1 s`) passes, as load only lengthens a
    time;
  - any other bound must be in the new `tools/timed-tests.ron`, with its
    margin and why it holds on a loaded machine, a coverage build and
    wasm32.

  It reads a `Duration` literal, a named constant and a sum of the two. A
  bound it can't read counts as tight. A helper that takes its bound as a
  parameter (`poll_until` in `net.rs`) is listed once, with the tightest
  bound its callers pass.
- A test the finder can't see (a ratio, a live host) may be listed by
  hand. The finder fails an entry whose test is gone.
- The follow test above holds under any load, and
  `connections_that_say_nothing_are_capped`
  (`contract/attach/serve/tests.rs:478`) loses its 300 ms sleep: one
  thread accepts and counts the connections in order, so the 17th is
  judged after the 16.
- `tools/flaky.ron` takes a local sighting too (where, the command,
  the machine's load), and `run-gates` says to write one.

**Out (do not do):**
- Rewriting any other listed test: the list records them; their own
  tickets fix them.

## Implementation steps

1. Write the finder and its tests; run it and list what it finds. The
   tests the Context names are the ones known today, not the whole list.
2. In the follow test, set `perf_since` to `Some(0)`, so the count starts
   at the build's first frame. Assert that `perf_next` equals the frame
   lines plus `follow.dropped`, and that there is at least one frame line.
   Keep `one_each` for when nothing was dropped, and the checks of the
   snapshots, the summary and the file.
3. Take the sleep out of `connections_that_say_nothing_are_capped`.
4. Extend `tools/flaky.ron`'s schema and its lint for local sightings.
5. Edit `run-gates`, *When CI fails but local passes*.

## Acceptance criteria

- [ ] A new test that asserts `elapsed()` under 500 ms and isn't listed
      fails the finder; the same test with 20 s passes.
- [ ] Each entry of `tools/timed-tests.ron` names its margin and why, and
      no hang guard is in it.
- [ ] The follow test passes with the host made to run 1,000 frames
      between two reads (as `Host::running(1_000)` does); the old assertion
      fails there (both in the notes).
- [ ] A local sighting can be written in `tools/flaky.ron` and passes its lint.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the finder on a tight bound, a hang guard, a lower bound, a sum of
  constants, a bound it can't read, a listed test and a stale entry.
- Unit: the two attach tests, rewritten as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*

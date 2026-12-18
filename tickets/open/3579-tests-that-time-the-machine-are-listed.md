---
id: "3579"
title: A test that times the machine is listed with its margin, and the flaky ledger takes local sightings
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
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
- the MCP forwarding tests: 2063 ran them 200 times, saw nothing and
  changed nothing; `dropping_a_forwarded_server_ends_it` failed later
  (open 3409);
- `perf_on_an_attached_session_answers_as_on_a_headless_one` (2555)
  failed under load (3431); the preview's 200 ms deadline (3542).

`tools/flaky.ron` (2064) takes CI's sightings only, so the local ones
each became a ticket with no record, and nothing tells the writer of
the next timing test about the others.

**From 3958 (done):** the ledger's cells are `Job`, `Test`, `Matrix`,
`Log(job, text)` and `Step(job, step)`, and `cargo xtask flaky
sightings` (weekly in `flaky-sightings.yml`) counts CI's sightings from
the runs' first attempts. Local sightings, and the timing tests' list,
stayed out of it for this ticket.

## Nick input

None.

## Scope

**In:**
- A check (in the engine lint or `cargo xtask`) that finds tests that
  compare `Instant`, `elapsed()`, `Duration` deadlines or `recv_timeout`
  against a bound, and fails one not listed in a new
  `tools/timed-tests.ron` with its margin and why it holds on a loaded
  machine, a coverage build and wasm32.
- `tools/flaky.ron` takes a local sighting too (where, the command,
  the machine's load), and `run-gates` says to write one.
- 3409 and 3431's tests listed, or fixed so they time nothing.

**Out (do not do):**
- Rewriting every listed test: the list records them; their own
  tickets fix them.

## Implementation steps

1. Write the finder and its tests; run it and list what it finds.
2. Extend `tools/flaky.ron`'s schema and its lint for local sightings.
3. Edit `run-gates`, *When CI fails but local passes*.

## Acceptance criteria

- [ ] A new test that asserts on `elapsed()` and is not listed fails the check.
- [ ] Each listed test names its margin and why.
- [ ] A local sighting can be written in `tools/flaky.ron` and passes its lint.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the finder on a test with `elapsed()` against a bound, one with
  none, and a listed one.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*

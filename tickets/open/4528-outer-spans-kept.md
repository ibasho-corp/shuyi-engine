---
id: "4528"
title: "A frame with more than 64 spans keeps its outer spans, and every perf answer says when spans were left out"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/perf.rs", "crates/ui/src/ctx.rs", "crates/cli/src/contract/perf.rs", "crates/cli/src/contract/run.rs", "crates/cli/src/contract/attach.rs", "crates/cli/src/mcp/host.rs", "docs/contract.md", "skills/shuyi-perf/SKILL.md"]
---

# 4528 — Outer spans are kept, and a perf answer says when spans were left out

## Context

Found by the audit of 2026-12-22, by reading the code.

A game marks a part of its frame with `ctx.span("turn", …)`, and a frame's
record keeps at most `MAX_SPANS`, 64 (`crates/ui/src/perf.rs:57`).
`PerfState::close_span` (`perf.rs:828`) asks for room when a span **ends**,
so an outer span always asks after the spans inside it.

**What goes wrong.** A `turn` span around a loop with a `unit` span for
each of 100 units ends 101 spans in a frame. The first 64 `unit` spans take
every place. `turn` is dropped, and it is the one that says what the turn
cost.

**Nothing says so.** The record counts the rest in `spans_dropped`, but no
code under `crates/cli/src` reads it: a search finds one test's literal.
`contract::perf::summary` (`crates/cli/src/contract/perf.rs:214`) sums the
kept spans, so the answer says `unit` ran 64 times a frame and has no
`turn`. The `shuyi-perf` skill tells an agent to mark the code it suspects
and read the summary, so it reads a wrong count and no hint.

3063 (done) added the cap. Its test
(`crates/ui/src/perf/tests.rs:130`) uses only spans side by side, so it
doesn't see this.

## Nick input

None.

## Scope

**In:**
- **A span's place is taken when it opens.** `PerfState` counts the spans
  open that will be kept (`reserved`). `open_span` answers the start, the
  depth and whether it is kept: `spans.len() + reserved < MAX_SPANS`.
  `close_span` pushes a kept one and gives its place back; one that isn't
  kept adds to `spans_dropped`. So a span that is kept is never pushed out
  by those inside it.
- The order of the kept spans (as they ended), the trace's format and the
  cap stay as they are.
- `reserved` is 0 again in `begin_frame`, in `end_frame` and in
  `set_clock(None)`. A clock taken away inside a span must not leave a
  place taken in the next frame.
- **A limit in every perf answer.** `perf::spans_limit(&[FrameRecord]) ->
  Option<String>` beside `dropped_limit`: how many spans past 64 in a
  frame weren't kept, in how many frames, and that the spans' counts and
  totals are therefore low. It goes in `limits` in the four places that
  make them: `perf_of` (`contract/run.rs:372`), `perf_limits`
  (`contract/attach.rs:555`, which the one-off read and the follow both
  call), and MCP's `perf` (`mcp/host.rs:575`).
- The docs that state the cap: `MAX_SPANS`, `Ctx::span`
  (`crates/ui/src/ctx.rs:1578`), `docs/contract.md` (about line 1701) and
  `skills/shuyi-perf/SKILL.md` (about line 105), each with one sentence:
  an outer span is kept before those inside it.

**Out (do not do):**
- Raising the cap, or summing the dropped spans by name. The new limit
  says the inner counts are low; it doesn't mend them. Write a ticket if a
  game needs the whole count.
- Comparing two traces (4069), and the profiler in the debug view (2325,
  parked).

## Implementation steps

1. Write the failing test: one outer span around 100 inner ones. The outer
   one is in the record, 63 inner ones are, and `spans_dropped` is 37.
2. Change `PerfState` and `Ctx::span`.
3. Add `spans_limit` and call it in the places above.
4. The docs and the skill.

## Acceptance criteria

- [ ] **Guard:** the test of step 1 passes, and so does one with three
      spans nested around 100: all three are kept.
- [ ] A clock set to `None` inside an open span, then set again: the next
      frame keeps 64 spans.
- [ ] The records of a frame of 64 spans or fewer are the same as before
      (the existing perf tests pass unchanged).
- [ ] `run --perf`, `attach` with a perf read, `attach --perf-follow` and
      MCP's `perf` each have the new limit for a record with
      `spans_dropped` above 0, and don't have it otherwise.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-ui`): the nested cases, and the clock taken away mid-span.
- Unit (`shuyi-cli`): `spans_limit` for no record, none dropped and some
  dropped; the limit in the four answers.

## Completion notes

*(Filled in by the session that completes the ticket.)*

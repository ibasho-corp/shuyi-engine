---
id: "4069"
title: "shuyi perf --against: two traces compared, the frame times' p50 and p99 and each span ranked by how much it grew, so an agent knows what a change made slower"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/perf.rs", "docs/contract.md"]
---

# 4069 — shuyi perf --against: what a change made slower

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 14) found that Talos Engine gives its agent `profile.blame`,
`profile.diff` and `profile.explain`
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

Shuyi's traces (`docs/contract.md` §Perf traces) give each frame's
times, the game's spans (`ctx.span`) and the heap, as JSON lines from
`run --perf`, MCP's `perf`, an attached build or a trace file. The
frame profiler in the debug view (2325) is parked. An agent that made a
change and wants to know whether it made the game slower, and where,
has to diff two traces itself.

## Nick input

None.

## Scope

**In:**
- `shuyi perf --against <trace> [<trace>]`: compares a baseline trace
  (the first) with a new one (the second, or the one this run makes as
  `run --perf` does).
- Answers: for each of `update_us`, `draw_us`, `paint_us` and
  `frame_us`, the p50, p99 and worst of each trace and the change; for
  each span name, its calls per frame and its p50 and p99 time in each,
  ranked by the growth of its total time per frame; spans only in one
  trace listed apart; and the heap's peak in each.
- A `--fail-over <percent>` makes the answer not ok when `frame_us`'s
  p99 grew by more than that, for a CI step.
- The answer says frame times depend on the machine (a limit), and
  only traces from the same machine are worth comparing.

**Out (do not do):**
- The debug view's graph (2325, parked).
- Sampling profiles or call stacks: only the spans the game marks.

## Implementation steps

1. Read `crates/cli/src/contract/perf.rs` and the trace's line types.
2. Read two traces into per-name statistics (integer percentiles by
   sorting, no floats in the counts; ratios as per mille).
3. The ranking and the answer type (`#[non_exhaustive]`, a constructor,
   ADR-0039).
4. The flags, text form and MCP input.
5. `docs/contract.md`'s *Perf traces* gains *Comparing two traces*; the
   `shuyi-perf` skill names it.

## Acceptance criteria

- [ ] Two hand-written traces where span `ai` doubles rank `ai` first,
  with both p50s right.
- [ ] A span only in the new trace is listed as new.
- [ ] `--fail-over 10` fails when `frame_us`'s p99 grew 20% and passes
  when it grew 5%.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the percentiles and the ranking over fixed traces.
- Integration: `perf --against` with one trace and a headless run.

## Completion notes

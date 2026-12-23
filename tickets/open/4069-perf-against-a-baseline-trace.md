---
id: "4069"
title: "shuyi run --perf --against: a run compared with an earlier trace, the frame times' p50 and p99 and each span ranked by how much it grew, so an agent knows what a change made slower"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/perf.rs", "crates/cli/src/contract/run.rs", "crates/cli/src/mcp/outputs.rs", "docs/contract.md"]
---

# 4069 — shuyi run --perf --against: what a change made slower

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 14) found that Talos Engine gives its agent `profile.blame`,
`profile.diff` and `profile.explain`
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

Shuyi's traces (`docs/contract.md` §Perf traces) give each frame's
times, the game's spans (`ctx.span`) and the heap, as JSON lines from
`run --perf-out`, MCP's `perf`, an attached build or a trace file. The
frame profiler in the debug view (2325) is parked. An agent that made a
change and wants to know whether it made the game slower, and where,
has to diff two traces itself.

The comparison belongs to `run`. There is no command `shuyi perf`:
`perf` is a session tool of the MCP server, which reads the running
session's records, and `dispatch` refuses it on the command line
(`crates/cli/src/contract/dispatch.rs:169`). `run` already takes the
script, the start options, `--perf` and `--perf-out`, and answers a
`PerfSummary`. The percentiles exist too: `shuyi_ui::perf::spread`.

Amended 2026-12-22 (audit): the comparison is a flag of `run --perf`, not
of a `shuyi perf` command that doesn't exist, and it uses `spread`.

## Nick input

None.

## Scope

**In:**
- `shuyi run --perf --against <trace.jsonl> [--fail-over <percent>]`, and
  `against` and `fail_over` in `RunInput`, so MCP's `run` has them too.
  `--against` turns `--perf` on, as `--perf-out` does; `--fail-over`
  without `--against` is refused (`SH0001`). `path_fields`
  (`crates/cli/src/mcp/outputs.rs`) classes `against` as read.
- The baseline is a trace an earlier `run --perf-out` wrote, played with
  the same script. A line that isn't a `PerfLine`, or a file with no
  frame, is refused, naming the file and the line.
- The answer's `perf` gains an optional `change`: for each of `update_us`,
  `draw_us`, `paint_us` and `frame_us`, the p50, p99 and worst of each
  trace and the change; for each span name, its calls per frame and its
  p50 and p99 time in each, ranked by the growth of its total time per
  frame; spans only in one trace listed apart; and the heap's peak in
  each.
- It is made from the two lists of records, not from two `PerfSummary`
  values: a summary keeps only five spans, with no percentiles. The
  function, `perf::compare(before, after)`, plays nothing, so a later
  command can compare two saved traces with it.
- `--fail-over <percent>` makes the answer not ok when `frame_us`'s p99
  grew by more than that, for a CI step.
- Limits: times are this machine's (`perf::TIMES`); a trace keeps only
  its last 600 frames (`PERF_FRAMES`), so a longer run is compared by its
  end; and when one trace counts the heap and the other doesn't, they may
  come from a debug and a release build, whose times can't be compared. A
  trace doesn't say its build, and this ticket doesn't change its format.

**Out (do not do):**
- A command that compares two saved traces with no run.
- The debug view's graph (2325, parked).
- Sampling profiles or call stacks: only the spans the game marks.

## Implementation steps

1. Read `crates/cli/src/contract/perf.rs`, `perf_of` and the trace file in
   `contract/run.rs`, and `PerfLine` and `spread` in
   `crates/ui/src/perf.rs`.
2. The reader of a trace's lines into records, and `perf::compare` over
   two lists of them, with `spread` for every percentile. Ratios are per
   mille, in integers.
3. The ranking and the answer type (`#[non_exhaustive]`, a constructor,
   ADR-0039).
4. The two flags, `RunInput`'s fields, the text form, the schemas.
5. `docs/contract.md`'s *Perf traces* gains *Comparing with an earlier
   run*; the `shuyi-perf` skill names it.

## Acceptance criteria

- [ ] Two hand-written traces where span `ai` doubles rank `ai` first,
  with both p50s right.
- [ ] A span only in the new trace is listed as new, and a sixth span is
  compared too.
- [ ] `--fail-over 10` fails when `frame_us`'s p99 grew 20% and passes
  when it grew 5%.
- [ ] A baseline with no heap counts against a run that has them answers
  the limit about the builds.
- [ ] A file that is no trace is refused, naming its first bad line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `perf::compare` and the ranking over fixed traces; the reader on
  a bad line.
- Integration: `run --perf-out`, then `run --against` that file, headless.

## Completion notes

---
id: "4542"
title: "A perf summary names its slowest frames, with each one's parts and longest spans"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/perf.rs", "docs/contract.md", "skills/shuyi-perf/SKILL.md"]
---

# 4542 — A perf summary names its slowest frames

## Context

Found by the audit of 2026-12-22, by reading the code.

`PerfSummary` (`crates/cli/src/contract/perf.rs`) answers a spread for each
part of the frame: `p50`, `p99`, `worst` and `mean`. No frame's number is in
it. The `shuyi-perf` skill says a `worst` far above the `p99` is a stutter,
and then nothing says which frame it was, which part took the time or what
ran in it.

`spans` doesn't help either. It ranks by total time and keeps five
(`TOP_SPANS`), so a span that ran once for 40 ms loses its place to spans
that take 0.2 ms on every one of 600 frames.

So the agent opens the trace: up to 600 lines of about 250 bytes, 150 KB, to
find one line. A script over the file is cheaper, but is one more thing to
write each time.

While there: `docs/contract.md` (end of *Perf traces*) says of `SHUYI_PERF`
that "a build without debug tools logs why and writes nothing". It logs
nothing: `perf_file::start` returns before it reads the variable
(`crates/app/src/perf_file.rs`), on purpose, so the shipped program doesn't
hold its name.

## Nick input

None.

## Scope

**In:**
- **`SlowFrame`** in `contract/perf.rs`: `frame`, `work_us` (`frame_us`
  less `present_us`), `times` (`FrameTimes`), `spans` (its three longest
  `SpanEvent`s, longest first, ties by name) and `allocs` (null where the
  heap isn't counted). An answer's type: `#[non_exhaustive]`,
  `deny_unknown_fields`.
- **`PerfSummary::slowest: Vec<SlowFrame>`** (`#[serde(default)]`): the
  three frames with the most `work_us`, most first, ties by the lower frame
  number. Fewer when fewer were measured.
- **Why the wait is left out**, in the field's doc: `present_us` is the swap
  and the wait for the next frame, which is most of a fast frame. So
  `slowest[0]` may be another frame than the one behind `frame.worst`, and a
  stall in the driver's swap shows in `present` alone.
- `summary` fills it, so `run --perf`, MCP's `perf`, and `attach` with
  `--perf-since` and `--perf-follow` all answer it.
- **The text** gains, after the summary's line: `slowest work: frame 412,
  38.4 ms (update 38.1 ms, span ai 36.9 ms)`. It names the frame's largest
  part and its longest span, if it has one.
- `docs/contract.md`: the field, and the wrong sentence about `SHUYI_PERF`.
- `skills/shuyi-perf/SKILL.md`, step 1: read `slowest`, then play to that
  frame (`--frames`) and look at it with `frame-png`.
- **Either order with 3788:** if 3788 is done, its `perf` default already
  answers `slowest`, as this ticket describes it, so nothing is added
  twice; if not, nothing to do (3788 reads it).

**Out (do not do):**
- Comparing two traces (4069 does it).
- Changing which records `perf` answers by default (3788 does it).
- More than three frames, or a flag for the number.

## Implementation steps

1. Add the type and the field, and fill it in `summary` with one pass and a
   sort of the records' indexes.
2. The text line, and its tests in `perf/tests.rs`.
3. Regenerate the schemas (`cargo shuyi schema --out crates/cli/schemas`)
   and add the `versions.json` line. `PerfSummary` is in the output schemas
   of `run`, `step`, `perf` and `attach`, and `TOOLS_LIST_BUDGET`
   (`crates/cli/src/mcp.rs`) counts each: if the list goes over, make room
   in those schemas' words first. The budget never rises.
4. Docs and the skill.

## Acceptance criteria

- [ ] For 600 hand-made records where frame 412 has a span of 36.9 ms that
      ran once, and another span has the larger total, `slowest[0]` names
      frame 412 and that span, and `spans` may not hold it.
- [ ] A frame with a long `present_us` and little work isn't in `slowest`.
- [ ] Two frames of equal work are in the order of their numbers.
- [ ] `run --perf --json` on Hello, Grid answers three frames whose numbers
      are in the trace `--perf-out` wrote, with the same times. The notes say
      how many bytes `slowest` adds to that answer.
- [ ] The tool list is within its budget, and `cargo xtask contract` finds
      no break.
- [ ] `docs/contract.md` no longer says a build without debug tools logs why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases above in `crates/cli/src/contract/perf/tests.rs`; records
  with no heap; one record.
- Snapshot: the text line.

## Completion notes

---
id: "3788"
title: "At the next contract break, a session's answers carry only what is new by default, and events and attach leave the MCP tool list"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3788 — New-only answers by default, and two fewer tools

## Context

The harness audit of 2026-12-13 (see 3945's Context), on the `shuyi`
MCP server's tools. Three findings change what the contract answers, so
they go together, in one break (ADR-0150 gathers breaks).

1. **The expensive default.** `step`, `scene` and `events` answer
   `all` by default: the whole scene, the frame's text, every event and
   sound since the start, the log's last 500 lines and the modules, on
   every call. 3467 measured an agent stepping 50 times reading the
   first frame's events 50 times, added `answer: "new"`, and left the
   flip out: "Changing the default to `"new"` … a break; write it in the
   next break's batch". No ticket did. Meanwhile every agent has to
   learn from `INSTRUCTIONS` to opt in on every call.
2. **`events` repeats `step`.** `EventsOutput`'s fields (events,
   frames, new_problems, run, since, sounds, sounds_added) are all in
   `StepOutput`; a `step` with no script and `frames: 0` plays nothing
   and answers the same. One more tool to list, read and choose
   between.
3. **`attach` repeats `start` with `link`.** Two MCP routes reach a
   running debug build: `attach` (2521) and `start` with `link` plus
   the session tools (2560, later), which cover step, frame_png,
   scene-as-text, perf and stop "through `attach`'s own connection"
   (`crates/cli/src/mcp/attached.rs`). `attach.output.json` is about
   26 KB. Only `perf_follow` has no session route.

The post's tool guidance: avoid overlapping, single-purpose tools;
merge near-duplicates. `expect` (refusing a step on a game that moved)
is a correctness boundary and stays.

**Either order with 4018:** if 4018 is done, the "only what is new" answers read its session cursors; if not, 4018 adds them first or after.

## Nick input

None. Breaks are batched as ADR-0150 says; this ticket is that batch's
part for the session.

## Scope

**In:**
- `answer` defaults to `"new"` for `step`, `scene` (session) and the
  attached session; `"all"` is the opt-in. A session's first answer is
  whole, as today.
- `events` leaves the session tools; `STEP`'s description says a `step`
  with no script and `frames: 0` reads the session. Today `events`
  keeps its own events cursor apart from the log's
  (`crates/cli/src/mcp/host.rs`, where a `frame_png` then
  `events(new)` answers `since: F` and `step(new, frames: 0)` answers
  `since: 0`): `step`'s answer takes over the events boundary, so a
  `step` with `frames: 0` answers what `events(new)` did, tested on
  that sequence.
- `attach` leaves the MCP tool list; `shuyi attach` stays on the CLI.
  `attach` can write a screenshot to a requested path
  (`crates/cli/src/contract/attach.rs`); the attached session's
  `frame_png` gains the same destination option. `attach` also answers
  `suspended` and `focused` (`crates/cli/src/contract/attach.rs`), and
  reads the log from `log_since` with numbered entries and `log_next`;
  the attached session's tools don't today (`crates/cli/src/mcp/attached.rs`
  drops the numbers and takes no cursor). The attached session's `step`
  gains both: `suspended` and `focused` in its answer, and a
  `log_since` input answered with numbered entries and `log_next`. No
  MCP operation `attach` had is lost; a test calls each through the
  session.
  `perf` on an attached session takes `follow` if `perf_follow` is
  wanted over MCP. The `no-build` and `link-*` codes' help points at
  `start` with `link`.
- `INSTRUCTIONS` loses the opt-in sentence; `docs/contract.md`, the
  `shuyi-test` and `shuyi-debug-replay` skills, and the book's *Tools
  for agents* follow.
- The contract's `VERSION` rises (ADR-0150/0151); `Breaking:` lines
  and `migration` blocks for a game's tests that read `all` answers or
  call `events` or `attach`.

**Out (do not do):**
- The one-off `run` and `scene` (no last answer).
- Removing `shuyi attach` or the live link (ADR-0047).

**Estimated size:** about 900 lines (code 300, tests 350, docs 250).

## Implementation steps

1. Read `mcp/news.rs` (the cursors), `mcp/server.rs`, `mcp/attached.rs`
   and `mcp.rs`'s tool table and groups.
2. Flip the default; update the tests that assumed `all`.
3. Remove `events` and `attach` from the tool table and groups; route
   their tests to `step` and `start` with `link`.
4. Schemas, `versions.json`, `TOOLS_LIST_BUDGET` lowered to the new
   measured size.
5. The docs and skills; the `Breaking:` lines.

## Acceptance criteria

- [ ] A second `step` with no `answer` carries only what is new.
- [ ] The tool list has no `events` and no `attach`, and everything
      they answered is reachable through `step` and `start` with `link`.
- [ ] The contract version rose once, with the breaks' lines.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the default `new` over two steps; `step` with
  `frames: 0` answers what `events` did; an attached session's perf.
- The MCP client job (`mcp-client`) on the new list.

## Completion notes

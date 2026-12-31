---
id: "3788"
title: "At the next contract break, a session's answers carry only what is new by default, each has one `at` to hand back, perf reads the newest frames, and events and attach leave the MCP tool list"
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

> **For 0.3.0** (Nick, 2026-12-31, `docs/decisions.md`, D-2026-12-31.4): at the back of the release, from an outside review Nick asked for. It is with 3789 and 4068: what the MCP server costs an agent to use.

## Context

The harness audit of 2026-12-13 (see 3945's Context), on the `shuyi`
MCP server's tools, and the audit of 2026-12-21 (findings 4 to 6). They
change what the contract answers, so they go together, in one break (ADR-0150 gathers breaks).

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

4. **`expect` takes other words than the answers give.** `Expect` is
   `{run, frame, unframed}` and refuses unknown fields
   (`crates/cli/src/mcp.rs`, about line 121). An answer says `run`,
   `frames` and `unframed`. So an agent that hands the answer's own words
   back is refused, and `frames` means "frames run so far" in an answer
   and "frames to play" in an input.
5. **`perf` answers the oldest frames.** `PerfInput::since` is 0 by
   default and `PerfRead::first` (`contract/perf.rs`, about line 131)
   keeps the first `max` (120). After 300 frames, the default answer has
   frames 1 to 120, not the slow ones just played, and nothing says so.
6. **`answer: "new"` still sends the whole frame.** `take_frame`
   (`mcp/news.rs`, about line 185) drops the frame's text only when it is
   identical. One moved hero sends every row again. 4540 shortens that
   text (no color rows, no legend, no trailing blanks).

The new default also reaches the scene's patch. `diff`
(`crates/cli/src/contract/diff.rs`, about line 98) compares lists index by
index, so a list that shifts can make a patch that costs more than the
list itself. Today only a client that asks for `new` pays; 4541 fixes it.

Amended 2026-12-22 (audit): the changed rows are of 4540's short frame,
`perf`'s slow frames are 4542's `slowest`, and the patch's cost for a
shifted list is noted.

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
- **One `at`.** Every session answer carries `at`, one value that `expect`
  takes back as it is. Inside it are the run, the frame and the count of
  changes with no frame, which an agent needn't read. `frame` always names
  the frame the game is on, and `frames` is always a number of frames to
  play. The docs, `INSTRUCTIONS` and the skills show one same example.
- **`perf` reads the newest frames.** With no `since` it answers the
  summary of the kept frames, with the summary's `slowest` (4542), and
  with `max` the newest `max` of them. A limit says how many were left
  out. `since` reads on from a number, as today.
- **Either order with 4542:** if 4542 is done, `perf`'s default answers
  its `slowest` as it is; if not, this ticket adds that field as 4542
  describes it.
- **Changed rows.** With `"new"`, a frame of the same size as the last one
  carried answers only the rows that changed, each with its number, and
  the whole frame when most did. A step may leave the frame out.
- **Either order with 4540:** if 4540 is done, the changed rows are rows of
  its text without colors; if not, nothing to do (4540 shortens the text
  both ways).
- **Either order with 3707:** if 3707 is done, `perf`'s new default is the
  body that its `budget` cuts and its `ref` stores; if not, nothing to do
  (3707 builds on the new default when it lands).
- **Either order with 4029:** if 4029 is done, its model hands back `at`
  in place of the three fields; if not, nothing to do (4029 models what is
  there when it lands).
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
- The scene patch for lists that shift (4541 does it).

**Estimated size:** about 1,400 lines (code 500, tests 550, docs 350).

**Split:** past 1,000 lines, split off the changed rows into a new ticket.
They add a form to an answer and can land after the break.

## Implementation steps

1. Read `mcp/news.rs` (the cursors), `mcp/server.rs`, `mcp/attached.rs`
   and `mcp.rs`'s tool table and groups.
2. Flip the default; update the tests that assumed `all`.
3. Add `at` to every session answer and to `expect`; `perf`'s default; the
   changed rows.
4. Remove `events` and `attach` from the tool table and groups; route
   their tests to `step` and `start` with `link`.
5. Schemas, `versions.json`, `TOOLS_LIST_BUDGET` lowered to the new
   measured size.
6. The docs and skills; the `Breaking:` lines.

## Acceptance criteria

- [ ] A second `step` with no `answer` carries only what is new.
- [ ] The tool list has no `events` and no `attach`, and everything
      they answered is reachable through `step` and `start` with `link`.
- [ ] A test takes each session tool's answer and hands its `at` to the
      next call's `expect`, unread and unchanged, and it plays. After
      another step the same `at` is refused with `SH0009`.
- [ ] After 300 frames, `perf` with no input answers about frame 300, and a
      limit says how many frames were left out.
- [ ] A step that moves one glyph answers the rows it changed and not the
      others; a change of screen answers the whole frame.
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

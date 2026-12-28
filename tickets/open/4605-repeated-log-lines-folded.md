---
id: "4605"
title: "A log line repeated every frame is written once with a count, in the crash report, the log file and a tool's answer"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/log_sink.rs", "crates/app/src/crash.rs", "crates/cli/src/contract/session.rs", "crates/cli/src/contract/run.rs", "crates/cli/src/mcp/news.rs", "crates/cli/schemas/versions.json"]
---

# 4605 — A repeated log line is written once with a count

## Context

Found by the audit of 2026-12-22, by two auditors on their own. The
numbers are arithmetic on the code's constants, not measurements.

Nothing in the log compares a line with the ones before it. A game that
warns from its update ("no path from 3,4") logs 60 equal lines a second.
Then:

- **A crash report** keeps the log's last 200 lines
  (`shuyi_platform::crash::LOG_LINES`): after 200 / 60 = 3.3 s they are all
  that line, and the report says nothing of what led to the crash.
- **The log file** stops at 2 MiB (`LOG_FILE_CAP`,
  `crates/app/src/log_sink.rs:45`): at 80 bytes a line, after about 7
  minutes. From then on only errors are written, for the rest of the run.
- **A tool's answer** carries every kept line. A step of 600 frames
  answers up to 500 copies of one sentence, about 25 tokens each by its
  JSON: some 12,000 tokens.

The renderer already keeps `warned` sets by hand so that it warns once. A
game has no such help.

**Why not fold in the ring.** `LogRing::push` (`crates/ui/src/log.rs:162`)
looks like the one place, and both findings proposed it. It breaks three
readers:

- `App::take_new_log` hands on lines by their number. If a repeat raises
  no number, the log file never hears of it.
- MCP counts new problems by the same count (`mcp/news.rs:87`). A warning
  that an agent's next step causes again would read as no new problem.
- `Ctx` has a ring of its own, and `App::take_game_log` makes each line
  new, so a count kept there is lost.

So the ring keeps every line, and each reader that writes text folds.

## Nick input

None.

## Scope

**In:**
- **One folding rule**, a pure type in `shuyi-ui`'s `log` module, used by
  all three: a line equal in level, target or category, and text to one of
  the last 8 different lines is a repeat of it. The window is 8 so that
  two or three warnings that alternate fold too.
- **The crash report.** `crash::note_log` takes the line's parts, not its
  text, and keeps the last 200 *different* lines, each with how often it
  came and its last frame. In the report a repeated line reads
  `f12 warn game: no path (240 times, to f512)`. `CrashReport::log` stays
  a list of texts, so the report's version stays.
- **The log file and stderr.** The first line is written at once. Its
  repeats are counted, and one line says how many and to which frame: when
  the line leaves the window, at most every 10 seconds while it goes on,
  when the panic hook runs, and when the game quits.
- **The answers.** `run`, `scene`, `step`, `events` and a session over the
  link fold the list they carry, after the reader's place was taken, so
  the doorbell (`new_problems`) counts as it does today. `LogEntry`
  (`contract/session.rs:272`) gains `times` and `last_frame`, left out
  when the line came once. Additive: a new line in
  `crates/cli/schemas/versions.json`, no new `VERSION` (ADR-0150).
- The text for people (`log_text`, `contract/run.rs:690`) shows the count.
- An ADR extending ADR-0030 (the `write-adr` skill): the ring keeps every
  line, writers fold. `docs/platform-backends.md` (*Logs*),
  `docs/crash-reports.md`, `docs/contract.md`; a `Behaviour:` line.

**Out (do not do):**
- Folding in `LogRing`, `App::log` or `Harness::log`: a test may count
  lines.
- Lines whose text changes (a position, a frame number). They don't fold.
  Say so in the docs, with the advice to log a changing number once.
- The 500 lines the ring keeps. A start's warnings still leave it after
  8.3 s of a line each frame, and `log_dropped` says so. The log file and
  the crash report now keep them.
- The browser's console, which folds repeats itself; `attach`'s own
  entries (2569 changes them); the log in the debug view (2375).
- Capture builds' `shuyi-capture: ` lines, which the checks count: never
  folded.

- **Either order with 4606:** if 4606 is done, a line reaches the sink as
  it is logged, and folds there the same; if not, nothing to do.
- **Either order with 4632** (the log's last line says how the run ended):
  if 4632 is done, the lines still held are written before that line; if
  not, nothing to do (4632 writes them before it).

## Implementation steps

1. Write the folding type with its tests: push a line, get "new" or
   "repeat number n"; ask for what left the window.
2. `note_log` and the report's text.
3. The sink. It already holds a lock on the file; keep the folding state
   under the same one. The panic hook must not wait on it: use `try_lock`
   as the hook does elsewhere.
4. The answers, the schema's line and `log_text`.
5. The ADR and the docs.

## Acceptance criteria

- [ ] A run logs one warning at its start, then two alternating warnings
      each frame for 1,000 frames, then panics. The report's `log` holds
      the first warning, the two with 1,000 each and their last frame, and
      the panic's line.
- [ ] The same run's log file holds the start's warning and stays under
      10 KB, where it is about 160 KB today (2,000 lines of 80 bytes).
- [ ] A headless `step` of 300 frames of a game that warns each frame
      answers one entry with `times: 300`, and `new_problems` is 300.
- [ ] A line logged once looks the same as today in the report, the file
      and the answer, byte for byte.
- [ ] Two lines that differ by one character never fold.
- [ ] **Guard:** the first three boxes are tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the folding type (nothing, one line, alternating lines, the ninth
  different line); the sink's 10 seconds with a clock given in.
- Integration: `crash_hook.rs`'s one test gains the repeated lines; the
  step through the contract's fake game, with `answer: "new"` and
  `"all"`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

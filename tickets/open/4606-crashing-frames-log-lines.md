---
id: "4606"
title: "The lines a game logs in the frame that panics reach the crash report, the log file and the console"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/ctx.rs", "crates/platform/src/app.rs", "crates/app/src/lib.rs", "crates/app/src/crash.rs", "crates/app/src/capture.rs", "crates/app/tests/**"]
---

# 4606 — The crashing frame's log lines are kept

## Context

Found by the audit of 2026-12-22, by reading the code. Not run.

The line logged just before a panic is the one that explains it, and it is
the one that is lost:

1. `Ctx::log` (`crates/ui/src/ctx.rs:1560`) only keeps the line in the
   context.
2. `App::end` takes the lines after the frame ran (`take_game_log`,
   `crates/platform/src/app.rs:1006`).
3. The loop prints them later still, from `App::take_new_log`
   (`crates/app/src/lib.rs:695`). Printing is what puts a line in the log
   file, on stderr and among the crash report's lines.

A panic inside `app.frame` skips steps 2 and 3. `frame_or_crash`
(`lib.rs:728`) then ends the process with 101. A screen that logs
`stage 7: no spawn for enemy 3` and then panics on an `unwrap` in the same
update leaves that line in no record. The same is true on the web, where a
panic aborts, and of a frame that never ends.

What survives today: the lines of earlier frames, the panic's own line, and
what the backend logs itself (`log::warn!` goes straight to the sink).
What `App` logs in that frame before the panic (a drop refused, say) is
lost too, since it leaves by the same road.

3046 (done) wrote the hook. Its test,
`crates/app/tests/crash_hook.rs`, hands the lines to `crash::note_log` by
hand and plays no game, so it can't see this.

**Why not read the lines after the caught panic.** Native could, before it
exits, and rewrite the report as `add_record` does. The web can't, and a
frame that hangs or a fault in native code never gets there.

## Nick input

None.

## Scope

**In:**
- **A line goes to the backend's sink as it is logged.** The context gets
  an optional `log_tap`, a plain `fn(LogLevel, LogCategory, &str)`, given
  by the backend through `App` as the perf clock is. With one, `Ctx::log`
  calls it at once and still keeps the line for `App::log`.
- **Every line once, and in order.** `App::set_log_tap` hands it on:
  - `Setup::ctx` puts it in the context it builds, so the lines of a load
    that panics are kept as well;
  - when a game starts running with a context made another way, the tap
    first gets the lines waiting in it;
  - `App::log_line` calls it for `App`'s own lines;
  - `take_game_log` moves lines into the ring and doesn't call it again.
- `App`'s filter applies before the tap, as it does before the ring. The
  context can't see the filter, so `App` hands it over with the tap.
- **`shuyi-app`** gives a tap that prints as `print_line` does, in `run`
  and in the capture mode, and both stop printing `take_new_log`. The
  frame in the line is the sink's own (`log_sink::frame`), set before each
  frame: the same number `App` stamps.
- **After a caught panic** a tool can read the lines too:
  `App::keep_waiting_log()`, public, does what `take_game_log` does, for a
  caller that caught the frame's panic.
- An ADR extending ADR-0030 (the `write-adr` skill). The log is still kept
  per `App` and there is no global one (§2): a tap belongs to one `App`,
  and tests and tools set none.
- `docs/platform-backends.md` (*Logs*, *Panics*: "the last lines
  `App::take_new_log` gave"), `docs/crash-reports.md`; a `Behaviour:`
  line.

- **Either order with 4605:** if 4605 is done, the sink folds a line the
  tap gives it as any other; if not, nothing to do (4605 folds in the
  sink, whichever way a line comes).
- **Either order with 4608** (the sink's own lines go back to `App`'s log):
  if 4608 is done, its mark that keeps `App`'s lines out of that queue
  stands around the tap too; if not, nothing to do (4608 puts it there).
- **Either order with 4070:** if 4070 is done, its answer to a panic calls
  `App::keep_waiting_log` before it reads the log; if not, nothing to do
  (4070 calls it).

**Out (do not do):**
- The Playdate: its driver keeps printing `take_new_log`
  (`crates/playdate/src/driver.rs:294`). A panic there has no report. A
  small ticket can give it a tap later.
- Logging from code with no `Ctx`.
- The session record of the crashing run (3060).

## Implementation steps

1. Write the failing test: a program of its own (a panic hook is global to
   its process) that installs the sink and the hook over a storage it
   shares, runs an `App` on the headless platform with `shuyi-app`'s tap,
   and has a toy screen that logs an error and panics in one update.
2. `Ctx`'s tap and `App::set_log_tap`, with unit tests that count each
   line once.
3. Use it in `run` and in `capture.rs`. A line is then written during the
   game's update, not after the frame. The cost is the same work, earlier:
   measure a frame that logs 100 lines before and after, and write both
   numbers in the notes.
4. `keep_waiting_log`, the ADR and the docs.

## Acceptance criteria

- [ ] **Guard:** in the test of step 1 the report's `log` and the log file
      each hold the line exactly once, before the panic's line, with the
      crashing frame's number.
- [ ] The same for a panic in the game's load, and for a line `App` itself
      logs in that frame.
- [ ] A run with no panic writes the same lines in the same order to the
      log file as before (a test compares both ways over a scripted run
      with a load, a filter and a drop that is refused).
- [ ] A line below the filter reaches neither the ring nor the tap.
- [ ] With no tap, `App::log`, `take_new_log` and `Harness::log` give what
      they gave (their tests pass unchanged).
- [ ] `cargo xtask check-no-std` passes: the tap is a plain function
      pointer.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the tap hears each line once whether it came before the tap was
  set, in the load, in an update or from `App`.
- Integration: the test of step 1, with its two other panics.
- By hand: a web build that logs and panics in one update; its report in
  `localStorage` holds the line.

## Completion notes

*(Filled in by the session that completes the ticket.)*

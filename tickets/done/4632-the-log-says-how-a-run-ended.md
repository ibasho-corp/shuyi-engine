---
id: "4632"
title: "The log of every build says how the run ended, and the next start says when one didn't"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 4632 — The log of every build says how the run ended, and the next start says when one didn't

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "The
   log doesn't say how a run ended"). It works around it with a file of its
   own (`crates/game/src/session/run.rs`), so it doesn't wait.
2. **The job:** a player says "it was gone when I came back", and the log
   they send tells a quit from a kill.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a run leaves `latest.log`, and the last three are
   kept (`crates/app/src/log_sink.rs`). A panic writes its line. A quit
   writes nothing, so the log of a run that the player closed ends like one
   that the system killed, ran out of memory or lost its power. A build
   without debug tools drops `info` lines, so a game can't note it that way
   either. A stop of several seconds in the middle of a run leaves nothing.
5. **An example from another genre:** any long session: a farming game left
   open, a server's console.

## Nick input

None.

## Scope

**In:**
- **A last line, in every build.** Written straight to the file, as its
  first line is: past the filter and past the cap on its size. It says the
  frame, how long the run was, and why it ended: the game quit, the window
  was asked to close, or a panic. `App` keeps which
  (`SystemEvent::QuitRequested`, or the game's own quit) and answers it
  through one additive public item, `#[non_exhaustive]`.
- **The next start looks.** If the file it moves to `previous-1.log` has no
  such last line, one warning says so in the new log: the last run ended
  without a word, or is still open in another window. No file, or one from
  before this change (its first line tells the engine's version): nothing.
- **A long stop is a warning.** A frame that starts more than 2 s
  (*Tunable*) after the one before it, with the game in focus and not just
  resumed, logs how long. At most one line a minute.
- On the web there is no file, and a page can't say it closes: only the
  warning of a long stop, in the console.
- `docs/crash-reports.md` and the book's part on the log say how to read
  the last line.

**Either order with 4605** (repeated lines are folded): if 4605 is done,
the lines it still holds are written before the last line; if not, nothing
to do (4605 writes them before it).

**Either order with 4633** (the system ends the session): if 4633 is done,
the last line has that as a cause of its own; if not, 4633 adds the cause.

**Out (do not do):**
- Telling the player (4615 does it after a crash).
- Noticing a second copy (4332): the warning names it as a possible cause.
- Handing the time that a stop missed to the game (3386).
- What killed a run: the system knows, the engine can't.
- Lines of the game's own past the filter.

## Implementation steps

1. The cause in `App` (`crates/platform/src/app.rs`, where `quit` is set in
   two places) and its tests.
2. `log_sink::end(cause)`, called at `run`'s break and in the panic's path
   before `exit(101)`. It writes once.
3. `rotate` reads the moved file's last line, from its end.
4. The gap, from the time `run` already reads once a frame. A frame's own
   work counts; the wait for the pacer doesn't.
5. The docs.

## Open questions

- [x] fact: does the wait for the pacer ever make a gap over 2 s? No: a cap
  is at least 15 frames a second. settled by doc: `crates/ui/src/frame_cap.rs`
  (`MIN_FPS`).
- [x] technical: how is a file from before this change told apart, when the
  engine's version in its first line is the same until a release? settled by
  agent: the first line of a run that writes a last line ends with
  `, says how it ends`.
- [x] technical: what of a capture run, which installs the same log? settled
  by agent: it promises no last line, writes none and doesn't look.
- [x] technical: is a slow load a stop? settled by agent: no, a stop is one
  in the middle of a run, so only frames of the running game are measured.

## Acceptance criteria

- [x] A log of a game that quits itself, of one whose window was closed and
      of one that panicked each end in a line that says which, in a build
      without debug tools too.
- [x] A log filled to its cap still ends in the line.
- [x] After a run whose file was cut off by hand, the next start warns
      once; after a clean one it doesn't; nor on the first start.
- [x] A frame that starts 3 s late logs one warning with the time; ten of
      them in a minute log one; one just after the focus came back logs
      none.
- [x] A capture run, `shuyi run` and a start check write what they write
      today.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the last line found or not (empty, one line, cut inside a line);
  the gap's rule on a fake clock; the cause in `App`.
- Integration: two starts over one folder, the first ended each way.

## Completion notes

`log_sink` writes the last line past the filter and the caps, then closes
the file; `run` writes it from a guard dropped after everything it uses, so a
panic that unwinds out of the loop says so too, and the frame's panic path
writes it before `exit(101)`. `App::quit_cause` (`QuitCause::Game` or
`Window`) is the public item. The next start reads the end of
`previous-1.log`. `App::frame` logs the long stop (`frame_after` drivers,
the Harness, captures and start checks measure none).

**Seen for real** on `examples/hello-grid` (Windows, a debug build, the
branch before this ticket was archived): a panic (`SHUYI_PANIC_AT_FRAME=3`,
exit 101), a closed window and a killed process; only the start after the
kill warned.

**Deviations:** a file from before the change is told by its first line's
words, not the engine's version; a stop counts only while the game runs, not
while it loads; a capture run promises no last line.

Behaviour: shuyi-app: each log file of a run of `run_app` ends in a line of
the target `platform`, `the run ended: …`, its first line ends with
`, says how it ends`, and a start after a run without the line logs a warning.
Behaviour: shuyi-platform: `App::frame` logs a warning when a frame of the
running game, with focus, starts more than 2 s after the one before it, at
most once a minute.

No break.
Book: updated, `targets-and-export.md`.
Skills: none, no schema, template, format or problem code changed.
Guides: none, no direction, module or move.
Game: nothing to adopt, the game gets the lines at its next pin bump.
Follow-ups: none

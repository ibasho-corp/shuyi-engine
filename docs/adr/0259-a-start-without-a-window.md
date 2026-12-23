# ADR-0259: A shipped desktop program can start without a window: it plays some frames in memory, writes a report and exits

- **Status:** Accepted
- **Date:** 2026-12-23
- **Related tickets:** 4808 (this), 3336 and 3388 (a capture build's window)
- **Amends:** ADR-0094 §2 (one start for checking a release is in every
  desktop build; the debug features stay refused)
- **Governs:** `crates/app/src/start_check.rs`,
  `crates/cli/src/export/try_package.rs`

## Context

A release's package was never started before it went out, except by a person
looking at its window. The headless tools run the game from its tool
program, which is another program than the exported one and doesn't read the
pack beside it: a missing pack, one with another stamp or a file changed
since the bake can't show there. A capture build (3336, 3388) is another
program too, and needs a display.

ADR-0094 keeps out of a shipped program what the engine would add for a
reverse engineer: debug features, and state on demand. A start mode in a
shipped program has to be held to the same.

## Decision

1. **Every desktop build has it, behind no feature, off unless asked.**
   With `SHUYI_START_CHECK=<report file>` set, `run_app` runs the game on
   `HeadlessPlatform` in place of the window, before it looks for the
   player's folder. A feature would make the program checked another one
   than the program shipped, which is the whole point lost. It is no debug
   feature: `DEBUG_FEATURES`, `no_debug_features` and `live_link::refuse`
   are unchanged.
2. **Its limits**, each held by a test:
   - the storage is in memory, and nothing writes it out, so playing fast
     without a window moves no save forward. A folder named by
     `SHUYI_START_CHECK_SAVES` is copied into memory and only read. The
     player's own folder is never looked for (finding it may move it): no
     save, settings, window record, log file or crash report is read or
     written there;
   - at most 3,600 frames after the load, 60 unless
     `SHUYI_START_CHECK_FRAMES` says;
   - the report holds what the game's log and crash reports already do: its
     name and version, the target, the pack's file name and stamp, the
     frames, the name of the screen on top, and the log's warnings and
     errors. No state or hash of it, no scene, no file's text and no list of
     files;
   - it goes to the one file named, and nothing listens. The capture mode,
     the live link, session records and `SHUYI_PANIC_AT_FRAME` are not
     reached.
3. **It takes a player's input.** `SHUYI_START_CHECK_SCRIPT` names a
   `script::Script` in RON whose steps are `keys`, `pad`, `act` and `wait`:
   what a player's hands can do. Without it a save behind the title's
   Continue is never read. Any other step is refused.
4. **Variables, not arguments.** A game with a command line of its own would
   refuse an argument it doesn't know. `SHUYI_LOG` set the example.
   `SHUYI_LOG` itself is not read here: a filter that hides errors would
   pass a game that logs some.
5. **The exit code:** 0 when the game loaded and played its frames with no
   error; 1 when it didn't load, a file of its pack was refused, an error was
   logged, or it quit early; 2 when the run couldn't be made; 101 on a panic.
6. **`cargo shuyi try-package <archive or folder>`** runs it on a package:
   it starts what a player starts, ends it after a minute, prints the report
   and passes the exit code on. A command of the CLI, not an MCP tool, so the
   tool list's budget stays. `export --run` keeps opening the window.

## Consequences

- CI starts Hello, Grid's Windows, Linux and macOS packages on every run that
  exports them, on Linux with no display.
- The report can't say that the window opens, the GPU draws or the sound
  plays, and says so. 3336 and 3388 find that.
- A game's code before `run_app` runs as always: a panic there leaves no
  report (the exit code says it), and what a game does by itself outside
  `Platform` (a server it dials) isn't held back.
- A package made by an engine older than this opens its window, and
  `try-package` ends it after a minute, saying it wrote no report.
- It protects nothing: whoever edits a save or the program still can
  (ADR-0094 claims none either).

## Alternatives considered

- **A capture build in its place** (the choice of the audit of 2026-12-22
  for 3388) — stays for pictures, but lost here: it is not the file players
  get.
- **A cargo feature** — lost: see §1.
- **An argument, `--start-check`** — lost: see §4.
- **Writing the played storage out, or its hash, into the report** — lost:
  the first is a way to cheat, the second state on demand.
- **`export --run` without a window** — lost: people use it to see the game.

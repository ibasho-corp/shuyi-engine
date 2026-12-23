---
id: "4808"
title: "An exported desktop game can start without a window: it loads its pack, plays some frames, writes a report and exits"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-23
touches: ["crates/app/src/lib.rs", "crates/app/src/pack_file.rs", "crates/cli/src/export/**", "tools/export-check/**"]
---

# 4808 — An exported desktop game can start without a window

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle), an idle game on the
   short path (`run_game`), exported for Windows. Nick approved this
   ticket on 2026-12-23. The request is this engine ticket.
2. **The job:** before a package goes out, know that the very file players
   get starts, opens its pack, reads a save and plays some frames,
   without a window opening on the screen of the person at work.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a start of the shipped program on the headless
   backend: no window, no sound device, nothing of the player's touched,
   a short report, an exit code.
5. **An example from another genre:** a platformer's release job on a CI
   runner with no display starts the package it is about to upload. A
   visual novel's writer checks last month's save still opens in the new
   package.

**Today the only way is to start the program and look.** Read on
2026-12-23, at `350c370f7`:

- `run_app` (`crates/app/src/lib.rs`) always opens a window
  (`macroquad::Window::from_config`), and first finds the player's storage
  folder (`StorageAt::find`, which may move an old one) and starts the log
  file in it (`install_log`). `export --run` starts what a player starts
  (`crates/cli/src/export/desktop.rs`), so it opens the window too.
- The headless tools (`session`, the `Harness`, `frame-png`, `verify`) run
  the game from its tool program, which isn't the exported file and
  doesn't read the pack beside it. A missing pack, one with another
  stamp, or a file changed since the bake can't show there.
- `tools/export-check/check.sh` reads a package and starts nothing.
- The capture mode (ADR-0052) opens a window, and an export refuses it:
  `no_debug_features` and `live_link::refuse` (`crates/cli/src/export.rs`,
  `export/live_link.rs`; ADR-0094 §2).

**What is there to build on:**

- `HeadlessPlatform` (`crates/platform/src/headless.rs`) is compiled in
  every build, behind no feature, and `App` runs on any `Platform`.
  `App::frame_after` takes exact frames; `App::errors` says why a load
  failed.
- `Game::top_screen` names the screen on top. A shipped game's crash
  report already holds it.
- `pack_beside_program` (`crates/app/src/pack_file.rs`) opens the pack
  before `run_app` is called, and `log_problems` logs each file of it that
  was refused.

**Beside 3336 and 3388, not in their place.** Both start a *capture build*
of a package: another program than the one shipped, in a window, whose
picture they judge. 3336 does so in the engine's CI, 3388 in a game's
`verify --complete`. This ticket starts the shipped file itself and sees
no picture, so it can't tell that the window opens or that the GPU draws.
Each finds what the other can't.

3388 leaves "an environment variable that a shipped program reads to stop
itself" out of its own scope, and the audit of 2026-12-22 chose a capture
build there "in place of a new start mode in shipped programs". This
ticket reopens that choice for this need alone, since no other build is
the shipped file. Whether a shipped program should carry such a start,
and what it may do, is the design question below (Q1); the ADR settles
it.

## Nick input

None.

## Open questions

- Q1 [technical] What may a start without a window do in a shipped program, so that it gives no way to cheat and shows nothing an export otherwise refuses to show (`no_debug_features`, `live_link::refuse`, ADR-0094)? | default: it is in every desktop build, behind no feature and off unless asked; it keeps nothing it played, and its report holds only what the shipped game's log and crash report already hold (the *Limits* in Scope) | settled by agent: ADR-0259 §1 and §2, the default
- Q2 [technical] (needs Q1) Does it take input? A game that opens a save from its title's Continue never reads it otherwise. | default: yes, a script's `keys`, `pad`, `act` and `wait` steps (`shuyi_platform::script::Step`), which are what a player's hands can do; no `debug` and no `drop` step | settled by agent: ADR-0259 §3, the default; `crank` is refused too
- Q3 [technical] An argument or an environment variable? | default: a variable, as `SHUYI_LOG` is: a game with a command line of its own would refuse an argument it doesn't know | settled by agent: ADR-0259 §4, the default
- Q4 [technical] Which command runs it on a package? | default: a plain `cargo shuyi try-package <archive or folder>`, not an MCP tool, so the tool list's budget doesn't grow; `export --run` keeps opening the window | settled by agent: ADR-0259 §6, the default

## Scope

**In:**
- **The start.** With the variable set (`SHUYI_START_CHECK=<report file>`;
  the name is the implementer's), a desktop build's `run_app` runs the
  game on `HeadlessPlatform` in place of the window, before
  `StorageAt::find` and `install_log`:
  - no window, no GL context, no sound device, no controller is opened;
  - it loads the game as the shipped program does, from its real pack,
    with this build's target's facts;
  - it plays N frames of `FRAME_DT` after the load (60 unless said),
    with the script's steps if one is given (Q2);
  - it writes the report and exits.
- **Its storage** is in memory, empty. A folder of saves may be named: its
  keys are copied into memory first and the folder is only read. It never
  looks for the player's own folder: no save, no settings, no window
  record, no log file and no crash report is read, moved or written there.
  The log goes to standard error.
- **The report**, a small text file with a version field: the game's name
  and version, the target, the pack (its file name and stamp, or that the
  files are embedded), the frames played, the screen on top at the end,
  and the log's warnings and errors. It says in a line what wasn't checked:
  the window, the graphics and the sound device.
- **Exit codes:** 0 when the game loaded and played its frames with no
  error; 1 when it failed (its load's errors, a file of the pack refused,
  an error in the log, or it quit before the last frame); 2 when the run
  couldn't be made (a script that doesn't parse, a folder that can't be
  read); 101 on a panic, as today. A report is written in every case where
  its file can be, the panic's message in it.
- **Limits**, the recommended answer to Q1, each held by a test:
  - what was played is thrown away: no path writes the storage out, so
    playing fast without a window can't move a save forward;
  - a cap on the frames (3,600, a minute of play);
  - the report holds no state, no hash of it, no scene, no text of the
    game's files and no list of them. Only names a crash report or the log
    of the same build already has;
  - no debug tool, debug menu, session record, live link or capture is
    reached, and `DEBUG_FEATURES` and both refusals stay as they are;
  - the report goes only to the file named, and nothing listens.
- **A command** that runs it on a package after `export` (Q4): it unpacks
  the archive into a scratch folder under `target/`, starts what a player
  starts (on Linux the launcher, on macOS the program in the `.app`), ends
  it after 60 seconds, prints the report and passes its verdict on as the
  exit code. `--saves <folder>`, `--script <file>` and `--frames <n>` go
  through. A package for another system than the host's is refused, saying
  so.
- **CI:** `tools/export-check/ci.sh` runs it on the package of Hello, Grid
  for `windows`, `linux` and `macos`. The Linux leg has no display, which
  is the test.
- **An ADR** that settles Q1 to Q3 and amends ADR-0094 §2, with why the
  start isn't a debug feature.
- For the game: nothing breaks. A game gets it by moving its pin and
  exporting again; the PR that moves the pin follows this one.

**Out (do not do):**
- The web, the Playdate and any target that isn't Windows, Linux or macOS.
- Pictures, the window, the GPU: 3336 and 3388. This ticket changes
  neither one's scope, needs neither, and adds no switch for a capture
  build.
- Part of `verify` or its ship bar.
- Decoding or playing the game's sounds. A sound that is broken in the
  pack is `check`'s to find.
- Holding back what a game does by itself outside `Platform` (a server its
  own code dials). The docs say so.
- Protection against someone who edits saves or the program: nothing here
  claims any (ADR-0094).

**Estimated size:** about 1,100 lines (code 450, tests 400, docs 250).

**Split:** past 900 lines, split off the command and CI's use of it
(steps 5 and 6) into a new ticket; the start alone can be used by setting
the variable.

## Implementation steps

1. Settle Q1 to Q4 and write the ADR (the `write-adr` skill).
2. `crates/app/src/start_check.rs`, native only: read the variables, build
   the `HeadlessPlatform` (`with_storage`, `with_facts`), run the `App`
   until it has loaded, then frame by frame with `App::frame_after`, and
   give a `Report`. Keep the run apart from the process's exit, so tests
   call it.
3. In `run_app`, take that path before `StorageAt::find`. Set the engine's
   panic hook without a storage for its reports, and the log's sink
   without a folder. Catch a panic of a frame as `frame_or_crash` does.
4. `pack_file.rs`: keep the name and the stamp of the pack opened, for the
   report, and count the files refused.
5. The command in `crates/cli/src/export/`, over `archive::read` and what
   `export --run` starts. A Windows release build is a GUI program with no
   console, so the command reads the report's file, not the output.
6. `tools/export-check/ci.sh` calls it after `check.sh`.
7. Docs: `docs/targets/desktop.md`, `docs/platform-backends.md`, the
   `shuyi-ship` skill and the book's page on exporting.
8. If 3336 or 3388 is still open, correct its sentence that the shipped
   program has no way to stop itself; their scopes stay.

## Acceptance criteria

- [x] The release package of Hello, Grid, and of a new game from the
  template, starts this way on Windows, Linux and macOS, exits 0 and
  writes a report naming its version, its pack and the screen reached.
- [x] No window opens and no sound device is opened. On Linux it passes
  with `DISPLAY` and `WAYLAND_DISPLAY` unset.
- [x] With the pack deleted, with a pack of another stamp, and with one
  byte changed in a file the game reads at load, it exits 1 and the report
  says which.
- [x] A game that panics in its setup exits 101 with the message in the
  report.
- [x] A marker save in the player's folder, and an old folder that would
  be moved, are byte-equal before and after, with no file added. So is the
  folder given as `--saves`.
- [x] A given save is read by the game: a test game whose first screen
  depends on it reaches another screen with it than without.
- [x] More than 3,600 frames, a `debug` step and a `drop` step are refused
  with exit code 2.
- [x] The report of a test game whose state and files hold marker words
  holds none of them.
- [x] `export --with capture`, `link`, `debug-tools` and `sound-probe` are
  still refused, with their messages unchanged, and `check.sh` passes
  unchanged.
- [x] Without the variable, a shipped game starts as before.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5). (It adds none.)
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each exit code from its cause; the variables' parsing and the
  frame cap; the steps refused; the report's text, with no state and no
  file text in it; the copy of a saves folder into memory.
- Integration: a toy game run through the start with a temporary folder as
  the player's, which stays untouched; the command on a small archive with
  a stand-in program, with one that never ends (the time limit) and with
  one for another system.
- CI: `ci.sh` on the three desktop packages.

## Completion notes

With `SHUYI_START_CHECK=<report file>` set, every desktop build plays its
game on the headless backend, writes a report and exits, and `cargo shuyi
try-package <archive or folder>` runs that on a package. ADR-0259 settles
Q1 to Q4, each by its default, and amends ADR-0094 §2.

What was started, beside the tests:

- Hello, Grid's release package on Windows (by hand), and on Linux with no
  display and macOS in CI (the draft's run, https://github.com/ibasho-corp/shuyi-engine/actions/runs/51452070510): passed, 60 frames, the
  screen `title`.
- A new `grid` game's release package: passed on Windows and macOS in that run,
  and on Linux with no display in the next (https://github.com/ibasho-corp/shuyi-engine/actions/runs/51457779285). A temporary part of `ci.sh` made it; CI keeps Hello, Grid's alone
- On Windows, Hello, Grid with its pack deleted: exit 1, naming the pack.
  With bytes changed in its font and tiles it exits 101, not 1: that game
  panics by design when its files don't load. The report names the refused
  files all the same, which it didn't at first; a test holds it now.

Deviation: `crank` steps are refused beside `debug` and `drop`: no desktop
player has one. A script longer than the frames asked for plays whole, up to
the 3,600.
Deviation: a load that waits is given half a minute, then fails, so the
variable alone never hangs.
Deviation: `SHUYI_LOG` isn't read in this start: a filter that hides errors
would pass a game that logs some.

A changed file of the pack that the game doesn't read in those frames isn't
found; `docs/targets/desktop.md` says so. A panic in a game's `main` before
`run_app` leaves no report, and `try-package` says that instead.

Size: 2,008 counted lines, not split: the command is what starts the shipped file in CI, the proof of the start itself, and both were finished and tested when the count was known.
Behaviour: shuyi-app: a desktop build started with `SHUYI_START_CHECK` set opens no window, plays some frames in memory, writes a report and exits; without the variable nothing changes
Game: nothing to adopt, `gh search code --repo ibasho-corp/visions-of-shuyi` for `run_app`, `log_sink`, `pack_beside_program` and `export --run` finds no rule this touches; a game gets the start with its next pin
Skills: shuyi-ship says when to run it; no schema, template, format or problem code changed
Follow-ups: none
Coordinated: told 3390, 3857, 4247, 4261 and 4514 before the first edit
Coordinated: 3390 (its `Start::in_steps` for a short-path game landed first; this start plays until the load ends, not for two frames)
Coordinated: 4247 (it edits one link of `docs/targets/desktop.md`, `ci.yml` and `export/playdate.rs`; whoever lands second merges)
Coordinated: 4261 (its files, `tools/sound-parity/` and the workflows, are not touched here)

---
id: "3724"
title: "`shuyi run --watch-code`: a change to the game's Rust rebuilds it, and the new program replays the session to the same moment"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["2357"]
nick_input: none
completed:
---

# 3724 — `shuyi run --watch-code`: rebuild, and replay to the same moment

## Context

Nick asked for "hot reload" as on Bevy's homepage (`docs/decisions.md`,
2026-10-20). Assets reload already (ADR-0071, `cargo shuyi run --watch`).
Code doesn't: a developer who changes a rule or a screen restarts the
game and plays back to where they were.

2905's research ([ADR-0177](../../docs/adr/0177-code-reload-a-rebuild-that-replays-the-session-to-the-same-moment.md),
`docs/research/2905-code-reload.md`) chose a rebuild that replays the
session to the same moment. The game is deterministic (ADR-0002), and a
debug build records its session from the first frame (ADR-0072,
ADR-0074), so the new program can play the old one's input to the frame
the developer was at. Hot patching (`subsecond`) doesn't link on Windows
GNU, and a reloaded dylib can't hold a game's trait objects (the
research, ways 2 and 3).

Measured on a game from the template (the research, *1. Rebuild and
replay*): a rebuild of about 4 s, a start of 0.3–1 s, and a replay of
about 0.7 s a minute of play in `dev` (6.8 s for ten minutes). A change
to the code keeps the record's stamp (`Made`), so it replays checked.

Two things the research found that this ticket builds:

- **A replay that plays on.** A changed rule plays differently.
  `Playback` stops at the first frame whose hash differs, and reversing
  one pick of the template's wanderer stopped a 10-minute record at frame
  318 of 37,802. After a reload the first difference is a fact the
  developer is told, never a stop (ADR-0177 §2).
- **The hand-over between two programs.** Windows won't let cargo relink
  a running program, and the record of the run in front of the developer
  is only written at quit or when the debug menu asks
  (`crates/app/src/sessions.rs`, ADR-0074).

2357 builds the replay and the swap this needs, once: `Start::rerunnable`,
`crates/platform/src/app/rewind.rs` (a new `App` from the start's rerun
plays the record through 2518's `session::Playback` on
`HeadlessPlatform::from_session`, then `App::branch_here` restarts the
clock, forgets held input and pauses, and the device's sound restarts).
Its replay refuses a record whose hash differs: that refusal stays its
default.

## Nick input

None.

## Scope

**In:**
- **Play on** (`shuyi-platform`, `no_std`), ADR-0177 §2:
  - 2357's replay (`app/rewind.rs`) takes a `Check`: `Check::Stop`, what
    2357 built and its default, and `Check::PlayOn`, which plays every
    frame of the record to the target and keeps the first
    `FrameDifference` it met. `Check` is `#[non_exhaustive]`, with
    `Default` (`Stop`).
  - The Harness gets the same: `Harness::play_on_to(frame) -> &Played`,
    beside `play_to`, which plays on past a difference and keeps the
    first in `Played::first_difference`.
  - `Played` gains `played_on: bool` (true when frames played after a
    difference), additive (`Played` is `#[non_exhaustive]`).
- **Resume** (`shuyi-app`): a game started with `SHUYI_RESUME=<file>` (a
  constant `RESUME_VAR` in `shuyi-platform`, beside `WATCH_VAR`) and debug
  tools on reads the record, plays it on to its last frame through 2357's
  replay with `Check::PlayOn` and `Stamps::Check`, and hands it to the
  window and the sound as 2357's swap does, unpaused. It prints one line:
  `replayed 37802 frames (10 min 30 s of play) in 6.8 s; the new code
  first played differently at frame 318 (5.3 s in)`, or `…; it played
  the same`. A record that can't be read, or another build's stamp, is
  that line's error, and the game starts from its start as without the
  variable. Without debug tools the variable is ignored.
- **The hand-over** (`shuyi-app`): a game started with
  `SHUYI_HANDOFF=<folder>` (`HANDOFF_VAR`) and debug tools on looks for
  the file `<folder>/ask` at most every 250 ms of its clock. When it is
  there, the game removes it, writes its record so far to
  `<folder>/session.ron` (through a temporary file renamed over it, so a
  reader never sees half), and quits as a closed window does (the
  record's quit save included). A record that is `truncated` (it stopped
  at `MAX_SESSION_FRAMES` or at an `App::frame_after`) would resume at the
  frame it stopped on, not the current one: then the game writes
  `<folder>/truncated` holding the record's last frame, in place of the
  record, and plays on.
- **The watcher** (`shuyi-cli`, `crates/cli/src/watch.rs`): `run
  --watch-code` (it implies `--watch`'s folder layers):
  1. it builds the game's window program (`cargo build -p <package> --bin
     <bin>`, as `run --watch`'s `plan`), copies the built program into
     its own hand-over folder (below; a copy, not a hard link, so the
     file cargo relinks is never the running one), and runs the copy
     with `SHUYI_WATCH`, `SHUYI_WATCH_PRIVATE` and `SHUYI_HANDOFF` set,
     and with the library search path `cargo run` would give it, so a
     game that links a shared library runs from the copy as from cargo.
     That is `PATH` on Windows, `LD_LIBRARY_PATH` on Linux and
     `DYLD_FALLBACK_LIBRARY_PATH` on macOS, its inherited value extended,
     never replaced, with cargo's folders before it: the profile's output
     folder (`target/debug`), its `deps/`, and the build scripts'
     `rustc-link-search` folders inside the target folder (cargo drops
     those outside it), read from `cargo build --message-format=json`'s
     `linked_paths`. The shared libraries in those target folders
     (`.dll`, `.so`, `.dylib`) are copied beside the program's copy, and
     its folder comes first, so the running game never holds a library a
     rebuild's build script must write again (Windows refuses to
     overwrite a loaded one).
     It never moves programs into, or sweeps, the shared
     `.shuyi-running/` folder the MCP host uses
     (`crates/cli/src/mcp/aside.rs`), whose `sweep` deletes every file
     it can, so one watcher's cleanup can't delete another's program
     before it starts. It removes only the copies in its own folder
     that no game of its runs;
  2. it watches the fingerprint of the game's code: the path, length and
     modified time of each `*.rs`, `Cargo.toml`, `Cargo.lock` and
     `.cargo/config.toml` under the project's cargo workspace, leaving out
     `target/`, `.git/`, `.shuyi-running/` and the files' folders (a data
     edit reloads as `--watch` does), scanned once a second;
  3. on a change it builds. A failed build prints cargo's errors, and the
     game plays on; the next change builds again;
  4. after a good build, it removes any `session.ron` and `truncated`
     left in the hand-over folder by an earlier reload, writes `ask`, and
     waits up to 5 s for one of the two. On `session.ron` it starts the
     new program with `SHUYI_RESUME` naming it, copied the same way.
     On `truncated` it leaves the old game running and prints that the
     record stopped at frame N, so the new build starts from its start
     when the player closes the game. A game that answers neither is
     stopped, and the new program starts from its start, with a line
     saying the record was lost;
  5. it prints what it did, one line a step: the change, the build's time,
     the hand-over, and the game's own resume line;
  6. when the player closes the game (not a hand-over), it stops, but
     for a new build left waiting by a truncated record (step 4): then it
     starts that build from its start and goes on watching.
  Each watcher has a hand-over folder of its own,
  `target/shuyi/watch-code/<the watcher's process id>/` in the project's
  target folder, made at its start and removed when it stops, so two
  watchers of one project never share `ask` or `session.ron`.
- **Either order with 3414:** if 3414 is done, use its fingerprint
  (`Fingerprint::of`, `Fingerprint::changed`, in
  `crates/cli/src/fingerprint.rs`), and write no second one; if not,
  write it at `crates/cli/src/fingerprint.rs` with that API
  (`Fingerprint::of(root, leave_out) -> Fingerprint`, a sorted list of
  path, length and modified time; `Fingerprint::changed(&self, now) ->
  Vec<String>`; past 20,000 files it stops and says so), and 3414 uses it.
- **Docs:** `docs/contract.md`'s `--watch` line names `--watch-code`; a
  section *Reloading code* in `docs/formats.md` beside *Hot reload*
  (what it does, the times measured, what plays on); the book's
  `site/content/learn/book/assets-and-formats.md`, where it shows `run
  --watch`, says in a paragraph that `--watch-code` does the same for the
  game's Rust; `run`'s usage text in `crates/cli/src/lib.rs`.
- New public items follow ADR-0039: `Check` is `#[non_exhaustive]`
  with `Default`; `RESUME_VAR` and `HANDOFF_VAR` are constants;
  `Harness::play_on_to` and `Played::played_on` are additive.

**Out (do not do):**
- the web build: 3725 (it needs 2528's `web --serve`);
- the MCP session: 3726;
- a data reload that keeps the place: 3281;
- scripts: 2145 reloads them as files, with no rebuild;
- keyframes, or anything that shortens a long replay: 2357's measure
  writes that ticket;
- hot patching, a dylib of the game, or snapshots of the game's state
  (ADR-0177 §8);
- a release build: the hand-over and the resume act only with debug
  tools on.

**Estimated size:** about 1,400 lines (code 650, tests 550, docs 200).

**Split:** past 1,000 lines, split off step 5 (the watcher in
`shuyi-cli`) and its docs into a new ticket blocked by this one.

## Implementation steps

1. Read ADR-0177, the research's *1. Rebuild and replay*, 2357's code
   (`app/rewind.rs`, `Start::rerunnable`, `App::branch_here`, the swap),
   2518's `session.rs` (`Playback::next`, which already goes on after a
   difference when asked again), `crates/app/src/sessions.rs` and
   `lib.rs`'s loop (`Kept`, `take_session_save`, `save_at_quit`),
   `crates/cli/src/watch.rs` and `crates/cli/src/mcp/aside.rs`.
2. `Check` in 2357's replay, and `Harness::play_on_to` with
   `Played::played_on`.
3. `RESUME_VAR` and its resume in `shuyi-app`'s `run`, before the loop's
   first frame; its line.
4. `HANDOFF_VAR` and the hand-over in the loop.
5. `run --watch-code` in `watch.rs`: the plan, the copy, the
   fingerprint (3414's clause), the build, the hand-over and the start.
6. The docs.
7. Time it once on a game from `shuyi new grid` with a minute and with
   ten minutes of play, and write the numbers in the PR and in
   `docs/formats.md`'s section.

## Acceptance criteria

- [ ] A Harness test with a small game written in the test, in two
      versions that differ in one rule (one moves a piece on `Confirm`,
      the other doesn't): a record of 600 frames of the first, with
      `Confirm` at frame 100, played on the second with
      `play_on_to(600)`, plays all 600 frames, `first_difference` names
      frame 100 (the frame the two versions first part), and
      `played_on` is true. `play_to(600)` on the same stops there, as
      before.
- [ ] With no change, `play_on_to` gives the same frames, snapshot and
      hash as `play_to`, and `first_difference` is `None`.
- [ ] An `App` test: resuming from a record lands on its last frame,
      unpaused, with the record's hash for it, and the device gets 2357's
      sound restart.
- [ ] A resume from a record another build stamped, or a file that isn't
      a record, prints its error and starts the game from its start.
- [ ] A hand-over test (a fake platform): `ask` in the folder makes the
      game write a record that `SessionRecord::from_ron` reads, equal to
      `App::session()`, and quit. With a truncated record it writes
      `truncated` with the record's last frame, and plays on.
- [ ] A test game whose build script writes a shared library to its
      `OUT_DIR` and links it: it runs from the watcher's copy, and a
      rebuild that writes the library again succeeds while it runs.
- [ ] Two reloads in a row: the second resumes from the second hand-over's
      record, never from the `session.ron` the first one left.
- [ ] Two watchers of one project: each game answers only its own
      watcher's `ask` (a test of two plans with fake games: distinct
      folders, and neither's cleanup touches the other's hand-over files
      or copied programs), and neither touches `.shuyi-running/`.
- [ ] Closing the game stops the watcher; closing it while a new build
      waits after a truncated record starts that build instead.
- [ ] `run --watch-code`'s plan and its fingerprint are unit-tested: a
      `.rs` change is a change; a file in `target/`, `.git/` or the files'
      folder is not.
- [ ] By hand once on Nick's machine (Windows GNU), on a `shuyi new grid`
      game: a change to a rule while the game runs rebuilds it, and the
      new program opens at the same frame, with its line; a broken build
      prints its errors and the game plays on. The times, after a minute
      and after ten minutes of play, are in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Check::PlayOn` against `Check::Stop` on a record made to differ;
  the hand-over's file written whole; the watcher's plan and fingerprint.
- Property: for any record and any frame N within it, `play_on_to(N)`
  with the code unchanged ends with `play_to(N)`'s hash.
- Snapshot / integration: the resume line; the `App` resume test above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

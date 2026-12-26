---
id: "3388"
title: "verify --complete boots the native export: a capture build of the package runs a few frames, and the ship bar fails when it doesn't start or paints nothing"
type: feature
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/verify/ship", "crates/cli/src/contract/export.rs", "crates/cli/src/export.rs", "crates/app/src"]
---

# 3388 — verify --complete boots the native export

## Context

The research of 2026-12-21 (ticket 2934,
[`docs/research/2934-ai-engines-december-2026.md`](../../docs/research/2934-ai-engines-december-2026.md),
gap 15) found that Talos Engine's `export.run` boots the exported
program offscreen and returns its first frame
(`https://docs.talosengine.ai/latest/api/tools/index.html`).

`verify --complete` (4002, done; `docs/contract.md` §verify) checks the
game against its ship bar and, for `web` (`SH2213`), only that
`export web` builds. Nothing checks that a native export starts. A
program that builds and then fails at start (a missing file in the
bundle, a panic in setup) passes every check an agent runs. CI exports the
engine's own examples; a game's own CI and its agent start no export.

The capture mode (`crates/app/src/capture.rs`, ADR-0052) already runs a
plan of exact frames, keeps the game's storage in memory, writes the
pictures and exits by itself. So this ticket boots a capture build of the
package, not the shipped program, and adds no start mode to what players
get. Four things stand in the way today:

- **An export refuses the feature.** `no_debug_features`
  (`crates/cli/src/export.rs:1337`) and `live_link::refuse` refuse
  `capture` in any export (ADR-0094 §2), `--with capture` included. And
  the template's game crate has no `capture` feature.
- **The player's folder is touched first.** `run_app` calls
  `StorageAt::find`, which may move an old save folder, and
  `install_log`, which writes log files in the real one, before it looks
  at the plan (`crates/app/src/lib.rs:595`, `:611`, `:626`).
- **Exit 1 means a pixel differs from the raster**, which says nothing
  about starting.
- **A capture that falls on the loading card exits 2.** Only a plan that
  presses an action by name waits for the load.

Amended 2026-12-22 (audit): the capture build is the design, in place of a new start mode in shipped programs, and the check never touches the developer's own saves.

## Nick input

None.

## Scope

**In:**
- **A capture build of a package**, made by a switch on `ExportCx` that
  only the engine's own code can set: no field of `ExportInput`, no flag
  of `export`. It turns on `shuyi-app/capture` for that one build, and
  lets that one feature past the two checks above. `export` itself
  refuses the feature as today. The ADR amends ADR-0094 §2.
- **A capture run leaves the player's folder alone:** in a build with the
  feature and a plan named, `run_app` finds no storage folder, moves
  nothing and writes no log file (the log goes to stderr). Every capture
  run gains this.
- **A plan may wait for the load** (a field of the plan's file, off by
  default), as a plan that presses an action does today.
- **A new ship part `native`** in `verify --complete`, after `web`:
  - it exports the capture build for the host's target into
    `target/shuyi/verify/native`, unpacks it, and runs it from there with
    a plan `verify` writes: wait for the load, 10 frames, one capture;
  - it passes when the program exits 0 or 1 within 60 seconds and the
    window's picture isn't one colour. A difference from the raster is
    not this part's to judge;
  - else it fails with a new code (the next free `SH22xx` when this
    lands), its `why` holding stderr's last 20 lines.
- **A limit on the verdict** says that a capture build of the package was
  run, not the shipped program. A window shows for a moment while it
  runs.
- On a machine with no display (CI on Linux), the part is skipped with a
  limit, never failed, unless a virtual display is found (`DISPLAY` set).
- **Either order with 4051:** if 4051 is done, `native` is a part no game
  can waive, refused in `not_ours` like `web`; if not, nothing to do
  (4051 leaves `native` out of the parts it lets a game waive).
- **Either order with 3336:** if 3336 is done, it has settled how a
  capture build of a package is made: use that and add no second switch;
  if not, this ticket adds the switch, and 3336 uses it.
- **Either order with 4560:** if 4560 is done, `native` is an export row
  of the bar's table: it runs only when every cheaper part and scenario
  held, or by `--part native`; if not, nothing to do (4560 puts `native`
  under its gate).

**Out (do not do):**
- Running exports for targets other than the host's.
- Comparing the frame with anything (4067 does reference pictures).
- Launching packages in CI on Windows and macOS: 3336.
- An environment variable that a shipped program reads to stop itself.
  **From 4808 (done):** a shipped program has one start of that kind,
  `SHUYI_START_CHECK` (ADR-0259, `cargo shuyi try-package`): headless, with
  a report and no window or picture. This ticket's window still needs the
  capture build, and adds nothing to that start.

**Estimated size:** about 850 lines (code 350, tests 350, docs 150).

## Implementation steps

1. `crates/app`: the storage folder and the log file skipped in a capture
   run, and the plan's wait for the load
   (`crates/platform/src/capture.rs`, `play_frames`).
2. The switch on `ExportCx`, `no_debug_features` and `live_link::refuse`
   reading it. Check that Cargo takes `--features shuyi-app/capture` for
   a game whose `shuyi-app` is an optional dependency, as the template's
   is; if it doesn't, name the feature through `shuyi`.
3. The `native` part in `crates/cli/src/contract/verify/ship.rs`, and its
   code with its page in `crates/cli/errors/`.
4. Tests: the example game's export starts and paints; a test game
   that panics in setup fails the part with its message.
5. `docs/contract.md`'s `verify` section and the problem codes table;
   the `shuyi-ship` skill; the ADR (the `write-adr` skill).

## Acceptance criteria

- [ ] `verify --complete` on an example game, and on a new game from the
  template, passes `native` on Windows and leaves a PNG that isn't one
  colour.
- [ ] A game that panics in setup fails `native` with its code and the
  panic's message in `why`.
- [ ] A game whose capture differs from the raster still passes
  `native`.
- [ ] A game whose load takes 100 frames passes `native`.
- [ ] A save folder and an old one that would be moved, each holding a
  marker file, are byte-equal before and after a capture run, with no log
  file added.
- [ ] `export <target> --with capture` is still refused, with its message
  unchanged.
- [ ] With no display on Linux the part is skipped with a limit.
- [ ] The verdict's limits say a capture build was run.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the switch lets `capture` alone past the two checks, and no other
  debug feature; the plan's wait; how each exit code and picture is
  judged.
- Integration: the two cases of step 4, the first marked to run only
  where a display is present; the untouched save folder.

## Completion notes

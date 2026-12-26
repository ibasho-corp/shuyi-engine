---
id: "3361"
title: "A Linux package tells the player which system library is missing and how to install it"
type: feature
milestone: After MVP
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-03
---

# 3361 — A Linux package names a missing system library to the player

## Context

Nick decided on 2026-12-03 (ticket 3351, [`docs/decisions.md`](../../docs/decisions.md#2026-12-03-a-linux-game-needs-alsas-library-and-tells-the-player-when-its-missing))
that a Linux game keeps needing ALSA's library, and that a player who
lacks it is told so:

> "require and notify player if they don't have"

Today the program names `libasound.so.2` in its `DT_NEEDED` (ADR-0142;
CI's `sound-parity` job checks it), so on a system without it the
loader refuses the program before any of the game's code runs. A player
who started it from a terminal sees `error while loading shared
libraries: libasound.so.2: cannot open shared object file`; one who
started it from the desktop's menu or a file manager sees nothing at all.
The game's own code can't say anything: it never runs. So the notice
comes from the package around the program.

The class is every library the program needs from the system, not ALSA's
alone: the same failure happens for any `DT_NEEDED` entry the system
lacks (3071 lists them per target: glibc's own, `libgcc_s.so.1`,
`libasound.so.2`, `libudev.so.1`). The notice covers all of them, read
from the program, not from a list written twice.

The package is written by `crates/cli/src/export/desktop.rs` (`pack`),
its desktop entry by `crates/cli/src/export/identity.rs`
(`desktop_entry`, whose `Exec` is the program's name), and CI checks it
with `tools/export-check/check.sh` against `tools/export-check/linux.txt`
in the Steam Linux Runtime's sniper image (`shuyi_cli::export::SNIPER`).
The page is [`docs/targets/desktop.md`](../../docs/targets/desktop.md)
(*What a Linux package needs to start*).

## Nick input

None. (His decision of 2026-12-03 is the requirement. The notice's words
are engine text a game may not change; if a game asks to change them,
that is a new ticket.)

## Scope

**In:**
- **A launcher the player starts.** The Linux package's `<bin>` at its
  root becomes a small POSIX `sh` script, and the program is renamed in
  the same folder (for example `<bin>.bin`; choose and say why in an
  ADR, the `write-adr` skill). **It stays in the package's root:** the
  engine finds what ships beside the program from the program's own
  folder (`std::env::current_exe()`'s parent): its pack
  (`crates/app/src/pack_file.rs`, `program_dirs`), its music folder
  (`crates/app/src/audio.rs`, `platform_folder`; sound effects are
  embedded in the program and read no folder), its voices
  (`crates/app/src/audio/voice.rs`) and the files copied beside it. A
  layout that moves the program into a subfolder moves those too, or
  teaches the engine to find them, and the ADR says which. The script asks the system's loader which needed
  libraries it can't find, without running the program (glibc's
  `ld.so --list`, through the interpreter the program's `PT_INTERP`
  names, or an equivalent that runs nothing of the game), and:
  - when none is missing, `exec`s the program with the player's
    arguments, so its exit code, signals and standard streams are the
    program's;
  - when one is missing, doesn't start it, exits non-zero, and says, on
    standard error and in a dialog when there is a desktop
    (`zenity`, then `kdialog`, then `xmessage`, whichever is found; none
    found is standard error alone), the game's name, each missing
    library, and the package that brings it on Debian/Ubuntu, Fedora
    and Arch (`libasound.so.2`: `libasound2t64` on Debian 13 and Ubuntu
    24.04 and later, where `libasound2` is only a virtual package,
    `libasound2` before them, `alsa-lib` on Fedora and Arch;
    `libudev.so.1`: `libudev1`, `systemd-libs`, `systemd-libs`; another
    library: its name alone).
- The desktop entry's `Exec` names the launcher, and a player who runs
  `./<bin>` from the folder runs it too: the way to start the game
  doesn't change for them. Steam's launch option, which names `<bin>`,
  still works.
- `docs/targets/desktop.md`: the package's layout, and *What a Linux
  package needs to start* says what the player sees. The book's
  [Targets and export](../../site/content/learn/book/targets-and-export.md)
  says it in one line.
- `tools/export-check/linux.txt` and `check.sh` follow the new layout.
- **The disclosure lists both files.** `Desktop::shipped`
  (`crates/cli/src/export/desktop.rs`) names `<bin>` as the Linux
  program today; it names the launcher (written by the export) and the
  renamed program as two entries, so a game with a `disclosure` part
  still exports and its `exposure-report.json` lists both.

**Out (do not do):**
- Loading ALSA at run time, or starting silent without it: Nick decided
  against it (2026-12-03).
- The audit of what a package loads against a list (3071). **Either
  order with 3071:** if 3071 is done, the launcher's package names for
  each library sit beside 3071's list (one table, not two); if not,
  nothing to do here (3071 adds the names to its list when it lands).
- Windows and macOS: their loaders show their own dialog for a missing
  DLL or framework, and they need no system library a player installs.
- The `linux-arm64` package (3071 adds it; the launcher is the same
  script, so it needs nothing of its own there).

**Estimated size:** about 700 lines (code 250: the script, the layout
in `pack` and `desktop_entry`; tests and CI 300; docs and ADR 150).

## Implementation steps

1. Write the ADR: the launcher, where the program moves, why a script
   (the loader refuses a program before its code runs, and Steam and
   desktop entries start whatever `Exec` names), and why no list of
   libraries is written into it.
2. Add the launcher's text to `shuyi-cli` (an `include_str!` of a file
   under `crates/cli/src/export/`), written into the package with mode
   0755 by `pack`, the program moved to its new place; `archive_folder`
   marks both executable.
3. Point `desktop_entry`'s `Exec` at the launcher (it already is `<bin>`
   if the launcher keeps that name; then nothing changes there).
4. Update `tools/export-check/linux.txt` and `check.sh` (the program the
   checks read is the moved one; the launcher is checked to be `sh`).
5. CI: in the `export` job's Linux leg, after the check, run the
   package's launcher in a container with no `libasound.so.2` (the
   sniper image with it hidden, or `debian:bookworm-slim`, which lacks
   it), with no display, and assert its exit code is non-zero and its
   standard error names `libasound.so.2` and `libasound2t64`; then run
   it where the library is, with `--version` or the game's quickest
   exit, and assert the program ran and read its pack.
6. Docs (step 1's ADR, `desktop.md`, the book).

## Acceptance criteria

- [x] A Linux package's `<bin>` is a launcher that starts the program
      unchanged when every needed library is found (exit code and
      arguments passed through).
- [x] Without `libasound.so.2`, the launcher doesn't start the program,
      exits non-zero, and names the library and its Debian/Ubuntu
      (both names, before and after the `t64` rename), Fedora and Arch
      packages on standard error; CI proves it in a
      container without the library.
- [x] With a desktop and `zenity` or `kdialog` present, the same words
      show in a dialog (tested with a stub `zenity` on `PATH` that
      records its arguments).
- [x] The missing libraries come from the program itself, so a library
      added to `DT_NEEDED` later is covered without editing the
      launcher.
- [x] The desktop entry and Steam's launch start the launcher.
- [ ] ~~A packed release (`--release`, with its pack and a music folder
      beside the program) started through the launcher loads its pack
      and plays a music track from that folder; CI runs one.~~ (not done:
      moved to 3362; CI here traces the pack read and the music folder
      found beside the program, and no example ships a track to play)
- [x] A game with a `disclosure` part exports the Linux package, and
      `exposure-report.json` lists the launcher and the renamed program.
- [x] An ADR records the layout.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`shuyi-cli`): `pack` writes the launcher at `<bin>`, executable,
  and the program at its new place; the tar lists both as executable.
- Script: run with a stub loader that reports one library `not found`,
  and with none; and with a stub `zenity` on `PATH` (in CI's Linux leg,
  or a test run under `sh` on Linux).
- Integration (CI): the exported package in a container without
  `libasound.so.2` says so and exits non-zero; with it, a packed release
  starts through the launcher, loads its pack and plays a track from its
  music folder.

## Completion notes

Done as ADR-0193 says. A Linux package's `<bin>` is a POSIX `sh` launcher
(`crates/cli/src/export/launcher.sh`, filled in by `launcher.rs`), and the
program is `<bin>.bin` beside it in the package's root, so the pack, the
music and voice folders, the files beside it and the crash report's
`/proc/self/maps` lookup find it as before. The export reads the program's
loader from its `PT_INTERP` header (a small ELF64 reader, no new
dependency) and writes it, the game's name and the program's file name
into the launcher as quoted words. The launcher runs `<loader> <bin>.bin`
in glibc's trace mode (`LD_TRACE_LOADED_OBJECTS=1`, which runs nothing of
the game) and takes each `=> not found` line: none,
it `exec`s the program; else it names each library and, for
`libasound.so.2` and `libudev.so.1`, the Debian/Ubuntu (both ALSA names),
Fedora and Arch package, on standard error and in `zenity`, `kdialog` or
`xmessage` (the first found) when `DISPLAY` or `WAYLAND_DISPLAY` is set,
and exits 127 as the loader does. A system without the loader is told so;
a listing that fails otherwise starts the program as before.

- `desktop::pack` writes both, executable; `archive_folder` takes the list
  of executables (`executables`), and `repackage` (a recipient's copy)
  the same; `Desktop::shipped` lists the launcher (written by the export)
  and `<bin>.bin` (the program); `export --run` starts the launcher. The
  desktop entry's `Exec` stays `<bin>`, now the launcher.
- Tests: `launcher::tests` (the `PT_INTERP` reader on hand-made headers,
  the quoting, and on Unix the script under `sh` with a stub loader, a
  stub program and a stub `zenity`: the arguments and exit code passed
  through, two missing libraries, the dialog's words, a missing loader, a
  start through a symlink); `export::tests` (the tar's two `0000755`
  entries, the launcher's text with the loader, the disclosure's two
  sources). The script was also run by hand under Ubuntu 24.04's `dash`
  in WSL, with the real loader on `/bin/ls` (passed through) and with the
  stubs.
- CI: `check.sh` checks the launcher is `sh`, parses, names `<bin>.bin`
  and the program's loader, and both are executable in the `tar.gz`;
  `linux.txt` lists `hello-grid.bin`. `tools/export-check/launcher.sh`, as
  steps of the `bench` job (which already needs `export` on an Ubuntu
  runner: ADR-0188's host, so no new job and no ledger row), runs the
  package in `debian:bookworm-20261123-slim` (pinned by digest, no ALSA
  library): exit 127, the loader's own message absent, the library and
  its packages named; again with `DISPLAY` and a stub `zenity`; then on
  the runner, with the library, under Xvfb and `strace`: still running
  after 10 seconds, `<bin>.bin` started, its pack opened and a `music`
  folder found beside it.

Deviations:

- The music criterion is moved to 3362: no example or template ships a
  music track, so CI traces that the packed release found its music
  folder beside the program through the launcher, not that it played a
  track.
- `tools/sound-parity/footprint.ron` covers `docs/targets/desktop.md`'s
  two lines naming `sound-parity` and `in-house-sound`, which 3351 (#803)
  added uncovered (its CI run on `main` was cancelled): CI's
  `sound-give-up` failed this PR on them.
- Trace mode, not the ticket's `ld.so --list`: on a real missing library
  `--list` stops with the loader's own error (exit 127, glibc 2.39 in WSL
  and 2.36, CodeRabbit's finding on #808) and lists nothing, so the
  launcher would have started the program. A test now runs the real
  loader on a copy of `/bin/true` whose `libc.so.6` is renamed.
- 3071's clause on the package names (**Either order with 3361**) now
  says what holds, and its `linux-arm64` step says the launcher needs
  nothing of its own there.

Searched the game for what reads the Linux package (`gh search code
--repo ibasho-corp/visions-of-shuyi 'export linux'`, `'linux.tar.gz'`,
`'export-report.json'`): its `scripts/check-release-package.sh` lists
`$bin` as the package's program and reads its sections and mode there,
so its pin move lists `$bin.bin` too and reads the program there.

Breaking: shuyi-cli: the Linux package: `<bin>` is a launcher script and the program is `<bin>.bin` beside it; a game's own check of its package reads the program at `<bin>.bin`

```migration
since: 0.1.0
what: A Linux package's program is `<bin>.bin`; `<bin>` beside it is the sh launcher players start.
old: <folder>/<bin> (the program)
new: <folder>/<bin>.bin (the program), <folder>/<bin> (the launcher)
before: |
  program="$out/$folder/$bin"
after: |
  program="$out/$folder/$bin.bin"
find: ['program="$out/$folder/$bin"']
```

Behaviour: shuyi-cli: `shuyi export linux` writes one more file, `<bin>`, the launcher, which `exposure-report.json` lists; `export --run` on Linux starts the launcher.

Skills: none, no schema, template, format or problem code changed; `shuyi-ship` names the Linux package a `tar.gz`, which still holds.

Game: the game's pin move adapts `scripts/check-release-package.sh` (the `Breaking:` line above).

Follow-ups: 3362

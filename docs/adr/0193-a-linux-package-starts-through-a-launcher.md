# ADR-0193: A Linux package starts through a launcher that names a missing library

- **Status:** Accepted
- **Date:** 2026-12-03
- **Related tickets:** 3361, 3351, 3071
- **Governs:** `crates/cli/src/export/launcher.rs`,
  `crates/cli/src/export/launcher.sh`

## Context

Nick decided on 2026-12-03 (ticket 3351, [`docs/decisions.md`](../decisions.md#2026-12-03-a-linux-game-needs-alsas-library-and-tells-the-player-when-its-missing))
that a Linux game keeps needing ALSA's library and that a player who
lacks it is told so. The program names `libasound.so.2` in its
`DT_NEEDED` (ADR-0142), and with it glibc's own libraries,
`libgcc_s.so.1` and `libudev.so.1`. On a system without one of them the
loader refuses the program before any of its code runs: from a terminal
the player reads `error while loading shared libraries: libasound.so.2:
cannot open shared object file`, from the desktop's menu or a file
manager nothing at all. The game's own code can't say anything, since it
never runs.

What starts the game is a name: the package's desktop entry has
`Exec=<bin>`, Steam's launch option names `<bin>`, and a player in a
terminal types `./<bin>`. Whatever answers to that name runs first.

The engine finds what ships beside the program from the program's own
folder, `std::env::current_exe()`'s parent: its pack
(`crates/app/src/pack_file.rs`, `program_dirs`), its music and voices
(`crates/app/src/audio.rs`, `folder_beside`), and every file
`export.beside` copies there. A crash report on Linux finds the
program's code in `/proc/self/maps` by `current_exe()`'s path.

## Decision

1. **`<bin>` is a launcher, the program is `<bin>.bin` beside it.** The
   Linux package's root holds `<bin>`, a POSIX `sh` script, and the
   program renamed `<bin>.bin` in the same folder. The program doesn't
   move to a subfolder, so `current_exe()`'s parent is still the
   package's root: the pack, the music and voice folders, what ships
   beside it and the crash report's lookup need no change. `.bin`, not
   `.x86_64`: the arm64 package (3071) is the same script with the same
   name for its program. Nothing else changes for a player: the desktop
   entry's `Exec`, Steam's launch option and `./<bin>` start the
   launcher.
2. **The launcher asks the loader, and runs nothing of the game.** The
   export reads the program's `PT_INTERP` (its loader,
   `/lib64/ld-linux-x86-64.so.2` on x86-64) and writes it into the
   launcher with the game's name and the program's file name
   (`crates/cli/src/export/launcher.rs`, the text
   `crates/cli/src/export/launcher.sh`), with the program's own
   permissions, so it is exactly as runnable as the program; the
   archive writes both `0755`. At run time the launcher runs
   `<loader> <bin>.bin` in glibc's trace mode
   (`LD_TRACE_LOADED_OBJECTS=1`, for that command alone, as `ldd` asks
   for it), which maps the libraries, lists them and stops before any of
   the program's code, and takes each line `<name> => not found`. Not
   `<loader> --list`: it stops at the first library missing with the
   loader's own error (exit 127), and lists none.
   - None missing: it `exec`s the program with the player's arguments,
     so the exit code, signals and standard streams are the program's.
   - One or more missing: it doesn't start the program, writes on
     standard error the game's name, each missing library and, for the
     ones it knows, the package that brings it on Debian and Ubuntu
     (`libasound2t64` on Debian 13 and Ubuntu 24.04 and later,
     `libasound2` before them), Fedora and Arch; another library by its
     name alone. With a desktop (`DISPLAY` or `WAYLAND_DISPLAY` set) it
     shows the same words in a dialog: `zenity`, then `kdialog`, then
     `xmessage`, the first found. It exits 127, the code the
     loader itself exits with for a missing library.
   - The loader itself missing (a system without glibc, such as one
     built on musl) is said the same way, naming the loader.
   - The listing failing for another reason starts the program as
     before: the launcher never stops a game it can't judge.
3. **No list of libraries in the launcher.** Which libraries are missing
   comes from the program, through the loader, so a library added to
   `DT_NEEDED` later is covered without touching the launcher. The
   launcher holds only the package names of the libraries it knows
   (`libasound.so.2`, `libudev.so.1`); when 3071 lands its list of what
   a package loads, those names move beside that list as one table.
4. **The notice's words are the engine's.** A game doesn't change them;
   its name is the `app` part's (`Identity::name`), else the program's.
5. **What checks it.** `desktop::pack`'s tests read the tar's modes (both
   files executable) and the launcher's text; `launcher.rs`'s tests run
   the script under `sh` with a stub loader and a stub `zenity`, on
   Linux and macOS. CI's `bench` job, which needs the `export` job's
   package on an Ubuntu runner (its host, ADR-0188), runs the package
   in `debian:bookworm-slim`, which lacks `libasound.so.2`, and on the
   runner with it, where it starts the packed release under Xvfb and
   traces that the program read its pack and found its music folder
   beside itself (`tools/export-check/launcher.sh`).

## Consequences

- A player without ALSA's library, or another the program needs, is
  told what to install, from a terminal or the desktop.
- The package holds one more file, written by the export; the
  disclosure lists the launcher and `<bin>.bin`
  (`Desktop::shipped`), and the report's program (its second size) is
  `<bin>.bin`, which `check.sh`, the recipient's marks and
  `export --run` read.
- A player who starts `<bin>.bin` directly skips the check and gets the
  loader's own message, as before.
- Starting the game costs one `sh` and one run of the loader's listing:
  a few milliseconds.
- The words are English only: a launcher has no game text to read them
  from. A player's language in the notice would need the game's text
  outside the pack; no ticket asks for it.

## Alternatives considered

- **Loading ALSA at run time, or starting silent without it** — Nick
  decided against it (2026-12-03).
- **The program in a subfolder (`bin/<bin>`), the launcher at the
  root** — the pack, music, voices, files beside it and the crash
  report's lookup would each have to learn a second folder, for no gain
  to the player.
- **A list of libraries written into the launcher** — written twice, it
  goes stale the day `DT_NEEDED` changes; the loader knows the real one.
- **`ldd`** — a wrapper around the same listing, which some minimal
  systems lack (it ships in a separate package on some distributions);
  the loader is there whenever the program can start at all.
- **Reading `PT_INTERP` in the script** — POSIX `sh` has no way to read
  the program's header but `od` and arithmetic; the export has the
  program's bytes already, and the loader's path doesn't change after
  it is built.
- **A small static program as the launcher** — it would need a build of
  its own for each architecture and could show no dialog without the
  libraries a desktop has; `sh` and a dialog tool are on every desktop.

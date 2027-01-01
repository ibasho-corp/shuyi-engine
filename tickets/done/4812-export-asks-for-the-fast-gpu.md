---
id: "4812"
title: "A game's export says whether a laptop runs it on the fast graphics chip, and by default it doesn't ask"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4812 — A game's export says whether a laptop runs it on the fast graphics chip, and by default it doesn't ask

## Context

1. **The request:** a request from the game Tarrowby Idle
   (https://github.com/ibasho-corp/tarrowby-idle, `engine-notes.md`, "A
   laptop runs the game on its integrated chip"). The game itself needs
   the default, off; it asks for the choice to exist.
2. **The job:** a game with heavy graphics runs on a laptop's fast chip
   without the player setting it, and a light one saves the battery.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** a laptop with two graphics chips picks one when a
   program starts. NVIDIA's and AMD's drivers for Windows look in the
   program's export table for `NvOptimusEnablement` and
   `AmdPowerXpressRequestHighPerformance`, each a 32-bit 1. On Linux a
   desktop entry says `PrefersNonDefaultGPU=true`. The engine writes
   neither, so a game can't ask.
5. **An example from another genre:** an action game with many lights and
   particles asks for the fast chip; a card game doesn't.

**What a build does today:** `windows_resource`
(`crates/cli/src/export/desktop.rs`) already compiles an object that is
linked into the game's program alone (`ExportCx::rustc_args`), and
`desktop_entry` (`crates/cli/src/export/identity.rs`) writes the Linux
entry.

## Nick input

None. It is off unless a game says so, and nothing changes for a game that
doesn't.

## Scope

**In:**
- `export.gpu` in `shuyi.ron`: `any` (the default) or `fast`. A new field
  of `ExportPart`, which is `#[non_exhaustive]`, with an enum of its own
  that is `#[non_exhaustive]` too (ADR-0039). Additive.
- **Windows, `fast`:** the two names are in the program's export table,
  each with the value 1.
- **Linux, `fast`:** `PrefersNonDefaultGPU=true` in the desktop entry.
- With `any`, the program and the entry are what they are today.
- Debug and release exports alike. The answer and `export-report.json` say
  what was asked.
- `docs/contract.md`, `docs/targets/desktop.md` (what it costs in battery,
  and that a player's own choice in Windows' Settings wins) and the
  `shuyi-ship` skill.

**Out (do not do):**
- macOS: the package's floor is Apple silicon, which has one chip.
- The web: the browser picks. The Playdate: it has none.
- `cargo run`: a developer picks in the system's settings.
- Linux launcher variables of one driver (`DRI_PRIME`,
  `__NV_PRIME_RENDER_OFFLOAD`): a wrong one can stop a game from opening.
- Choosing by a measurement at run time.
- A new dependency.

**Either order with 4805:** if 4805 is done, the object here is named by
what it is made of too, by its `object_name`; if not, nothing to do (4805
names each object the export links).

## Implementation steps

1. Read `docs/targets/desktop.md` and confirm the two names and their type
   on NVIDIA's and AMD's own pages. Write the addresses in the docs.
2. **The object.** Assemble one small COFF object in the export's work
   folder with binutils' `as` (it comes with `windres`, which the export
   already needs): the two data symbols, and a `.drectve` section that
   exports them (`-export:<name>,data`). `rustc_args` then takes a list of
   objects. If the linker drops the exports, hand it a `.def` file as a
   second link argument instead, and say which in the notes. No `unsafe`
   and no cargo feature in `shuyi-app`: the choice stays in `shuyi.ron`.
3. `doctor` looks for `as` where it looks for `windres`, only for a
   project that says `fast`.
4. The Linux entry.
5. The check of the exported program: `tools/export-check/identity.sh`'s
   Windows leg and its test in `crates/cli/tests/it/exported.rs`, with the
   fixture game Lune Café saying `fast`.

## Acceptance criteria

- [x] The exported Windows program of a project that says `fast` has both
      names in its export table, each pointing at a 32-bit 1: read from the
      file by the test, in a release build, with the GNU linker and with
      lld.
- [x] A project that says nothing exports a program with neither name, and
      a Linux entry equal to today's.
- [x] `desktop-file-validate` passes on the entry with the new line.
- [x] An unknown value is an error with its place in `shuyi.ron`.
- [ ] ~~If a laptop with two chips is at hand, the notes say which one ran
      each build~~ (not done: dropped, nobody tried it: the run that built
      this opens no window, and the steps for a person are in the notes)
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5). (It adds none.)
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the setting read, its default, the entry with and without it, the
  assembled text.
- Integration: the export table of a real exported program, in CI's
  `export` job.

## Completion notes

`export.gpu` (`any`, the default, or `fast`) in `shuyi.ron`
(`project::GpuChoice`, `export/gpu.rs`). With `fast`, the Windows export
assembles `gpu.o` with binutils' `as` and links it beside the identity's
resource; the Linux entry gains `PrefersNonDefaultGPU=true`; the answer and
`export-report.json` carry `gpu: "fast"`; `doctor` checks `as`.

- The `.drectve` section was enough: GNU ld 2.47 and lld 14 both exported
  the names, so no `.def` file.
- Deviation: `ExportCx::rustc_args` keeps its signature, since changing it
  to a list would break the public API. A private `linking_args` takes the
  list, and `build` goes through a private `build_linking`.
- Added: a warning when a Linux export says `fast` and has no `app` part,
  which has no desktop entry to ask with.
- Run on Windows: `bash tools/export-check/identity.sh windows` (release,
  lld then GNU ld; Hello, Grid for the program that asks nothing). The
  Linux leg, with `desktop-file-validate`, is CI's `export-linux` job.
- **Which chip ran:** nobody tried it. To try it on a laptop with two:
  1. In `examples/hello-grid/shuyi.ron`, add `gpu: fast,` to the `export`
     part.
  2. From that folder, `cargo shuyi export windows --release`, and unzip
     `dist/export/windows/hello-grid-*-windows.zip`.
  3. Check that Windows' Settings > System > Display > Graphics has no
     choice of its own for `hello-grid.exe` (change nothing).
  4. Run `hello-grid.exe`. In Task Manager > Details, right-click a column
     header > Select columns > GPU engine: it shows `GPU 0` or `GPU 1`,
     and the Performance tab says which number is which chip.
  5. Take the line out, export again, and compare.

Behaviour: shuyi-cli: nothing changes for a game that doesn't say `export.gpu: fast`: its program and desktop entry are what they were.

Book: none, the setting is a packaging choice, documented in `docs/targets/desktop.md` and the `shuyi-ship` skill; the Learn pages are at their size budget.

Playdate: none, only its tests' export context gained the new field.

Coordinated: no messages sent (the conductor's instruction); `shuyi-crew announce` listed the running peers, and none was told.

Follow-ups: none

---
id: "4076"
title: "A web export runs wasm-opt with the library it needs on Windows, tries it before it compiles the game, and says why it failed, as doctor does"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-25
touches: ["crates/cli/src/web.rs", "crates/cli/src/wasm_opt.rs", "crates/cli/src/export/web.rs", "crates/cli/src/contract/doctor.rs", "docs/contract.md"]
---

# 4076 — A web export runs wasm-opt with the library it needs, and says why it failed

## Context

Found by the audit of 2026-12-21, which wrote that `wasm-opt` 133 crashes
on Nick's Windows machine unless it is held to one core. **Corrected
2026-12-25:** the cause is the wrong library, and one core hides it in one
mix only. The `wasm-opt.exe` there was built by `cargo install` with the
GNU toolchain, so it loads `libstdc++-6.dll`, and Windows takes the first
copy on `PATH`. The same empty module, two runs each:

| First on `PATH` | `--version` | `-Oz`, all cores | `-Oz`, `BINARYEN_CORES=1` |
| --------------- | ----------- | ---------------- | ------------------------- |
| `PATH` as it is (MSYS2's `ucrt64`) | 0xC0000139, entry point not found | the same | the same |
| Git's `mingw64\bin` (as Git Bash has it) | works | 0xC0000005 | works |
| MSYS2's `mingw64\bin`, the toolchain's | works | works | not needed |
| no copy at all | 0xC0000135, DLL not found | the same | not tried |

With Windows' own error mode (a person's console; an agent's shell turns
it off) the first row doesn't even fail: Windows holds the program behind
a dialog until someone clicks it away.

So `shuyi export web --release` can't work there, and nothing says why:

- `RealWasmOpt::optimize` (`crates/cli/src/web.rs`) keeps only
  `status.success()`. The export's whole error is `wasm-opt failed, and a
  release export needs it`.
- `wasm-opt` first runs after the game has compiled, minutes in.
- `shuyi doctor` doesn't look for `wasm-opt` at all, broken or missing.

3099 (done) made a release export need `wasm-opt`, and tested it missing,
not crashing.

## Nick input

None.

## Scope

**In:**
- **The right library.** On Windows, before the first run: when
  `wasm-opt.exe` loads `libstdc++-6.dll` and the copy Windows would take
  isn't the GCC toolchain's, run it with that toolchain's folder first on
  the `PATH` of that one process, and say so. The toolchain is MSYS2's
  `mingw64`, else a folder on `PATH` with a `gcc.exe`, and its library
  must be built on the C runtime `wasm-opt.exe` is built on. If it crashes
  even so, run it once more with `PATH` as it is.
- **A real error.** It names how `wasm-opt` ended in words (a missing or
  wrong library on Windows said as that), the last lines it printed, what
  to do and the command.
- **Checked first.** A release web export tries `wasm-opt` on an empty
  module before it bakes and compiles the game. `wasm_opt: optional`
  still only warns.
- **`shuyi doctor`** gets an optional check, `wasm-opt`: missing, broken,
  or working, with the folder it is given. It never fails `doctor`.
- `docs/contract.md`'s `export` and `doctor` parts, `docs/targets/desktop.md`,
  the book's export chapter and `skills/shuyi-ship/SKILL.md`.

**Out (do not do):**
- Changing the user's `PATH`, copying or installing a DLL.
- Shipping or downloading `wasm-opt`, or an optimizer of our own.
- A retry on one core: it hides the wrong library in one mix.
- A debug package's name and folder, `bench` and the report's `release`
  field: 4809.

**Estimated size:** about 650 lines (code 330, tests 290, docs 40).

## Implementation steps

1. A module of its own, `crates/cli/src/wasm_opt.rs`: the `WasmOpt` trait
   gives back the exit status and the output, and the choice of the
   library and the error are above it, so a fake can test them.
2. The early try in the web exporter's `prepare`; `doctor`'s check through
   `Probe`.

## Acceptance criteria

- [x] With a fake that works only with its toolchain's library, a release web export succeeds, never runs it with the wrong one, and says which folder it used.
- [x] With a fake that always fails, the error holds the command, the exit status and the tool's last output line, and the game wasn't compiled.
- [x] `doctor` tells the three states apart, and none of them fails it.
- [x] On the machine it was found on, from PowerShell with its `PATH` as it is, a release web export of a new game passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5): it adds none.
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: which library is chosen, over folders of files; the runs, the
  error's text and the early check, over a fake `WasmOpt`; the `doctor`
  check over a fake `Probe`.
- **Guard:** the fake whose `PATH` leads to another compiler's library.

## Completion notes

Done on 2026-12-25.

- **The ticket was wrong about the cause**, and its Context and Scope are
  corrected above. The one-core retry is dropped. It fixes one mix, Git's
  library first on `PATH`, where the toolchain's folder fixes it on every
  core; with `ucrt64` first it does nothing.
- **No run with the wrong library, rather than a retry after it.** In a
  console Windows holds such a program behind a dialog, so failing first
  would hang the export until someone clicked. The library is chosen by
  reading the files: `wasm-opt.exe` and each `libstdc++-6.dll` name the C
  runtime they load (`msvcrt.dll`, or the UCRT), which tells `mingw64`
  from `ucrt64`. If no toolchain is found, or its copy doesn't work, the
  program runs with `PATH` as it is, and that dialog can still show.
- **Proved on the machine it was found on** (Windows 11, `wasm-opt` 133
  from `cargo install`, PowerShell, `PATH` as it is), with a new game made
  by the published 0.1.0:
  - before, on 0.1.0: compiled for 1 min 39 s, then `SH3011: wasm-opt
    failed, and a release export needs it`, exit 1;
  - after, the same game on this branch: exit 0 with the package made,
    also with Windows' own error mode, as a person's console has it;
  - a `wasm-opt.exe` changed to need a library that isn't there: `SH1003`
    in 1.4 s (11.6 s while other builds ran), nothing compiled, 0xC0000135
    said in words; `doctor` says
    the same and exits 0.
- **Split:** a debug package's name and folder, `bench` and `release` are
  4809, a breaking change this fix shouldn't carry.
- **Not this ticket's, in a commit of its own:** a test of 4322 (done),
  `a_full_list_sorts_within_the_default_limit`, compares the whole sorted
  list, not only its last item. It was left unmerged.
- The class: `wasm-opt` is the one outside program the tools run that
  Cargo installs without its library. GCC's own programs (`windres`,
  `objcopy`) have theirs beside them.

Follow-ups: 4809
Guard: `a_wrong_library_on_path_never_runs_when_the_toolchains_is_found` and `the_library_is_the_toolchains_that_fits_unless_windows_takes_it_anyway` (`crates/cli/src/wasm_opt/tests.rs`) fail if a run takes `PATH`'s library over the toolchain's, and `a_release_web_export_knows_a_broken_wasm_opt_before_it_builds` if the early try goes
Behaviour: shuyi-cli: a release web export whose `wasm-opt` is missing or broken stops before it compiles the game, and a broken one is `SH1003` (exit 3), not `SH3011`; the error says how it ended and what to do
Behaviour: shuyi-cli: `doctor` has one more optional check, `wasm-opt`, after `blender`

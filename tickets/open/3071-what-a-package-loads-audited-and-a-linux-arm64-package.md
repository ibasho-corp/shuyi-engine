---
id: "3071"
title: "What a package loads, audited against a list per target, and a linux-arm64 package"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["3004"]
nick_input: none
completed:
---

# 3071 — What a package loads, audited, and `linux-arm64`

## Context

3004 built `shuyi export <target>` ([ADR-0058](../../docs/adr/0058-export-packages-carry-nothing-of-the-build-machine.md),
`crates/cli/src/export.rs`): the `windows`, `linux`, `macos` and `web`
exporters, the path search, the debug file, and CI's `export` job. Its
PR passed 600 changed lines, so two pieces of its scope moved here
(3004's step 8):

- **The library audit.** Today only CI's shell script,
  `tools/export-check/check.sh`, looks at what a program loads, and only
  on the examples: the Windows program's DLLs (no MinGW runtime) and the
  Linux program's newest `GLIBC_` version. A game's own export checks
  nothing of it. An exe that needed `libwinpthread-1.dll` would run on a
  builder with `C:\msys64\mingw64\bin` on `PATH` and nowhere else; a
  Linux program linked against a library the sniper SDK has and a
  player's system lacks would fail before any bug report.
- **`linux-arm64`.** Linux on Arm (a Raspberry Pi 5 with 64-bit
  Raspberry Pi OS, ChromeOS's Linux on an Arm Chromebook) needs no new
  backend. GitHub's `ubuntu-24.04-arm` runners are free for public
  repositories (since 2025-08-07). Valve's sniper SDK image is amd64 only
  (its registry, read 2026-10-29), so this package builds in
  `debian:bullseye`, whose glibc (2.31) is the same floor.

Amended 2026-12-22 (audit): a game can name a system library of its own,
the contract's version stays, and the ticket says where it splits.

## Nick input

None.

## Scope

**In:**
- **The audit**, in `crates/cli/src/export/libraries.rs`, run by every
  native exporter after its build on the packaged program:
  - It reads the program with the `object` crate and checks each
    library it loads against its target's list in
    `crates/cli/export/libraries.ron`. That file is embedded with
    `include_str!` and read with `ron`. It is the tool's own table, not
    an asset kind, so it isn't registered in `Formats`. The lists are
    data so that 3032's CPAL integration, 3079's final quad-snd removal
    and 3333's removal of macroquad update one file.
  - `windows`: the PE import table (`PeFile::import_table`) names only
    Windows' own DLLs and its API sets (`api-ms-win-*`). No
    `libgcc_s_seh-1.dll`, `libwinpthread-1.dll` or `libstdc++-6.dll`.
  - `linux` and `linux-arm64`: `DT_NEEDED` names only glibc's own
    libraries, `libgcc_s.so.1`, `libasound.so.2` and `libudev.so.1`. The
    version needs (`SectionTable::gnu_verneed`) ask for no `GLIBC_`
    version above the list's floor (2.31).
  - `macos`: the program loads only from `/System/Library/` and
    `/usr/lib/`, and it has an `arm64` slice. Macs are Apple silicon
    alone (decision of 2026-11-29), so no Intel slice is asked for:
    the export writes one `arm64` slice (3359, done), read as one
    `MachOFile`.
  - A library the package itself carries beside the executable passes.
  - A failure refuses the package with a new problem code (the next free
    `SH30nn`, its row and its page) and names the library, the rule and
    the setting below.
  - **A library the game itself needs.** The engine's list can't know
    every one, and without a setting a game that links, say,
    `libdbus-1.so.3` could be exported only by a new engine release (a
    plausible case; no game has asked). So `TargetExport`
    (`crates/cli/src/project.rs`, an entry of `export.targets`) gains
    `loads: Vec<String>`, empty by default: the libraries of that target
    the game says its players have, written as the program names them (on
    macOS the whole path). They are allowed on top of the engine's list,
    and the report marks each as the game's. It is per target, since a
    library has another name on each system.
    - MinGW's runtime DLLs are refused even when listed: no player's
      Windows has them.
    - The Linux launcher (3361, below) has no package names for such a
      library, so it lists the bare name, as it does today for one it
      doesn't know.
  - `export-report.json` gains `loads` (what each program loads) and,
    on Linux, `glibc` (the newest version it asks for). Both are added
    answer fields, so `contract::VERSION` stays (ADR-0150).
  - `object` is Apache-2.0 OR MIT, both on `deny.toml`'s allow
    list. Use it with `default-features = false` and only the features
    `std`, `read_core`, `elf`, `macho` and `pe` (no `compression`).
    **From 3441 (done):** `shuyi-cli`'s `addr2line` 0.27 brought
    `object` 0.40 into `Cargo.lock` (and as a dev-dependency of
    `shuyi-cli`); use 0.40, so `Cargo.lock` holds one.
  - **From 3032 (done):** CPAL links ALSA; it doesn't open it with
    `dlopen`. Built in the sniper SDK, the sound probe of each backend
    needs `libasound.so.2`, `libc.so.6`, `libdl.so.2`, `libgcc_s.so.1`,
    `libm.so.6` and `libpthread.so.0`, and asks for glibc 2.30 at the
    newest (CI's `sound-linux-floor` job). So keep `libasound.so.2` in the
    `linux` and `linux-arm64` lists, and audit a build with
    `in-house-sound` on x86-64 and Arm Linux as well as the default one.
    From 3351 (done): a Linux game keeps needing it (decision of
    2026-12-03). **From 3361 (done):** the Linux package's launcher
    (`crates/cli/src/export/launcher.sh`, its `packages` function, ADR-0193)
    names the Debian/Ubuntu, Fedora and Arch package of
    `libasound.so.2` and `libudev.so.1`: move those names into this
    list's table, so one table holds them, and write the launcher's
    `packages` from it at export. Final
    old-backend removal is 3079, not a reason to remove a still-used
    system library.
  - **From 3010 (done):** the Playdate's exporter
    (`crates/cli/src/export/playdate.rs`) runs 3004's path search on its
    ELF and DLL, but no audit, since this ticket's list file isn't
    there yet. Add a `playdate` list to it (expected empty: a `no_std`
    game links everything statically) and run the audit on the ELF in
    that exporter.
  - **Either order with 3012:** if 3012 is done, its `steam-deck`
    exporter runs the audit against the `linux` list too; if not,
    nothing to do (3012 runs it).
  - **Either order with 3333** (parked, from 3034): if 3333 is done,
    the audit reads what winit and wgpu load (ADR-0136 §14); if not,
    nothing to do (3333 checks `libraries.ron` against them when it
    removes macroquad).
  - CI's `tools/export-check/check.sh` drops its DLL and `GLIBC_` checks,
    which the audit then makes in every export.
- **`linux-arm64`**, an exporter like `linux`
  (`crates/cli/src/export/desktop.rs`) for `aarch64-unknown-linux-gnu`:
  a `tar.gz`, the `desktop` profile's check, the debug file with
  `--release`, and the run step on an Arm Linux host. CI's `export` job
  gains a `linux-arm64` leg on pushes to `main`, on `ubuntu-24.04-arm` in
  `debian:bullseye` pinned by digest (record the image and how it was
  checked in the job's comment), with the `-dev` packages that
  `scripts/setup-linux.sh` installs, and `tools/export-check/` gets its
  file list. **From 3049 (done):** `desktop::pack` writes the desktop
  entry and the hicolor icons (`identity::linux_files`) into every
  `System::Linux` package, so `linux-arm64` carries them as `linux`
  does, and its file list names hello-grid's
  `{base}/share/applications/io.github.zafnok.shuyi-engine.hello-grid.desktop`
  as `linux.txt` does. **From 3361 (done):** every `System::Linux`
  package's `<bin>` is the launcher and its program `<bin>.bin`
  (ADR-0193); the launcher reads the program's loader (`PT_INTERP`,
  `/lib/ld-linux-aarch64.so.1` on Arm) at export, so `linux-arm64`
  needs nothing of its own, and its file list names `{base}/hello-grid`
  and `{base}/hello-grid.bin` as `linux.txt` does. **From 3050
  (done):** `linux-arm64` fills `host()` (`Host::LinuxArm64`),
  `container()` and `ci()` (`InCi::Build`), which the trait requires;
  the tests `every_registered_exporter_says_where_ci_builds_it` and the
  templates job's plan check (`.github/workflows/ci.yml`, four entries
  today) list it, and `export.yml` maps `linux-arm64` to
  `ubuntu-24.04-arm` already. **Either order with 2504:** if
  2504 is done, its `packages.yml` builds `linux-arm64` from the plan with
  nothing added; if not, nothing to do.
- **Docs.** `docs/targets/desktop.md` gains the `linux-arm64` package:
  what it runs on (marked untested until someone runs it on a
  Raspberry Pi 5 or an Arm Chromebook, with how to report), and how to
  make it by hand in `debian:bullseye`; and the audit's lists, with
  what to do when a game's program loads a library the list lacks:
  ship it beside the program, or name it in `loads`.
  [ADR-0058](../../docs/adr/0058-export-packages-carry-nothing-of-the-build-machine.md)
  §8 already says every exporter passes the audit: no new ADR unless the
  design changes.
- The `shuyi-ship` skill (`skills/shuyi-ship/SKILL.md`) names
  `linux-arm64` among the targets, and the audit; `check-skills` passes.

**Out (do not do):**
- Windows on Arm as its own build (`aarch64-pc-windows-gnullvm`); the x64
  exe runs there through Prism. A ticket when a player or a game asks.
- State hashes equal on x86_64 and Arm: 2116.
- The game's identity in the packages (3049) and releases from a tag
  (3050).

**Estimated size:** about 1,000 lines (code 500, tests 350, docs 150).
**Split:** past 800 lines, split off the `linux-arm64` exporter (its bullet
in **In**, step 5 and its criterion) into a new ticket blocked by this
one. The two halves share only the list's `linux-arm64` entry. That PR then
drops `linux-arm64` from this title, adds the new id to 3339's
`blocked_by` (it uses both halves), and moves 2504's clause and ADR-0058
§8's pointer to it.

## Implementation steps

1. Add `object` to `crates/cli/Cargo.toml` with the features above; run
   `cargo deny check` (no change to `deny.toml`).
2. Write `crates/cli/export/libraries.ron` and
   `crates/cli/src/export/libraries.rs`: the lists, the reading of PE,
   ELF and Mach-O, and the rules; call it from `desktop::pack` and the
   macOS packing after the path search. Add `TargetExport::loads`.
3. Add the problem code, its row in `contract::codes::TABLE` and its page
   in `crates/cli/errors/`.
4. Add `loads` and `glibc` to `ExportOutput` (additive: **from 2096
   (done)** it is `#[non_exhaustive]`), regenerate the schemas and add
   their fingerprint to `versions.json` (added answer fields keep
   `contract::VERSION`, ADR-0150).
5. Add the `linux-arm64` exporter and its CI leg.
6. Update `tools/export-check/check.sh`, `docs/targets/desktop.md`,
   `docs/contract.md`'s `export` row and the skill.

## Acceptance criteria

- [ ] A test feeds the audit the test binary itself
      (`std::env::current_exe()`) on each OS of CI's `test` matrix, and
      the audit names that OS's C library (`kernel32.dll`, `libc.so.6`,
      `/usr/lib/libSystem.B.dylib`).
- [ ] A fixture list without one of those libraries refuses the package
      and names the library. A library inside the package passes.
- [ ] A library outside the list passes when the target's `loads` names
      it, and the report marks it as the game's; another target's `loads`
      doesn't help it. `libwinpthread-1.dll` is refused either way (tests).
- [ ] `libraries.ron` reads (test).
- [ ] `shuyi export windows` on an example, on Nick's machine, lists only
      Windows' own DLLs and API sets in its report.
- [ ] CI's `linux` package's report shows no `GLIBC_` version above the
      floor, and it loads nothing outside the list.
- [ ] CI's `linux-arm64` package is built on `ubuntu-24.04-arm` and
      passes the same audit.
- [ ] `cargo deny check` passes with no change to `deny.toml`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the audit's rules over a fixture list, and with the game's
  `loads`; `libraries.ron` reads;
  the report's new fields.
- Integration: the audit over the test binary itself on Windows, Linux
  and macOS (CI's `test` matrix); the `linux-arm64` export in CI with its
  report checked.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

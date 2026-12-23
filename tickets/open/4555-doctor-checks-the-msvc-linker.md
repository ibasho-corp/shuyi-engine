---
id: "4555"
title: "On Windows' MSVC toolchain, `shuyi doctor` finds a missing linker and lists what `export windows` still needs"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/doctor.rs", "crates/cli/src/contract/doctor/**"]
---

# 4555 — `shuyi doctor` checks the MSVC toolchain's linker

## Context

Found by the audit of 2026-12-22, twice, by reading the code.

`checks` (`crates/cli/src/contract/doctor.rs:506-559`) looks for a linker
on a `windows-gnu`, a Linux and a macOS host. For `x86_64-pc-windows-msvc`
it looks for none, and a test holds it so: "Another host's MSVC toolchain
needs no MSYS2", with exactly four required rows, `rust`, `cargo`,
`rustup` and `wasm-target` (`doctor.rs:1498-1500`).

Two things follow for someone whose Rust is the MSVC one, which is
rustup's default on Windows:

- **No linker.** Without Visual Studio's C++ build tools, `doctor` passes
  and `setup` says "nothing to install, every check of doctor passes".
  The first `cargo run` then fails to link. The Quick start says the MSVC
  toolchain needs those tools, but sends the reader to `doctor` to check.
  rustup's own installer offers the tools, so this meets people who
  declined, or whose Rust came another way.
- **No Windows export.** The exporter always builds
  `x86_64-pc-windows-gnu` (`crates/cli/src/export/desktop.rs:28-32`). It
  needs that Rust target, and MSYS2's `gcc`, `windres` and `objcopy`.
  `doctor` names none of the four on this host, so `export windows` can
  fail once for each.

3582 (done) put *installing* the Build Tools out of its scope. It didn't
rule out checking for them.

## Nick input

None.

## Scope

**In:**
- **A required row `msvc-linker`** on a host that ends in
  `-windows-msvc`. It passes when any of these holds:
  1. `vswhere.exe` (`C:\Program Files (x86)\Microsoft Visual
     Studio\Installer\vswhere.exe`), asked with `-latest -products *
     -requires <component> -property installationPath`, prints a path. The
     component is `Microsoft.VisualStudio.Component.VC.Tools.x86.x64`, or
     `…VC.Tools.ARM64` on an `aarch64` host;
  2. the environment or a Cargo configuration names a linker for the
     host's triple (`export::paths`' `linker_var` and its reading of
     `linker`), as for `lld-link` or `rust-lld`;
  3. the terminal is a developer prompt: `LIB` is set and `link.exe` is
     found.
  `link.exe` alone never passes it: Git for Windows has another program
  of that name.
- Its help gives the two ways out: the Build Tools with the C++ workload,
  which a person installs, or Rust's GNU toolchain with the lines the
  Quick start has. It says that the Windows SDK, which linking needs too,
  isn't checked. `install` stays `None`: `rustup set default-host` changes
  the user's other projects, so setup never runs it.
- **An optional row `windows-export`** on the same host: which of the
  `x86_64-pc-windows-gnu` target, `gcc`, `windres` and `objcopy` are
  missing, in one help with the lines that install them
  (`install::command("msys2-gcc", …)` and `rustup target add`).
- `docs/contract.md`'s *doctor*, and the Quick start where it speaks of
  Visual Studio's tools.

**Out (do not do):**
- Installing the Build Tools, or changing the default host.
- Building the Windows package with the MSVC toolchain.
- Which Rust `setup` installs (4554 does it).

## Implementation steps

1. Add the two rows beside the GNU ones, asked through `Probe::output`,
   `exists` and `env_linker`. A new question to the machine (`LIB`) is a
   method of `Probe` with a default, so the trait doesn't break.
2. Give the tests' MSVC machine the answer of a healthy one, in one
   helper: `doctor.rs:935` and `:1410`, and `doctor/sidecar.rs:78` and
   `:123` use it and must still pass.
3. Change the count at `doctor.rs:1500`.
4. The docs.

## Acceptance criteria

- [ ] An MSVC machine with no Visual Studio and no configured linker fails
      `doctor` with `SH1003`, and the row names both ways out.
- [ ] The same machine with Git's `link.exe` on `PATH` still fails.
- [ ] A machine whose configuration or environment names a linker for the
      host passes.
- [ ] `setup --yes` on a machine without the tools runs no command for the
      row, and prints its help.
- [ ] `windows-export` lists every missing piece at once, and never fails
      `doctor`.
- [ ] `doctor` still passes on CI's Windows runners, whose Rust is the
      MSVC one (the tests that run the real `doctor`).
- [ ] The completion notes have a `Behaviour:` line, and a `Guard:` line
      naming the tests of the first two boxes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit, on `Fake` machines: each box above, and an `aarch64` host asking
  for the ARM64 component.

## Completion notes

*(Filled in by the session that completes the ticket.)*

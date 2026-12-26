---
id: "4554"
title: "`shuyi setup` installs the one Rust a game pins, never runs rustup's installer over a rustup that is there, and `shuyi doctor` downloads nothing"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/doctor.rs", "crates/cli/src/contract/doctor/**", "crates/cli/src/mcp/**"]
---

# 4554 — `shuyi setup` installs the pinned Rust once

## Context

Found by the audit of 2026-12-22, by reading the code. What rustup itself
does below is general knowledge, not run here: step 1 records it.

1. **A new machine gets two toolchains.** The README and the Quick start
   run `shuyi setup --yes` before `shuyi new`, so no `rust-toolchain.toml`
   is in the folder. `install::fill`
   (`crates/cli/src/contract/doctor/install.rs:135`) falls back to
   `stable`, and `rustup()` (`:72-85`) passes no `--profile`, so rustup's
   default profile, which has `rust-docs`. The new game pins `1.100.0`.
   rustup keeps `stable` and `1.100.0` apart even when they are one
   version, so the first cargo command in the game downloads a second one.
   `scripts/setup-linux.sh:112` already does better: `--profile minimal
   --default-toolchain none`.
2. **An installed rustup gets the installer again.** In a game whose
   pinned Rust is missing (a fresh clone, an engine bump), setup's probe
   sets `RUSTUP_AUTO_INSTALL=0` (`doctor/setup.rs:284`), so both `rustc
   -vV` and `rustup target list --installed` fail. `fill` then finds no
   rustup (`:144`) and gives the whole installer with
   `--default-toolchain <the game's pin>`, on Windows also `--default-host
   x86_64-pc-windows-gnu`. That can change the developer's own defaults,
   where `rustup toolchain install` was enough. The test
   `only_an_old_rustc_beside_rustup_is_updated_rather_than_installed`
   (`doctor.rs:901-914`) holds this wrong answer.
3. **The same in the old terminal.** After `setup --yes`, that terminal
   has no `~/.cargo/bin` on its `PATH`. `doctor` says Rust is missing, and
   a second `setup --yes` runs the installer again.
4. **`doctor` can install a toolchain.** `ThisMachine::output` and
   `starts` (`doctor.rs:217`, `:241`) don't set the variable, so `shuyi
   doctor` in such a game lets rustup download it, silently, as `output()`
   keeps its stderr. The MCP tool is marked read-only. Over MCP
   `Processes::workspace` (`crates/cli/src/mcp/forward.rs:247`) runs
   `cargo locate-project` there before `doctor` starts.

**The last time:** 3582 (done) turned automatic installs off for setup's
own checks only. The class is every probe `doctor` and `setup` run.

## Nick input

None.

## Scope

**In:**
- **One command builder** for probes in `doctor.rs`, with
  `RUSTUP_AUTO_INSTALL=0`, which `ThisMachine` and setup's `Here` both
  use. `Here` keeps only its extra `PATH` folders and hands every other
  method to `ThisMachine`, `names_in` too, which it lacks today.
- **Which Rust.** The working folder's pin; else the channel, components
  and targets of the `rust-toolchain.toml` this `shuyi` embeds
  (`template::built_in_base_file`), in place of `stable`.
- **A machine with no rustup:** the installer with `--profile minimal
  --default-toolchain <that Rust>`, the components and the wasm target, so
  the separate wasm step is not needed there.
- **A machine with rustup:** a new probe `rustup --version`, which works
  with no toolchain. When it answers and `rustc -vV` doesn't, the `rust`
  row says which Rust is missing, and `rust`, `cargo`, `rustup` and
  `wasm-target` share one command: `rustup toolchain install <that Rust>
  --profile minimal` with components and target. Where no pin applies and
  rustup has no default toolchain, `rustup default <that Rust>`.
- **rustup in its own folder but not on `PATH`** (`folder_of`,
  `setup.rs:158`): `doctor` says it is installed and not on this
  terminal's `PATH`, with the line that adds it. `setup` puts the folder
  on its own checks' `PATH` and installs nothing again.
- **MCP:** `doctor` through the server starts no command without the
  variable, the workspace lookup included.
- `profile = "minimal"` in the template's `rust-toolchain.toml`.

**Out (do not do):**
- `cargo shuyi doctor`: cargo's own rustup proxy runs before any of our
  code, and installs the pin.
- Making `shuyi check` and the other commands find cargo off the `PATH`.
- The linker on Windows' MSVC toolchain (4555 does it), and what the
  README says of `PATH` (4511 does it).
- The minimum Rust a game asks for (4217 does it).

## Implementation steps

1. On CI, or in a container, record what rustup prints and exits with when
   the pinned toolchain is missing and the variable is 0: `rustc -vV`,
   `rustup --version`, `rustup target list --installed`. Use the real text
   in the `Fake`s.
2. The builder, then the new probe, then `install::fill`'s three cases.
3. Update the exact strings in `install.rs`' tests (`:191-214`,
   `:357-426`), `setup.rs`' and `doctor.rs:901-914`.
4. The MCP lookup, with a fake `Forwarding` or a stand-in cargo.
5. `binaries.yml`'s `setup` job: after setup, make a game with
   `--engine-path`, run `cargo metadata` in it, and count toolchains.
6. `docs/contract.md`'s *doctor* and the Quick start's *Install Rust*.

## Acceptance criteria

- [ ] No command that `setup` offers holds `--default-toolchain` or
      `--default-host` when `rustup --version` answers, for any failed
      row (a test over every row).
- [ ] Every probe of `ThisMachine` and `Here` carries
      `RUSTUP_AUTO_INSTALL=0`, and no step does.
- [ ] `binaries.yml`'s `setup` job ends with exactly one line in `rustup
      toolchain list` after a cargo command in a new game.
- [ ] With rustup in `~/.cargo/bin` and off the `PATH`, `setup --yes` runs
      no Rust step.
- [ ] The completion notes have a `Behaviour:` line, and a `Guard:` line
      naming the first two tests.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and `shuyi-cli`'s clippy and tests pass locally.

## Tests required

- Unit, on `Fake` and `Installs` machines: nothing installed, outside a
  game and in one; rustup there with the pin missing; rustup there, off
  the `PATH`; an old `rustc` beside rustup, as today.
- Integration: the `setup` job above. The gain is one toolchain download
  in place of two, with no `rust-docs`. Write the seconds of both in the
  notes, from the job's log before and after.

## Completion notes

*(Filled in by the session that completes the ticket.)*

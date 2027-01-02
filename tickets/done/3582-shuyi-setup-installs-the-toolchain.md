---
id: "3582"
title: "shuyi setup [--yes] installs what doctor finds missing (Rust, the linker, the system's libraries), and the install line ends with it"
type: infra
milestone: MVP
tier: 1
model: opus-5.5 / gpt-6.1-sol
effort: high
status: done
blocked_by: ["3562"]
nick_input: none
completed: 2026-12-01
---

# 3582 — `shuyi setup` installs the toolchain

## Context

3562 put a prebuilt `shuyi` one line away (`site/static/install.sh` and
`install.ps1`, the archives of `.github/workflows/binaries.yml`). It
split `shuyi setup` off at its own **Split** line, since the PR was at
2,171 counted lines with it and 1,059 without. Until this ticket, the
install line ends with `shuyi doctor`, which says how to install each
missing piece in prose, and the agent works out the commands from it.
The blind race (3432) counts those minutes (`minutes_to_engine`).

**From 3562 (done):** the code is written and tested, on the local
branch `t3582-shuyi-setup` of Nick's checkout (not pushed: the pre-push
hook's ticket lint refuses a `t3582-` branch before 3582 is done). Its
one commit of its own restores it on top of 3562's commit `6b3181bc`,
so after 3562 merges:

```bash
git fetch origin
git rebase --onto origin/main 6b3181bc t3582-shuyi-setup
```

replays only that commit. Without the branch, from any clone, the same
change is the diff between two commits of 3562's PR, which GitHub keeps
under `refs/pull/706/head` after the merge:

```bash
git fetch origin pull/706/head
git diff 6b3181bc 27145482 | git apply --3way
```

What it holds:

- `crates/cli/src/contract/doctor/install.rs`: each failed check that
  isn't optional gets an `install` field on `doctor`'s `Check`, the one
  command that installs it. Rust: rustup's installer with `-y` and the
  working folder's `rust-toolchain.toml` channel (else `stable`); on
  Windows `--default-host x86_64-pc-windows-gnu`. The web target:
  `rustup target add`. Windows: MSYS2 through `winget`, then its
  `pacman` (`-Sy --noconfirm --needed`), and `windres`/`objcopy` add
  `C:\msys64\mingw64\bin` to the user's `PATH`. Linux: the game's
  `scripts/setup-linux.sh` when the working folder has it, else one
  `apt-get`/`dnf`/`pacman` line for every missing row (`linux::install_all`),
  through `sudo` unless root. macOS: a new `xcode-tools` check
  (`xcode-select -p`), whose command a person runs.
- `crates/cli/src/contract/doctor/setup.rs`: `shuyi setup [--yes]`, in
  `COMMANDS`, routed before the project is found. Without `--yes` it
  lists the steps (one per command) and exits 3 when something is
  missing; with `--yes` it takes the checks again before each step (the
  host is unknown until Rust is there), runs the first command not run
  yet in `sh -c` or PowerShell, puts rustup's or MSYS2's folder first on
  the next checks' `PATH`, and checks the step's names again.
- The schema's `install` field (`doctor.output.json`, no break: the
  contract stays at 62, a new fingerprint line), `docs/contract.md`'s
  `doctor` section, and a `setup (no Rust)` job in `binaries.yml`.
- The docs as they were with `shuyi setup --yes` as the install line's
  last line (`crates/xtask/src/install_lines.rs`'s third line, the five
  pages, the scripts' last lines).

**The Windows linker:** MSYS2's, not Visual Studio's Build Tools. A new
game's `.cargo/config.toml` already names MSYS2's GCC, `doctor` checks
it, and the Build Tools' installer asks for an administrator, which an
agent can't click. The ticket asked to time both on a GitHub runner
first, but `windows-latest` has both installed already, so a fresh
install can't be timed there.

## Nick input

None. The binaries are unsigned with `SHA256SUMS` (Nick, 2026-11-28,
`docs/decisions.md`, *the analysis of other engines*); this is the rest
of that MVP ticket.

## Scope

**In:**
- Rebase the branch, run its tests, and land it as above.
- The install line's last line is `shuyi setup --yes`: `NEXT` in
  `install_lines.rs` and the five pages it checks (the quick start,
  Before you start, `site/llms-header.md`, the README,
  `skills/shuyi-new-game/SKILL.md`), and both scripts' last lines.
- The book's quick start says what setup installs on each system.
- `docs/releasing.md`: the `setup (no Rust)` job.
- **Either order with 2843:** if 2843 is done, the README's *For a
  coding agent* block is one of `check-install`'s pages: its line
  changes too; if not, nothing to do, and 2843 writes the line as it is
  then.

**Out (do not do):**
- Installing Visual Studio's Build Tools.
- A `--json` answer: `setup` is a command, not a contract operation.

**Estimated size:** about 1,150 lines (code 600, tests 300, docs 250),
as the branch measures.

**Split:** past 1,200 lines, split off the macOS `xcode-tools` check
into a new ticket.

## Implementation steps

1. Rebase the branch onto `main` and settle its conflicts.
2. `cargo test -p shuyi-cli --lib doctor` and `cargo test --bin xtask
   install_lines`; the schemas' tests (`crates/cli/tests/it/schemas.rs`).
3. Push, and read `binaries.yml`'s run on the PR: `setup (no Rust)`
   installs Rust on a runner with its Rust removed, and `doctor` passes.
4. Docs, then `run-gates`.

## Acceptance criteria

- [x] `shuyi setup` without `--yes` changes nothing and lists each
      missing piece with its command.
- [x] On a Linux runner with no Rust, `shuyi setup --yes` installs it
      and `doctor` then passes its Rust check (`binaries.yml`'s
      `setup (no Rust)` job, on this PR).
- [x] `cargo xtask check-install` holds `shuyi setup --yes` as the
      install line's last line on every page.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the host-to-OS mapping (`install::host_os`); each missing
  check's command; the plan's steps, one per command; `--yes` on a fake
  machine whose commands bring their programs (Rust first, then what its
  host needs); a step that fixes nothing runs once; the macOS step is
  left for a person.
- Integration (CI): `binaries.yml`'s `setup (no Rust)` job.

## Completion notes

The branch `t3582-shuyi-setup` (commit `9bad7feb`) was cherry-picked
onto `main` at `a899b36e`, the same as the rebase the Context gives.
`shuyi setup` (`crates/cli/src/contract/doctor/setup.rs`) and the
`install` field of `doctor`'s checks (`doctor/install.rs`) are as the
Context lists them. The install line's last line is `shuyi setup --yes`
on the five pages and in both scripts' last lines, and the book's quick
start says what setup installs on each system (*Install Rust*).
`docs/releasing.md` describes the `setup (no Rust)` job.

Run on this machine (Windows, GNU host, everything installed): `shuyi
setup` answers `nothing to install, every check of doctor passes` and
exits 0; `shuyi setup --nope` is refused with SH0001, exit 2.

Deviations, each from what `main` brought since the branch was written:

- The site moved to `https://shuyi.dev/`, and the site's pages give the
  one-liners through the `install_line` shortcode (`SITE_LINES`). The
  conflicts took `main`'s addresses and shortcode, and `SITE_LINES`'s
  third line is `NEXT`. The constant keeps `main`'s name `NEXT` (the
  branch had renamed it `SETUP`), as the Scope names it.
- `main`'s `binaries.yml` holds every checkout to the caller's tag and
  to the commit `plan` read (`check-install`). The branch's `setup` job
  predated that rule; it now checks out and compares the same way as
  `install`.
- The skill (`skills/shuyi-new-game/SKILL.md`) keeps `main`'s note that a
  `PATH` line printed by the script is run first, so `shuyi setup --yes`
  is its own block after it. Before you start keeps `main`'s sentence
  on the time before the first release, pointing at the quick start's
  *Build the tools from source*.
- The schemas' fingerprint is `b86e990ab7e229bc`, at contract 62
  (`cargo xtask contract`: no break of a client).
- The new code's doc comments name no ticket (`main`'s links check,
  docs/README.md rule 4), and `docs/contract.md` names 3582, not 3562.
  The quick start's systems are in italics, not bold (the book's
  glossary rule).
- The Scope's *Either order with 2843*: 2843 is open, so nothing to do
  here; its clause now says the line ends with `shuyi setup --yes`.

From the review: a `rust-toolchain.toml` channel that isn't a plain
toolchain name never reaches the shell (setup falls back to `stable`);
the MSYS2 GCC step puts `C:\msys64\mingw64\bin` on the user's `PATH`
itself, since its binutils pass the `windres` and `objcopy` checks and
their step never runs, and only when `gcc.exe` is there, failing the
step when `pacman` failed; a failed step puts no folder on the `PATH`
of setup's next checks, so setup never says done on that `PATH` alone; `setup`'s checks run with
`RUSTUP_AUTO_INSTALL=0`, so listing never installs a pinned toolchain.

Size: 1,411 counted lines, past the ticket's split point of 1,200, not
split: the macOS `xcode-tools` check the **Split** names was already
written and tested on the branch (about 40 lines), and finished work
isn't reverted (work-ticket §3); taking it out would leave the PR past
1,200 anyway.

Book: the quick start's *Install the tools* and *Install Rust*, and
Before you start's *Install the tools*, changed.
Skills: `skills/shuyi-new-game/SKILL.md`'s first step installs with
`shuyi setup --yes`; the schema's new field needs nothing else there.

No break: `doctor`'s answer gains a field (`install`, string or null),
and the contract stays at 62.
Behaviour: shuyi-cli: `shuyi doctor` on macOS has a new check, `xcode-tools` (`xcode-select -p`), which fails on a Mac without Apple's Command Line Tools.
Behaviour: shuyi-cli: each failed check of `shuyi doctor` that isn't optional names the command that installs it (`install`).
Behaviour: shuyi-cli: the install scripts' last line says `shuyi setup --yes` instead of `shuyi doctor`.

Searched the game (`gh search code --repo ibasho-corp/visions-of-shuyi
doctor`): its copy of `shuyi-new-game` comes from the engine's skill
pack and follows it at its next skill-pack update; no game code reads
`doctor`'s answer.

Nick input: none.
Follow-ups: 3591 (`setup --yes` runs a game's Linux script only when it is the engine's own)

---
id: "3980"
title: "The engine's windows-gnu builds link with lld, locally and in CI's windows-gnu jobs, and `shuyi doctor` installs it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: in-progress
blocked_by: []
nick_input: setup
completed:
---

# 3980 — windows-gnu links with lld

## Context

Found by the session-memory survey of 2026-12-14 (see 3978's Context).

`.cargo/config.toml` links `x86_64-pc-windows-gnu` with MSYS2's
`gcc.exe`, which runs GNU ld (bfd). bfd holds a lot of memory for each
link, and a test build ends in a burst of links:

- MEASURED, peak commit per link in a job object: a test or example
  exe averages 267 MB with bfd (max 570) and 33 MB with lld (max 91).
  The MCP host `shuyi.exe` goes from 315 to 51 MB, `xtask.exe` from
  417–534 to 56–88 MB. A checker relinked the same hello-grid objects
  and got 283 MB against 39 MB.
- MEASURED: in a test rebuild after one crate changes, at `-j 8`, the
  link phase peaks at 2.5–3.8 GB with bfd and 0.21–0.30 GB with lld.
  ESTIMATED at the default 24 jobs: 6–12 GB against 0.5–1.2 GB.
- A link is 2–4 times faster (2.4 s to 0.9 s per exe, MEASURED).
  Rebuilds after an edit were 11–40% faster (noisy, shared machine).
- Unchanged: the peak of a from-scratch build, which rustc sets (8,894
  MB with lld against 9,002 MB with bfd), and idle memory.
- MEASURED parity: 7,781 workspace tests and the 1,605 `shuyi-cli`
  library tests pass with lld, the DWARF crash tests included
  (`[profile.dev.package.shuyi-cli] strip = "none"`, ticket 2520).
  Output sizes are within 1%.

Two things the survey found that the change needs:
- **winapi's bundled import libraries hold GNU ld scripts that lld
  rejects.** `WINAPI_NO_BUNDLED_LIBRARIES=1` makes winapi link the
  system import libraries instead. bfd links fine with it too.
- **CI sets `RUSTFLAGS: -D warnings`** (`ci.yml:21`, `export.yml:63`),
  which replaces the config file's `rustflags`. Without a change there,
  CI keeps linking with bfd while developers link with lld.
  `CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS` doesn't help:
  `RUSTFLAGS` wins.

lld is not installed on Nick's machine (MEASURED: `C:\msys64\mingw64\bin`
has `ld.exe` and `ld.bfd.exe` only). rustup's own `rust-lld` lives under
a path that names the toolchain version, so it would move with every
`bump-rust`: the MSYS2 package is the stable choice.

## Nick input

**Setup:** once, in PowerShell, before this ticket's PR merges:

```powershell
C:\msys64\usr\bin\pacman.exe -S --needed mingw-w64-x86_64-lld
```

Then `Test-Path C:\msys64\mingw64\bin\ld.lld.exe` prints `True`.

## Scope

**In:**
- `.cargo/config.toml`, the `[target.x86_64-pc-windows-gnu]` table:
  `rustflags = ["-C", "link-arg=-fuse-ld=lld"]`, with a comment giving
  the measured numbers and this ticket. A new `[env]` table:
  `WINAPI_NO_BUNDLED_LIBRARIES = "1"`, with why.
- CI: each job that builds for `x86_64-pc-windows-gnu` adds
  `-C link-arg=-fuse-ld=lld` to its `RUSTFLAGS` and installs
  `mingw-w64-x86_64-lld` beside its gcc (`export.yml:107`'s pacman
  line, and any other windows-gnu job: `grep -n "windows-gnu\|pacman"
  .github/workflows/*.yml`).
- **Release exports.** A release `shuyi export` sets
  `CARGO_ENCODED_RUSTFLAGS` to its path-remapping flags
  (`crates/cli/src/export/paths.rs`, `remapped_flags`), and that
  variable wins over the config file's `rustflags`, as the module's doc
  says. So an export of the engine's examples would link with bfd. On a
  windows-gnu export whose project's `.cargo/config.toml` (its
  `[target.x86_64-pc-windows-gnu]` `rustflags`) names
  `link-arg=-fuse-ld=lld`, `remapped_flags` keeps `-C` and
  `link-arg=-fuse-ld=lld` before the remaps. A test in `paths.rs`
  beside `the_flags_go_after_the_ones_already_set_and_never_replace_them`
  covers it, and one that a config without it adds nothing.
- `shuyi doctor` (`crates/cli/src/contract/doctor/install.rs`): the
  MSYS2 install line gains `mingw-w64-x86_64-lld`, and a check reports
  a problem with that line when `ld.lld.exe` is missing from the
  mingw64 folder. The doctor also runs for games, whose windows-gnu
  config links with gcc's default ld (*Out*): the check runs only when
  the project's `.cargo/config.toml` selects lld (names
  `-fuse-ld=lld`), and a game without it is told nothing new. Its tests
  (`install.rs`'s, which already assert the line's packages) cover the
  new package, a project that selects lld with and without `ld.lld.exe`,
  and a project that doesn't select it.
- `AGENTS.md`, *Environment*: the pacman line names `mingw-w64-x86_64-lld`.
  `scripts/setup-linux.sh` is untouched (Linux doesn't use this table).
- The guard: an xtask check, run in `gates --fast`, that fails when
  `.cargo/config.toml` loses the link-arg or the env, or when a
  workflow job that builds for windows-gnu sets a `RUSTFLAGS` without
  the link-arg.
- **Roll-out:** the change rebuilds every unit once, as `rustflags`
  are part of each unit's fingerprint. Say in the PR body that worktrees
  rebuild on their next build, and that the main checkout should build
  first so that seeds from it (2078, 3982) carry lld-linked units.

**Out (do not do):**
- `templates/` and the tutorials' `.cargo/config.toml`. They ship to
  game developers, and a game without lld would fail to link. A
  follow-up ticket, written in this PR's completion notes, makes it a
  doctor-checked choice there.
- The game's repository: it adopts lld in its own ticket at a pin bump.
- MSVC and Linux targets.

## Implementation steps

1. Nick's setup (above).
2. `.cargo/config.toml` changes.
3. CI's windows-gnu jobs: `RUSTFLAGS` and the pacman package.
4. `doctor`: the package and the check, with tests. `paths.rs`: the
   release export keeps the link-arg, with tests.
5. The xtask check, with tests over fixtures (a config without the
   link-arg, a workflow job whose `RUSTFLAGS` lacks it).
6. Locally: `cargo nextest run --workspace` and `cargo test --doc
   --workspace` pass with lld, and the `shuyi-cli` crash tests that
   read DWARF pass. Record the link-phase peak of `touch
   crates/core/src/lib.rs; cargo test -p shuyi-cli --no-run` before
   and after in the notes.

## Acceptance criteria

- [ ] `cargo build -v --bin shuyi` shows `-fuse-ld=lld` on the link
      line, and the resulting `shuyi.exe` runs `shuyi doctor`.
- [ ] The workspace tests and doctests pass locally with lld, and the
      crash tests' backtraces still name `file:line`.
- [ ] CI's windows-gnu jobs link with lld (their logs show the flag).
- [ ] A release `shuyi export` of a windows-gnu example links with lld
      (`-v` shows the flag beside the remaps).
- [ ] `shuyi doctor` reports a problem, with the pacman line, when
      `ld.lld.exe` is missing in a project that selects lld, and nothing
      new in one that doesn't.
- [ ] The xtask check fails on each fixture and passes on the repository.
- [ ] The link-phase peaks before and after are in the notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: doctor's install line and missing-lld problem; the xtask check
  over fixtures.
- Integration: the workspace's tests with lld (step 6).

## Progress

- Steps 1, 2 and 4 done: lld installed, the config selects it (with `-B`, since MSYS2's mingw64 folder isn't on Nick's PATH), the release export keeps the config's lld flags, doctor checks `ld.lld.exe`; tests pass. Next: CI's export job, the xtask check, AGENTS.md.
- Steps 3 and 5 done: export.yml (and the template's byte-equal copy) installs lld; `cargo xtask check-lld` in `gates --fast` and CI's tickets job; AGENTS.md. Next: the workspace's tests with lld, the link-phase peaks.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

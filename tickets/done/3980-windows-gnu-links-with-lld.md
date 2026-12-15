---
id: "3980"
title: "The engine's windows-gnu builds link with lld, locally and in CI's windows-gnu jobs, and `shuyi doctor` installs it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: setup
completed: 2026-12-14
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

- [x] `cargo build -v --bin shuyi` shows `-fuse-ld=lld` on the link
      line, and the resulting `shuyi.exe` runs `shuyi doctor`.
- [x] The workspace tests and doctests pass locally with lld, and the
      crash tests' backtraces still name `file:line`.
- [ ] ~~CI's windows-gnu jobs link with lld (their logs show the flag).~~ (not done: dropped, the export job's cargo isn't verbose, so no log shows it; the same release-export path was shown locally, and `check-lld` holds the jobs)
- [x] A release `shuyi export` of a windows-gnu example links with lld
      (`-v` shows the flag beside the remaps).
- [x] `shuyi doctor` reports a problem, with the pacman line, when
      `ld.lld.exe` is missing in a project that selects lld, and nothing
      new in one that doesn't.
- [x] The xtask check fails on each fixture and passes on the repository.
- [x] The link-phase peaks before and after are in the notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: doctor's install line and missing-lld problem; the xtask check
  over fixtures.
- Integration: the workspace's tests with lld (step 6).

## Completion notes

What was done:

- `.cargo/config.toml`: `[target.x86_64-pc-windows-gnu]` `rustflags =
  ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]`,
  and `[env] WINAPI_NO_BUNDLED_LIBRARIES = "1"`, each with why and the
  measured numbers.
- A release `shuyi export`: `paths::lld_flags` merges the target's
  `rustflags` of every `.cargo/config.toml` in the project's folder and
  above, as Cargo does (the farthest first, arrays joined and a string
  replacing, so a project's own `-fuse-ld=` wins), for
  `x86_64-pc-windows-gnu` only, and keeps only gcc's linker settings
  (`-C link-arg=-fuse-ld=…`, and `-C link-arg=-B<folder>` only for the
  folder that holds the configured gcc) and nothing else, so no
  `--cfg` can turn a feature's code on behind the export's feature check
  and no other link-arg can add an input its notices don't name, when the last
  `-fuse-ld=` is lld and the nearest `linker` isn't a linker itself
  (`ld.lld`, `lld-link`); a `-B` it can't keep drops the lld choice with
  it, so gcc links with its own as before; a build that keeps them sets
  `WINAPI_NO_BUNDLED_LIBRARIES=1` itself, whatever the configuration's
  `[env]` says; and `remapped_flags` keeps those flags after
  the environment's and before the remaps (unless the environment already
  chooses a linker: a `-fuse-ld=`, or rustc's `linker=`). The export's
  check of debug and edition features (`live_link::refuse`) and its native
  notices resolve the build with the same flags (`ExportCx::lld_flags`,
  through `live_link::encoded_flags` and the new `Exporter::lld_flags`), so
  the three see one dependency graph: a `--cfg` in the configuration's list
  chooses the same dependencies for each. `Exporter::lld_flags` keeps none
  by default; the desktop exporter, whose builds run `ExportCx::build`,
  answers the configuration's, and the Playdate and web exporters, which
  hand Cargo their own flags, keep none, as before. When the environment
  names the target's linker (`CARGO_TARGET_<TRIPLE>_LINKER`), the
  configuration's gcc flags are kept by nothing. Tests beside
  `the_flags_go_after_the_ones_already_set_and_never_replace_them`: one
  that selects lld, one without it (the template's config among them).
- `shuyi doctor`: a check `lld`, after `msys2-gcc`, on a windows-gnu host
  when the project's Cargo configuration selects lld (each folder's, from
  the working folder up and the git root's, merged as the export merges
  them). It fails when `C:/msys64/mingw64/bin/ld.lld.exe --version`
  doesn't run (missing, or left broken by an install cut short), with
  `& C:/msys64/usr/bin/pacman.exe -Sy --noconfirm --needed
  mingw-w64-x86_64-lld` as its install. A linker the environment chooses
  (the last `-fuse-ld=` or `linker=` of its flags, or
  `CARGO_TARGET_<TRIPLE>_LINKER`) decides over the configuration: lld asks
  for the check, another skips it. The check proves lld is installed at
  MSYS2's place, not that gcc finds it there: the engine's `-B` makes it,
  and a configuration whose `-B` names another folder links with gcc's own
  linker in a release. A game from the template is told nothing new. The `msys2-gcc` install line installs
  `mingw-w64-x86_64-lld` with gcc.
- CI: `export.yml` (and the template's byte-equal copy) installs
  `mingw-w64-x86_64-lld` beside gcc.
- The guard: `cargo xtask check-lld` (`crates/xtask/src/lld.rs`), in CI's
  tickets job and in `gates --fast` when `.cargo/config.toml`, a workflow
  or the check changes. It fails when the config loses the link-arg or the
  env, when a job's cargo builds for the target under a `RUSTFLAGS` that
  lacks the link-arg, when a job installs MSYS2's gcc without lld, and when
  such a job runs `shuyi export` without `--release`. Its tests cover
  each, and the repository passes.
- The machine's setup names `mingw-w64-x86_64-lld` on its pacman line:
  the run-gates skill's `reference/setup.md`, where #954 (3945) moved
  `AGENTS.md`'s *Environment* setup (a deviation from the scope's
  `AGENTS.md`, as agreed with 3945).

Measured (Nick's machine, 2026-12-14, shared with other sessions' builds):

- Link-phase peak of `touch crates/core/src/lib.rs; cargo test -p
  shuyi-cli --no-run -j 8`, the sum of this build's linkers' commit
  sampled from their process tree: **bfd 813 MB** (largest link 502 MB, 4
  links) against **lld 63 MB** (largest 32 MB, 4 links). The sampler polls
  every process, a few times a second, so both peaks are lower bounds.
- `cargo nextest run --workspace`: 9,481 of 9,484 pass with lld, the
  `shuyi-cli` crash tests that read DWARF among them. The three failures
  were this branch's own (the template plans' golden after the template's
  `export.yml` changed, and two rustdoc lines that named a ticket), fixed
  in the next commit; `cargo test --doc --workspace` passes. A first run at
  the default 24 jobs ran the machine out of memory in rustc (not a link),
  so the run is at 8.
- `cargo build -v --bin shuyi` shows both link-args; the program's PE
  header says linker 14.0 (lld), against 2.47 (bfd) for `main`'s.
- `cargo shuyi export windows --release` of Hello, Grid with cargo
  verbose: the link-args beside the four `--remap-path-prefix`es, and the
  packaged `hello-grid.exe` has linker version 14.

Deviations:

- **`-B` beside `-fuse-ld=lld`.** gcc finds its own `ld` without PATH, but
  `ld.lld` only on PATH, and Nick's PATH holds MSYS2's `ucrt64/bin`, not
  `mingw64/bin` (`collect2.exe: fatal error: cannot find 'ld'`).
  `-BC:/msys64/mingw64/bin/` points gcc at it, as the config's `linker`
  already names that folder. So the export keeps the config's whole list
  of flags for the target when it selects lld, not only the two the ticket
  named, and the doctor checks `ld.lld.exe` at that place, not on PATH.
- **CI's `RUSTFLAGS` unchanged.** No workflow job builds for windows-gnu
  with cargo directly: the test job's Windows leg is MSVC, and the one
  windows-gnu job, the `windows` export, builds through `shuyi export
  --release`, whose `CARGO_ENCODED_RUSTFLAGS` hides `RUSTFLAGS` anyway and
  now carries the config's lld flags. Adding the link-arg to `export.yml`'s
  `RUSTFLAGS` would also make every game's release use lld through the
  template's copy, which **Out** leaves to the games. `check-lld` holds a
  job that does build with cargo for the target.
- **The template's `export.yml` changed** (its pacman line), as CI keeps it
  byte-equal to the engine's; a game's Windows runner installs lld it
  doesn't use yet. `crates/cli/src/template/plans.golden` re-blessed.
- **`check-lld` runs locally only when its files change**, as the crew
  pin's gate does; CI's tickets job runs it on every PR.
- **The doctor and the export read the configuration of the working
  folder (the project's) and of each folder above it**, the doctor through a
  new `Probe::working_dir` (by default unknown) and the git root's too:
  each folder's as Cargo picks it, the legacy `.cargo/config` over
  `.cargo/config.toml` (`paths::CONFIG_NAMES`), and `$CARGO_HOME`'s, the
  farthest, as Cargo does (a relative one from the project's root).
- **Nick's setup was done by this session**: `pacman -S --needed
  mingw-w64-x86_64-lld` (after removing a stale `db.lck` of 2026-12-02,
  with no pacman running).
- The Playdate Simulator's build (`x86_64-pc-windows-gnu` too) passes no
  lld flags: its exporter always set `CARGO_ENCODED_RUSTFLAGS`, so it never
  got the config's flags, and it links as before. No ticket: nothing
  changes for it, and lld there is untested.
- CI's criterion: the export job's cargo isn't verbose, so its log can't
  show the flag; the local release export above shows the same path.

- **Size:** 1,333 counted lines after seventeen rounds of review fixes (the
  ticket wasn't estimated). It would split cleanly at the guard:
  `cargo xtask check-lld` (`crates/xtask/src/lld.rs`, its gate and usage)
  apart from the config, export and doctor change. Not split: the guard
  checks what the change sets, and both are finished and tested.

Notes for Nick:

- Every worktree rebuilds all its units once on its next build after this
  merges (`rustflags` are in each unit's fingerprint). Build in the main
  checkout first, so the worktrees seeded from it (2078, 3982) carry
  lld-linked units.
- A machine without lld fails to link the engine on windows-gnu with
  `cannot find 'ld'`; `shuyi doctor` names the missing piece and `shuyi
  setup --yes` installs it.

Coordinated: 3513 (#960 adds a `reference` field to each gate and a
generated table: whichever lands second gives the `lld` gate
`.reference("code.md")` and runs `cargo xtask check-context --write`)
Coordinated: 3945 (#954 moves AGENTS.md's MSYS2 setup to the run-gates
skill's `reference/setup.md`: whichever lands second puts the lld package
there)
Coordinated: 3783, 3792 (the template plans' golden: the second to land
re-blesses it, never by hand)
Coordinated: 3917, 3948, 3951, 3978, 3982 (separate hunks of
`crates/xtask/src/main.rs`, `usage.txt`, `ci.yml` and `AGENTS.md`: the
second to land keeps both)
Coordinated: 3940 (#972 rewrites gates::run's changed-paths block and adds `mod pr_base;`: separate hunks of `gates.rs` and `main.rs`, the second to land keeps both)
Coordinated: 3799, 3975 (`crates/cli/src/template/plans.golden`: the second to land re-blesses it; 3975 adds `Probe::files` beside this PR's `working_dir` and `linker_chosen`, kept in every impl)
Coordinated: 2525 (separate hunks of `main.rs` and `AGENTS.md`; its new `agent-eval.yml` meets `check-lld` if it ever installs MSYS2's gcc)
Coordinated: 3502 (`.claude/skills/run-gates/SKILL.md` is at 7,993 of check-context's 8,000 bytes after this PR's `lld` row: whichever lands second moves detail to a reference file for its own row; separate hunks of `gates.rs` and `ci.yml`)
Coordinated: 3364 (#985's "sound budget" gate and its tickets-job step sit beside this PR's `lld` gate and step: separate hunks of `gates.rs` and `ci.yml`, the second to land keeps both; the run-gates SKILL.md cap as agreed with 3502)
Coordinated: 4002, 2339 (`crates/cli/src/template/plans.golden`, with #987 and #991: the second to land re-blesses it)
Coordinated: 4006, 4007 (each adds an optional check to `crates/cli/src/contract/doctor.rs` apart from this PR's `lld` check; any new `Probe` method goes in every impl; 4007's gate row meets the run-gates SKILL.md cap as agreed with 3502; its Blender workflow meets `check-lld` only if it installs MSYS2's gcc)

Breaking: shuyi-cli: `export::paths::remapped_flags`, `export::paths::remapped_flags_here`: take a configuration's lld flags (`&[String]`) before the remaps; pass `&[]` for the old flags

```migration
since: 0.1.0
what: The release build's remapped Rust flags take a configuration's lld flags before the remaps.
old: remapped_flags_here(&[(PathBuf, String)])
new: remapped_flags_here(&[String], &[(PathBuf, String)])
before: |
  let flags = paths::remapped_flags_here(&remaps);
after: |
  let flags = paths::remapped_flags_here(&[], &remaps);
find: ["remapped_flags_here(&remaps)"]
```

Breaking: shuyi-cli: `export::live_link::encoded_flags`: takes a configuration's lld flags (`&[String]`) between the machine's flags and the exporter's; pass `&[]` for the old flags

```migration
since: 0.1.0
what: The flags a release build's resolution hands Cargo take a configuration's lld flags before the exporter's.
old: encoded_flags(bool, &[&str])
new: encoded_flags(bool, &[String], &[&str])
before: |
  let flags = live_link::encoded_flags(release, &[]);
after: |
  let flags = live_link::encoded_flags(release, &[], &[]);
find: ["encoded_flags(release, &[])"]
```

Searched the game for the items (`gh search code --repo
ibasho-corp/visions-of-shuyi remapped_flags`, `encoded_flags` and
`fuse-ld`): no hits.

Behaviour: shuyi-cli: `shuyi doctor` on a windows-gnu host checks `lld` when the project's `.cargo/config.toml` selects `-fuse-ld=lld`, and its `msys2-gcc` install line installs `mingw-w64-x86_64-lld` too
Behaviour: shuyi-cli: a release `shuyi export` for `x86_64-pc-windows-gnu` keeps the `rustflags` of a `.cargo/config.toml` whose table for that target selects lld, in its build, its check of debug and edition features and its notices

Book: none, the new items are `shuyi-cli`'s export internals, and the book's quick start is for games, which don't select lld yet (3985 changes its pacman line)
Desktop: none, a game from the template selects no lld, so its desktop export builds as before; 3985, which has games select it, documents it with the setup
Playdate: none, its exporter only passes the new empty lld argument; it builds as before
Skills: none, no schema, template file a game edits, format or problem code changed; `shuyi-new-game`'s pacman line changes with 3985

Follow-ups: 3985

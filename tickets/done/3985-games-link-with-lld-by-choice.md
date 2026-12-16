---
id: "3985"
title: "A new game's windows-gnu builds link with lld, and `shuyi doctor` installs it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: done
blocked_by: ["3980"]
nick_input: none
completed: 2026-12-15
---

# 3985 — A new game's windows-gnu builds link with lld

## Context

**From 3980 (done):** the engine's own `.cargo/config.toml` links
`x86_64-pc-windows-gnu` with LLVM's lld:

```toml
rustflags = ["-C", "link-arg=-fuse-ld=lld", "-C", "link-arg=-BC:/msys64/mingw64/bin/"]

[env]
WINAPI_NO_BUNDLED_LIBRARIES = "1"
```

A link there holds about a tenth of GNU ld's memory and is 2–4 times
faster (3980's notes give the measured numbers). `-B` lets gcc find
`ld.lld.exe` in MSYS2's mingw64 folder when that folder isn't on PATH,
and the `[env]` line has winapi link the system's import libraries,
whose bundled ones lld refuses.

3980 left the games out: the template's `.cargo/config.toml`
(`templates/shuyi-default/base/.cargo/config.toml`) and the book's
tutorial steps (`site/tutorial/*/.cargo/config.toml`) still link with
gcc's default GNU ld, because a game whose machine lacks lld would fail
to link. What 3980 built makes the switch safe for them:

- `shuyi doctor` already reports an `lld` problem, with its pacman line,
  when the project's `.cargo/config.toml` selects lld and
  `C:/msys64/mingw64/bin/ld.lld.exe` is missing
  (`crates/cli/src/contract/doctor.rs`, `selects_lld` and `lld_check`),
  and `shuyi setup` runs that line.
- The `msys2-gcc` install line already installs `mingw-w64-x86_64-lld`
  with gcc (`crates/cli/src/contract/doctor/install.rs`).
- A release `shuyi export` keeps a configuration's lld flags
  (`crates/cli/src/export/paths.rs`, `lld_flags`), and the template's
  `export.yml` installs lld on the Windows runner.

## Nick input

None.

## Scope

**In:**
- The template's `.cargo/config.toml`: the same `rustflags` and `[env]`
  as the engine's, with a comment that says why and that `shuyi doctor`
  checks lld.
- Each `site/tutorial/NN-*/.cargo/config.toml` the same, through the
  tutorial steps' source (`cargo xtask tutorial-steps --record`, as the
  `run-gates` skill's tutorial reference says), so the steps' check
  passes.
- The book's quick start (`site/content/learn/book/quick-start.md`) and
  the `shuyi-new-game` skill (`skills/shuyi-new-game/SKILL.md`): the
  pacman line names `mingw-w64-x86_64-lld`.
- `docs/targets/desktop.md`: a Windows export links with lld when the
  game's configuration selects it, and keeps those flags in a release
  (**From 3980 (done):** its notes leave this page to this ticket).
- A test that a new game from the template selects lld
  (`paths::lld_flags_of` over the template's config), beside 3980's
  `a_config_without_lld_adds_nothing`, which then changes to read
  another config without lld.

**Out (do not do):**
- The game's repository: it adopts lld in its own ticket at a pin bump.
- MSVC and Linux targets.

## Implementation steps

1. The template's config, and 3980's test that reads it.
2. The tutorial steps' configs, re-recorded.
3. The quick start and the skill's pacman line.
4. Locally: a new game from the template (`shuyi new`) builds and runs
   on windows-gnu, and `shuyi doctor` there reports `lld` ok; with
   `ld.lld.exe` renamed away it reports the problem.

## Acceptance criteria

- [x] A new game's `cargo build -v` shows `-fuse-ld=lld` on its link
      line, and the program runs.
- [x] `shuyi doctor` in a new game checks `lld`.
- [x] The tutorial steps' check passes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the template's config selects lld.
- Integration: a new game builds with lld (step 4).

## Completion notes

- The template's `.cargo/config.toml` selects lld for
  `x86_64-pc-windows-gnu` (the engine's `rustflags` and `[env]`
  `WINAPI_NO_BUNDLED_LIBRARIES`), with a comment that says why, that
  `cargo shuyi doctor` checks lld, that `shuyi export` keeps the flags,
  and how to go back to GNU ld.
- The ten tutorial steps carry the same: `site/tutorial/01-new` edited,
  `cargo xtask tutorial-steps --write` carried it on, and `--check`
  passes (no patch changed: the later steps' patches don't touch the
  file).
- Tests: `paths::a_new_game_from_the_template_selects_lld` reads the
  template's config; `a_config_without_lld_adds_nothing` now reads an
  inline gcc-only config, as the template's was. `doctor`'s
  `a_new_game_from_the_template_is_checked_for_lld` runs the lld check
  over the template's config, with and without `ld.lld.exe`.
- The quick start and `shuyi-new-game`'s pacman lines install
  `mingw-w64-x86_64-lld`; `docs/targets/desktop.md` says a Windows
  export links with lld when the game's configuration selects it, and
  keeps those flags in a release.
- Step 4, by hand on 2026-12-15 (Windows 11, GNU host, branch
  `t3985-games-link-lld` before its first commit, based on `main` at
  340df7649): `shuyi new <scratch>/lldgame --template grid --no-input
  --no-examples --engine-path <this worktree>`, then `cargo build -v`
  (3 min 33 s): the program's rustc line ends `-C
  link-arg=-fuse-ld=lld -C 'link-arg=-BC:/msys64/mingw64/bin/'`, and
  `lldgame.exe` opened its window and was still running 6 s later.
  `shuyi doctor` there: `ok lld: C:/msys64/mingw64/bin/ld.lld.exe: LLD
  22.1.8`.
- Deviation: step 4's missing-lld half (renaming `ld.lld.exe` away) was
  not done by hand: other sessions on this machine link with that
  file, and renaming it would break their builds. The doctor test above
  covers it on the template's own config through the probe (the
  problem, with the pacman line that installs lld).

Book: `site/content/learn/book/quick-start.md`'s Windows lines name lld and its pacman package
Skills: `skills/shuyi-new-game/SKILL.md`'s pacman line installs `mingw-w64-x86_64-lld`
Behaviour: shuyi-cli: a game made with `shuyi new` links `x86_64-pc-windows-gnu` with MSYS2's lld, and `shuyi doctor` there checks `ld.lld.exe` (a game made before keeps its own `.cargo/config.toml`)
Game: nothing to adopt, the template reaches only new games; the game adopts lld in its own ticket at a pin bump (this ticket's Out)
Follow-ups: none

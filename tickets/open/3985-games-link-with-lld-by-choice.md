---
id: "3985"
title: "A new game's windows-gnu builds link with lld, and `shuyi doctor` installs it"
type: infra
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.1-sol
effort: medium
status: todo
blocked_by: ["3980"]
nick_input: none
completed:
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

- [ ] A new game's `cargo build -v` shows `-fuse-ld=lld` on its link
      line, and the program runs.
- [ ] `shuyi doctor` in a new game checks `lld`.
- [ ] The tutorial steps' check passes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the template's config selects lld.
- Integration: a new game builds with lld (step 4).

## Completion notes

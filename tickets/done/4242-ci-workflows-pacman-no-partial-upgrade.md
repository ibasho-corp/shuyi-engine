---
id: "4242"
title: "The export workflows install MSYS2's packages without a partial upgrade"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4242 — The export workflows install MSYS2's packages without a partial upgrade

## Context

3591 made every `pacman` that `shuyi setup --yes` runs refresh and
upgrade with its install (`-Syu --needed --noconfirm`): installing
against freshly refreshed lists without upgrading what is installed
(`-Sy`) is a partial upgrade, which neither Arch's nor MSYS2's pacman
supports. Its guard, `no_pacman_command_is_a_partial_upgrade`
(`crates/cli/src/contract/doctor/install.rs`), covers only the commands
`doctor` gives.

Two workflows still run `-Sy` on Windows runners, in the step *Set up
the Windows GNU target*:

- the engine's `.github/workflows/export.yml`;
- the template's `templates/shuyi-default/base/.github/workflows/export.yml`,
  which every new game gets.

`crates/xtask/src/lld.rs` reads that line (its tests hold the `-Sy`
form). A runner image's MSYS2 is a snapshot, so a refreshed list can
name a package built against libraries newer than the image's, and the
install breaks.

## Nick input

None.

## Scope

**In:**
- Both workflows' line becomes `pacman.exe -Syu --needed --noconfirm
  <packages>`, after `-Syu --noconfirm` twice, as 3591's setup step
  does. CI needs both: a runner image's MSYS2 is weeks old, so an update
  of MSYS2's own core is likely, and such a run updates only the core,
  then stops every MSYS2 process, itself included, before any package
  is installed. The first run's status is not read for that reason
  (Actions' bash stops a step at the first failed line, where setup's
  PowerShell doesn't); the second and third runs' are.
- `crates/xtask/src/lld.rs` and its tests read the new line.
- A guard over the class: a check (an xtask test over every tracked
  workflow, script and template file) that fails any `pacman` `-S` run
  without `y` and `u`, so a new workflow can't bring `-Sy` back.
  Help texts written for a person (`pacman -S mingw-w64-…` in
  `crates/cli/src/export/`, `skills/`, `docs/targets/`) install no
  refreshed list and stay as they are; the guard names how it tells them
  apart.

**Out (do not do):**
- `shuyi setup`'s own commands (3591 did them).

**Estimated size:** about 150 lines (code 40, tests 90, docs 20).

## Implementation steps

1. Change both workflows' line; bless the template's plans golden
   (`SHUYI_BLESS=1 cargo test -p shuyi-cli --lib
   template::tests::the_engine_templates_plans_are_golden`).
2. Follow in `crates/xtask/src/lld.rs`.
3. The guard.

## Acceptance criteria

- [x] No tracked workflow or template workflow runs `pacman -Sy` without
      `u`, and the guard fails one that does.
- [x] CI's Windows export job passes with the new line.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (xtask): the guard on a workflow with `-Sy`, `-S` and `-Syu`.

## Completion notes

What was done:
- Both export workflows' step *Set up the Windows GNU target* runs
  `pacman.exe -Syu --noconfirm` twice, then `-Syu --needed --noconfirm
  mingw-w64-x86_64-gcc mingw-w64-x86_64-lld`. The first run's status is
  not read (an update of MSYS2's core stops the run); the step's comment
  says why. The template's plans golden is blessed.
- `crates/xtask/src/lld.rs`: its test's workflow holds the new line. The
  check itself reads any `pacman` line naming the packages, so its code
  is unchanged.
- The guard, `crates/xtask/src/pacman.rs` (built for tests only):
  `syncs` finds each `pacman` run whose operation is `-S` or `--sync`,
  one per command of a line (`;`, `&&`, `||`, a pipe; a continued line
  is one), and says whether its flags refresh and upgrade too.
- How the guard tells a help text apart: by the file. It reads the
  tracked files that run their text (`.yml`, `.yaml`, `.sh`, `.bash`,
  `.ps1`, `.cmd`, `.bat`, `Dockerfile*`), the templates' included, and
  skips their `#` comment lines. Rust, Markdown and TOML are not read,
  so the help texts in `crates/cli/src/export/`, `skills/`,
  `docs/targets/`, the book and `.cargo/config.toml` stay as they are.

Deviations:
- The guard also fails a bare `-S` in a file it reads (the ticket's test
  list has it): on a snapshot image it installs from the image's own
  lists, whose packages the mirrors may no longer hold.
- The first `-Syu`'s status is not read. A real failure of it (the
  network) fails the second run, whose status is.

Guard: `no_tracked_file_that_runs_commands_is_a_partial_upgrade`
(`crates/xtask/src/pacman.rs`) reads every tracked workflow, action,
script and Dockerfile, the templates' too, and fails a `pacman` sync
without `y` and `u`; it also counts the runs it found in the four files
known to have one, so it can't pass by reading nothing.

The game's `demo.yml`, `release.yml` and `story-kit.yml` hold the same
`-Sy` line (`gh search code --repo ibasho-corp/visions-of-shuyi
'pacman.exe -Sy'`). No ticket: they are the game's files, changed in the
game's repository, and nothing here waits on them; Nick is told in the
PR.

No break: no public API, format or golden value of a crate changes. A
game made before this keeps its own copy of `export.yml` as it is.

Book: none, the book names no step of the export workflow; its quick
start's `pacman -S` line is help for a person's own MSYS2.
Skills: none, no skill names the workflow's install step; `shuyi-new-game`'s
`pacman -S` line is help for a person's own MSYS2.

Coordinated: 2843, 4239 and 4240 told of the files; no overlap answered.

Follow-ups: none

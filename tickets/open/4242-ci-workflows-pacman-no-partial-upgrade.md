---
id: "4242"
title: "The export workflows install MSYS2's packages without a partial upgrade"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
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
  <packages>` (MSYS2's core update may need the `-Syu` run twice, as
  3591's setup step does; the work decides whether CI needs it and says
  why).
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

- [ ] No tracked workflow or template workflow runs `pacman -Sy` without
      `u`, and the guard fails one that does.
- [ ] CI's Windows export job passes with the new line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (xtask): the guard on a workflow with `-Sy`, `-S` and `-Syu`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

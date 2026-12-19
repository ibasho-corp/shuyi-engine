---
id: "4238"
title: "Rule 9 follows the scripts CI runs through a workflow input or a script's own folder"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4238 — Rule 9 follows the scripts CI runs through a workflow input or a script's own folder

**Estimated size:** about 250 counted lines (the follower, its fixtures).

## Context

`cargo xtask check-workflows` rule 9 (`crates/xtask/src/workflows/downloads.rs`,
tickets 4232, 4233, 4235) reads the scripts a workflow runs by path
(`scripts_run`), but skips a path in any variable other than
`$GITHUB_WORKSPACE`. CI runs scripts it therefore never reads:

- `ci.yml`'s `export-*` jobs pass `check: tools/export-check/ci.sh` to
  `export.yml`, which runs `bash "$CHECK" …`;
- `tools/export-check/ci.sh` runs `bash "$here/recipient.sh"` and
  `bash "$here/identity.sh"`, `$here` its own folder.

4235 found `identity.sh` and `recipient.sh` downloading with `apt-get` in
SteamRT's sniper and fixed them by hand (under `scripts/retry.sh`); no
check holds them.

## Nick input

None.

## Scope

**In:**
- `scripts_run` follows a reusable workflow's input that names a script
  (a `with:` value ending `.sh` passed to `uses: ./.github/workflows/<x>.yml`
  whose `run:` runs `bash "$<INPUT>"`, through the step's `env:`), and a
  path under a script's own folder (`$here/`, `$(dirname "$0")/`, with the
  usual `here=$(cd "$(dirname "$0")" && pwd)`).
- A fixture for each, and the repository test lists
  `tools/export-check/identity.sh` among the scripts read.

**Out (do not do):**
- Any path in another variable.
- New download forms (4235's are kept).

## Implementation steps

1. Extend `scripts_run`'s queue with the two forms.
2. Fixtures, and `the_scripts_ci_downloads_with_are_read` names the
   export check's scripts.

## Acceptance criteria

- [x] `check-workflows` reads `tools/export-check/ci.sh`, `identity.sh`
      and `recipient.sh`, and fails a download without its form there.
- [x] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: a workflow input that names a script, and a `$here/` script, each
  followed, with and without a download's form.

## Open questions

- Q1 [technical] Is `${BASH_SOURCE[0]}` the script's own path as `$0` is? | default: yes, followed too | settled by agent: crates/xtask/src/workflows/downloads.rs (`OWN_PATHS`), as the `site/*.sh` scripts set `site_dir` that way

## Completion notes

- `scripts_run` (`crates/xtask/src/workflows/downloads.rs`) now also
  follows a reusable workflow's input that names a script (`input_scripts`,
  `script_inputs`: a `with:` value ending `.sh`, passed to `uses:
  ./.github/workflows/<x>.yml`, whose step takes the input into `env:` and
  runs `bash "$<VAR>"`), and a path under a script's own folder
  (`$(dirname "$0")/`, or `$here/` after `here=$(cd "$(dirname "$0")" &&
  pwd)` or `here=$(dirname "$0")`). A script reached through an input is
  reported as run by `<caller> (input `<name>` of <callee>)`.
- `check-workflows` now reads `tools/export-check/ci.sh`, `check.sh`,
  `identity.sh` and `recipient.sh`; all pass. Appending an `apt-get
  install` without `-o Acquire::Retries=20` to `identity.sh` made it fail
  (checked by hand, then reverted).
- Docs: the module doc and `run-gates`' `reference/tickets.md` line for
  `check-workflows`.
- Guard: `a_script_a_reusable_workflow_runs_from_its_input_is_read`,
  `a_script_under_a_scripts_own_folder_is_read`, and
  `the_scripts_ci_downloads_with_are_read`, which now names the export
  check's three scripts, fail when the follower stops reading them.
- No break: xtask only.
- Coordinated: no overlap; told 4236 (`local_8e88937a-…`) and 4049
  (`local_6a3d4c1e-…`).

Follow-ups: none

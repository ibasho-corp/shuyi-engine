---
id: "4238"
title: "Rule 9 follows the scripts CI runs through a workflow input or a script's own folder"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] `check-workflows` reads `tools/export-check/ci.sh`, `identity.sh`
      and `recipient.sh`, and fails a download without its form there.
- [ ] `gates --fast` and xtask's clippy and tests pass locally.

## Tests required

- Unit: a workflow input that names a script, and a `$here/` script, each
  followed, with and without a download's form.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4243"
title: "CI's scripts check a download's SHA-256 the same way on every runner, macOS's included"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 4243 — CI's scripts check a download's SHA-256 the same way on every runner, macOS's included

## Context

Every `test (macos-latest)` job fails before its tests, on `main` and on
every pull request that starts that leg (seen on #1088's run), at the
step `bash scripts/install-tool.sh cargo-nextest@0.9.152`:

```text
usage: sha256sum [-bctwz] [files ...]
```

4233 wrote `scripts/install-tool.sh`, which checks each archive with
`echo "$sha256  $archive" | sha256sum --check --strict` wherever a
`sha256sum` is on `PATH`, and with `shasum -a 256 --check` only where
none is. The macOS runner has a `sha256sum`, BSD's, which takes no long
option. `scripts/setup-zola.sh` has the same line (it runs on Linux only
today).

Why 4233's fix let it through, twice over:

- its notes say the macOS row "runs when a PR starts the macOS `test`
  leg": no path of `scripts/` was a `macos` path of the classifier
  (`scripts/ci-changes.sh`, ticket 4202), so the PR that wrote the
  script never ran it on macOS, and the break showed on `main`;
- `cargo xtask check-workflows` read the script's `curl` (rule 9), and
  nothing read its checksum tool.

The class: a checksum tool's GNU-only option in a `run:` or a script CI
runs, and a script the macOS leg runs that a pull request can change
without a macOS run.

## Nick input

None.

## Scope

**In:**
- One sourced helper, `scripts/sha256.sh`, whose `check_sha256 <file>
  <sha256>` reads the digest (`sha256sum`, else `shasum -a 256`, from
  the file on stdin) and compares the text, with no tool's check mode.
  `scripts/install-tool.sh` and `scripts/setup-zola.sh` check with it.
- `cargo xtask check-workflows` rule 10: a long option given to
  `md5sum`, `sha1sum`, `sha224sum`, `sha256sum`, `sha384sum` or
  `sha512sum` fails, in a workflow's or a composite action's `run:` and
  in every script rule 9 follows (a sourced one too). A bare `--` and
  `shasum`'s long options pass.
- The scripts the `test` job's macOS leg runs are `macos` paths of the
  classifier, held by a test.

**Out (do not do):**
- The three `sha256sum -c -` steps (`ci.yml`'s yq and actionlint,
  `.github/actions/cargo-deny`) and the template's butler check: a short
  option, on Linux runners. They stay.
- `site/static/install.sh`, the players' installer: it already reads the
  digest and compares it, and isn't CI's (`NOT_CIS`).

## Implementation steps

1. `scripts/sha256.sh` with `check_sha256`; `install-tool.sh` and
   `setup-zola.sh` source it by `$(dirname "${BASH_SOURCE[0]}")`, which
   rule 9's follower reads.
2. `crates/xtask/src/workflows/downloads.rs`: `SUM_TOOLS`,
   `sum_long_option`, called from `check_command`; `ticket_of` names
   4243 for it. Tests: the old line fails, each tool fails, the short
   forms pass, a sourced script is read.
3. `scripts/ci-changes.sh`: `scripts/install-rust.sh`,
   `scripts/install-tool.sh` and `scripts/sha256.sh` in the `macos`
   rule, with a test that reads the `test` job's steps and fails a
   script they run that the rule doesn't name.
4. `crates/xtask/tests/sha256.rs`: `check_sha256` under the system's own
   `bash`: the right digest passes, a wrong one and a missing file fail.
5. The rule's line in `.claude/skills/run-gates/reference/tickets.md`.

## Acceptance criteria

- [x] The PR's own `test (macos-latest)` job passes its
      `install-tool.sh` step.
- [ ] ~~The PR's own `test (macos-latest)` job passes its tests.~~ (not done: moved to 4245)
- [x] `cargo xtask check-workflows` fails `sha256sum --check --strict`
      in a `run:` and in a script a workflow runs or sources, and passes
      on the repository.
- [x] A pull request that changes a script the macOS `test` leg runs
      starts that leg (`the_scripts_the_macos_leg_runs_are_macos_paths`).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rule 10 over a step, each tool, the passing forms, a sourced
  script; the macOS leg's scripts against the classifier.
- Integration: `check_sha256` run by `bash`.

## Completion notes

- `scripts/sha256.sh` is the one check of a download's SHA-256 in the
  scripts CI runs; `install-tool.sh` and `setup-zola.sh` source it. It
  reads the file on stdin, so the tool prints no file name to parse.
- Rule 10 of `check-workflows` (`workflows::downloads::sum_long_option`)
  fails a long option of the six checksum tools in every `run:` and
  every script rule 9 follows.
- `scripts/install-rust.sh`, `scripts/install-tool.sh` and
  `scripts/sha256.sh` are `macos` paths of `scripts/ci-changes.sh`: this
  PR's own macOS leg ran because of it.
- Deviation: the brief's guard was rule 10 alone. The classifier's rule
  and its test were added, as rule 10 covers one option of one family
  of tools and the break reached `main` because the script's PR had no
  macOS run.
- `changes.yml`'s header (the `macos` output's paths) doesn't name the
  three scripts; the rule's comment in `scripts/ci-changes.sh` does. A
  change to `changes.yml` is a sound path, and a pull request that
  starts the sound gates gives its one macOS runner to them, so this PR
  would not have run the macOS `test` leg it fixes. 4244 writes the
  header.
- The macOS leg's `install-tool.sh` step passed on this PR (run
  50664367868, at `e1aa76c5a`), and the leg then ran its tests for the
  first time since 4233: three network tests fail there, a refused
  connect read as timed out, from 4237's `Refused` port (keys
  `test-26682bbcb72c`, `test-5d1f7bde6628`, `test-7fdd186b20f8`). They
  are another failure, hidden behind this one, and 4245 fixes them: the
  macOS leg stays red until it lands.
- No game search: nothing a game builds or ships changed (CI's scripts
  and xtask only).

Follow-ups: 4244, 4245

Guard: `cargo xtask check-workflows` rule 10 fails a long option given to `sha256sum` or its kin in any workflow, composite action or script they run; `the_scripts_the_macos_leg_runs_are_macos_paths` fails a script the macOS `test` leg runs that isn't a `macos` path of the classifier; `crates/xtask/tests/sha256.rs` runs `check_sha256` under the runner's own `bash`.

Book: none, no public API, schema or template changed.

Skills: none, the skill pack (`skills/`) names no CI script; the engine's own `run-gates` reference lists rule 10.

No break: no public API, format or golden value changed.

Coordinated: no overlap answered; told 2429 and 2431 (`[shuyi-intent]` and `[shuyi-fix] mine`, 2429's delivered, 2431's queued).

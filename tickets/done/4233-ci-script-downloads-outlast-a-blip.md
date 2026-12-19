---
id: "4233"
title: "The downloads of the scripts CI runs, and of taiki-e/install-action, outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4233 — The downloads of the scripts CI runs, and of taiki-e/install-action, outlast a runner's network blip

## Context

4232 made every downloading `curl` in a workflow's or a composite
action's `run:` retry for at least six minutes after any error (`curl
--retry 40 --retry-delay 10 --retry-all-errors`), and `cargo xtask
check-workflows` rule 9 (`crates/xtask/src/workflows/downloads.rs`)
holds it. The rule reads only the YAML. Two more paths of the same class
download in CI and aren't covered:

- **Scripts a workflow runs** (`git grep -nE '\bcurl\b' -- '*.sh'` on
  2026-12-18): `scripts/setup-zola.sh` (Zola, from github.com, through
  `.github/actions/setup-zola`), `site/fetch-changes.sh` (`--retry 3
  --retry-all-errors`: seconds, not minutes), the `curl` of
  `sh.rustup.rs` in `scripts/setup-linux.sh` and the template's copy
  (only where rustup is missing), and whatever
  `tools/web-check/install-browser.sh` fetches.
- **`taiki-e/install-action`** (ci.yml, mutants.yml, binaries.yml): its
  `main.sh` at the pinned `b5eb9569…` retries a download with `curl
  --retry 10` (no `--retry-all-errors`) inside its own loop of 10 tries
  sleeping 1 to 10 seconds: about 55 seconds against a connection that
  fails at once.

curl 8's `src/tool_operate.c` retries a failed connection with
`--retry-connrefused` only when the system says *refused*; a runner
without its network says *unreachable* too, so the form needs
`--retry-all-errors` (4232's notes).

## Nick input

None.

## Scope

**In:**
- Every downloading `curl` (and `wget`) in a script a workflow or a
  composite action runs by path (`bash scripts/x.sh`, `bash
  "$GITHUB_WORKSPACE/scripts/x.sh"`, resolved against the folder that
  holds the workflow's `.github`) carries 4232's retry form, or one
  rule 9 accepts.
- Rule 9 follows those paths and checks the scripts' commands as it
  checks a `run:`, with failing fixtures.
- `taiki-e/install-action`'s tools: either installed another way whose
  downloads rule 9 or rule 7 sees (a pinned release by `curl` with the
  form, checked by SHA-256, as `.github/actions/cargo-deny` does; or
  `cargo install --locked`, under `CARGO_NET_RETRY`), or the action
  kept with its retry measured and written down as enough. Choose after
  reading the pinned `main.sh`.

**Out (do not do):**
- The toolchain's install by rustup (4231).
- `site/static/install.sh` and `.ps1`: the players' installer, not CI's.
- Retrying a whole step or job.

## Implementation steps

1. List each script a workflow or a composite action runs by path, the
   engine's and the template's.
2. Give each download the retry form.
3. Extend `crates/xtask/src/workflows/downloads.rs` to read them, with
   fixtures.
4. Settle `taiki-e/install-action` as the Scope says.

## Acceptance criteria

- [x] Every downloading `curl` in a script CI runs retries for at least
      six minutes after any error.
- [x] Guard: `check-workflows` fails a script a workflow runs whose
      `curl` downloads without it, and passes on the repository.
- [x] `taiki-e/install-action`'s downloads outlast a blip of a few
      minutes, or are replaced.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rule 9 over a script a fixture workflow runs, and over the
  repository.

## Completion notes

What was done:

- **The scripts' downloads.** `scripts/setup-zola.sh` (Zola), the
  `sh.rustup.rs` download of `scripts/setup-linux.sh` and of the
  template's copy, and `site/fetch-changes.sh` (from `--retry 3`) carry
  4232's form, `--retry 40 --retry-delay 10 --retry-all-errors`. No other
  script CI runs by path downloads with `curl` or `wget`
  (`scripts/install-redirect-test.sh` reaches `localhost` only).
- **Rule 9 follows the scripts** (`workflows/downloads.rs`,
  `check_scripts` and `scripts_run`): `bash`, `sh`, `source` or `.`
  before a `.sh` path, or the path as the command, relative or under
  `$GITHUB_WORKSPACE`, resolved against the folder that holds the
  runner's `.github` (so the template's workflows read
  `templates/shuyi-default/base/scripts/…`), then the scripts those
  scripts run. Each failure names the script and what runs it.
- **`taiki-e/install-action` is replaced.** Its `main.sh` at
  `b5eb9569…` (v2.90.14) wraps `curl --proto '=https' --tlsv1.2 -fsSL
  --retry 10` (no `--retry-all-errors`) in a `retry` loop of 11 tries
  sleeping 1 to 10 seconds: 55 seconds of waits, against a connection
  that fails at once (curl's `--retry` alone retries only timeouts and
  transient HTTP codes). Not enough, so the 14 steps in `ci.yml`,
  `mutants.yml` and `binaries.yml` now run `bash scripts/install-tool.sh
  <tool>@<version>`: each tool's release archive by `curl` with the form,
  checked against its SHA-256, into cargo's bin folder, as
  `.github/actions/cargo-deny` installs cargo-deny. Rule 9 reads the
  script's `curl` and fails a `uses:` of `taiki-e/install-action`.

Deviations:

- The tools install-action took at its manifest's latest are pinned at
  the versions that manifest named at v2.90.14: cargo-machete 0.10.1,
  cargo-llvm-cov 0.9.3, typos 1.53.0, cargo-mutants 27.1.0,
  cargo-binstall 1.29.0. The SHA-256s are those of install-action's
  `manifests/<tool>.json` at the pinned commit (read with `gh api`), the
  URLs the same. Only nextest has Windows and macOS rows (CI's `test`
  job); the rest run on Linux x86_64 only.
- `site/static/install.sh`, which `binaries.yml` runs to test it, is the
  players' installer (the ticket's **Out**): rule 9 skips it by name
  (`NOT_CIS`).
- `tools/web-check/install-browser.sh` downloads by `apt-get` and
  `playwright install`, not by `curl`: outside the ticket's scope (curl
  and wget). Written as 4235 with the class's other members (apt-get in
  `setup-linux.sh` and the workflows, `pip install`).
- The tests that held the pinned versions to `tool:` lines now read the
  `install-tool.sh` lines (`flaky/tests.rs`'s nextest, `api/tests.rs`'s
  semver-checks), and the sound give-up chain's quote of `mutants.yml`
  (`tools/sound-parity/footprint.ron`) follows the new line.
- Open tickets 2028, 3922 and 4204 named install-action: their steps now
  say what holds.
- `install-tool.sh`'s downloads were not run locally (no download on
  Nick's machine for it): CI's jobs on this PR run it on Linux and
  Windows; the macOS row runs when a PR starts the macOS `test` leg.

Follow-ups: 4235, 4237 (a race in two `shuyi-cli` link tests that CI's
`coverage` job hit on this PR, not caused by it)

Guard: `cargo xtask check-workflows` rule 9 (`workflows::downloads`)
reads every script a workflow or composite action runs by path, and the
scripts they run, and fails a downloading `curl` without the form, a
`wget`, and `taiki-e/install-action`;
`the_scripts_ci_downloads_with_are_read` fails if the follower stops
finding the five downloading scripts.

Book: none, no public API, schema or template format changed.

Skills: none, the skill pack (`skills/`) names no CI download; the
engine's own `run-gates` reference lists rule 9's new reach.

Behaviour: templates: a new game's `scripts/setup-linux.sh` retries the
`sh.rustup.rs` download for 400 seconds after any error.

Coordinated: no overlap answered; told 4118, 4119, 4120, 4227, 4010,
4121 and 4228 (`[shuyi-intent]`, delivered, 4118's queued).

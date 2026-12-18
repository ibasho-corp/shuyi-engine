---
id: "4233"
title: "The downloads of the scripts CI runs, and of taiki-e/install-action, outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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

- [ ] Every downloading `curl` in a script CI runs retries for at least
      six minutes after any error.
- [ ] Guard: `check-workflows` fails a script a workflow runs whose
      `curl` downloads without it, and passes on the repository.
- [ ] `taiki-e/install-action`'s downloads outlast a blip of a few
      minutes, or are replaced.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: rule 9 over a script a fixture workflow runs, and over the
  repository.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

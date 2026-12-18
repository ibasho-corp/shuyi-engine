---
id: "4231"
title: "CI's install of the pinned Rust outlasts a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4231 — CI's install of the pinned Rust outlasts a runner's network blip

## Context

4226 set `CARGO_NET_RETRY` and `RUSTUP_MAX_RETRIES` at the top `env:` of
every workflow that runs cargo or rustup, and `cargo xtask
check-workflows` (rule 6, `crates/xtask/src/workflows/retries.rs`) holds
it. That covers cargo's downloads. It doesn't cover rustup's first
download of a toolchain, which failed in PR run 49488286388
(2026-12-15, `sound-parity / sound-macos (macos-15-intel)`): "could not
download file from
'https://static.rust-lang.org/dist/channel-rust-1.100.0.toml.sha256'".

Read in rustup 1.29.1's source (tag `1.29.1`, as 4226 did):

- `src/dist/manifestation.rs`: `RUSTUP_MAX_RETRIES` (default 3) retries
  a **component's** download only, with `FixedInterval::from_millis(0)`:
  no wait between tries, so a blip of a minute uses them all at once.
- `src/dist/download.rs`, `download_hash` and `dl_v2_manifest`: the
  channel's manifest and its `.sha256` are fetched once, with no retry
  and no setting for one. `RUSTUP_DOWNLOAD_TIMEOUT` (default 180 s,
  `src/download/mod.rs`) bounds a connection, not a name that doesn't
  resolve.

So no environment variable makes rustup ride out a blip: something of
ours retries the install. A job's first `rustup show` (or the first
`cargo` through rustup's proxy, which installs the channel of
`rust-toolchain.toml`) is where it happens today.

`tools/flaky.ron` lists the log line in that job, naming this ticket.

## Nick input

None.

## Scope

**In:**
- One command that installs the pinned toolchain (`rustup toolchain
  install`, which reads `rust-toolchain.toml` with no argument on rustup
  1.28 and later) and retries it on failure, waiting longer each time,
  for at least six minutes in all. The engine's in `scripts/` (bash, run
  as `bash scripts/<name>.sh` so it runs on the Windows runners too); the
  template's in its own files, as games don't have the engine's
  `scripts/`.
- Every job of `.github/workflows/` and of
  `templates/shuyi-default/**/.github/workflows/` that runs cargo or
  rustup runs it before its first such step (most jobs: in place of
  their first `rustup show`).
- `check-workflows` fails a job whose first step that runs cargo or
  rustup (as rule 6 finds them) isn't that command, with a failing
  fixture.
- Remove the entry naming 4231 from `tools/flaky.ron`.

**Out (do not do):**
- Retrying a whole step or job (the ledger's one re-run stays as 2064
  made it). Retrying the one install command is not that.
- A mirror, or a toolchain baked into a runner image.
- Changing 4226's `env:` values.

## Implementation steps

1. Write the retrying install (engine and template), and a test of its
   loop that needs no network (a stub `rustup` on `PATH` that fails
   twice).
2. Put it first in each job that runs cargo or rustup.
3. Add the rule to `crates/xtask/src/workflows/retries.rs` (or a sibling
   module), with fixtures: a job that runs `cargo build` first fails, one
   that runs the install first passes.
4. Remove the `tools/flaky.ron` entry.

## Acceptance criteria

- [ ] Every job that runs cargo or rustup installs the pinned toolchain
      through the retrying command first.
- [ ] Guard: `check-workflows` fails a job without it, and passes on the
      repository.
- [ ] `tools/flaky.ron` has no entry naming 4231.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the new `check-workflows` rule, over the repository and fixtures.
- Integration: the install's retry loop against a stub `rustup`.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

---
id: "4226"
title: "CI's downloads of crates and of the pinned Rust outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4226 — CI's downloads of crates and of the pinned Rust outlast a runner's network blip

## Context

`flaky sightings` (3958) found a job failing on a runner that lost its
network for a minute or two, then passing on a plain re-run, twice in
`sound-parity / sound-macos (macos-15-intel)`, step `The output and the
backend, on this architecture`:

- PR run 49198236046 (2026-12-14): cargo couldn't reach `index.crates.io`
  for about six minutes ("Couldn't resolve host name", "transfer too
  slow"), used its three retries, and stopped: "unable to update registry
  `crates-io`", exit 101.
- PR run 49488286388 (2026-12-15): rustup couldn't reach
  `static.rust-lang.org` to sync the pinned toolchain: "could not download
  file from 'https://static.rust-lang.org/dist/channel-rust-1.100.0.toml.sha256'",
  then `rustc -vV` failed.

Neither is the step's own work. cargo's default is three retries
(`net.retry`, `CARGO_NET_RETRY`), close together; rustup's downloads have
their own (`RUSTUP_MAX_RETRIES`). No workflow sets either
(`grep -rn "CARGO_NET_RETRY\|RUSTUP_MAX_RETRIES" .github` finds none), so
any job on any runner fails on a blip longer than about a minute. The
apt half of this class was 3952's (a third-party apt source that fails).

`tools/flaky.ron` lists the two log lines in that job, naming this
ticket (3958).

## Nick input

None.

## Scope

**In:**
- Every workflow that installs Rust or fetches crates sets cargo's and
  rustup's retries (`CARGO_NET_RETRY`, `RUSTUP_MAX_RETRIES`) at its top
  `env:`, high enough to ride out several minutes (cargo's retries wait
  longer each time: read its `util/network/retry.rs` for the waits).
- A test in `crates/xtask` (beside the workflows' other checks, ADR-0130's
  one test over every workflow) that fails on a workflow that runs `cargo`
  or `rustup` and sets neither.
- Remove the two entries from `tools/flaky.ron`.

**Out (do not do):**
- Retrying a whole step or job (the ledger's one re-run stays as 2064
  made it).
- A mirror or a vendored registry.

## Implementation steps

1. Read cargo's and rustup's retry settings at the pinned Rust, and pick
   values that cover six minutes.
2. Set them in each workflow's top `env:` under `.github/workflows/` (and
   the template's workflows, `templates/shuyi-default/**/.github/workflows/`,
   when they run cargo).
3. Write the test of step 2, with a failing fixture.
4. Remove the entries from `tools/flaky.ron`.

## Acceptance criteria

- [ ] Every workflow that runs cargo or rustup sets both retries.
- [ ] Guard: the test fails on a workflow that runs cargo with neither set,
      and passes on the repository.
- [ ] `tools/flaky.ron` has no entry naming 4226.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the workflows' test, over the repository and a fixture.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.
A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done:
moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the
heading drop what it moved out.)*

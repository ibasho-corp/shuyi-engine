---
id: "4226"
title: "CI's downloads of crates outlast a runner's network blip"
type: bug
milestone: After MVP
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-18
---

# 4226 — CI's downloads of crates outlast a runner's network blip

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

## Open questions

- Q1 [fact] What do cargo's retries wait at the pinned Rust? | default: a few seconds each, growing | settled by doc: cargo 0.101.0 `src/util/network/retry.rs`: 0.5–1.5 s, 3.5 s, 6.5 s, then 10 s each; 40 retries wait at least 380 s
- Q2 [fact] Does `RUSTUP_MAX_RETRIES` retry the channel manifest's download that failed in run 49488286388? | default: yes | settled by doc: rustup 1.29.1 `src/dist/manifestation.rs` and `src/dist/download.rs`: no, it retries a component's download only, with no wait, and the manifest and its `.sha256` are fetched once; 4231
- Q3 [technical] (needs Q2) Where does the rustup half go? | default: here | settled by agent: ticket 4231 (a retried install of the toolchain), and the ledger's rustup entry names it
- Q4 [technical] Where does the test live? | default: `check-workflows`, beside its other rules | settled by agent: `crates/xtask/src/workflows/retries.rs`, rule 7

## Scope

**In:**
- Every workflow that installs Rust or fetches crates sets cargo's and
  rustup's retries (`CARGO_NET_RETRY`, `RUSTUP_MAX_RETRIES`) at its top
  `env:`, high enough to ride out several minutes (cargo's retries wait
  longer each time: read its `util/network/retry.rs` for the waits).
- A test in `crates/xtask` (beside the workflows' other checks, ADR-0130's
  one test over every workflow) that fails on a workflow that runs `cargo`
  or `rustup` and sets neither.
- Remove the cargo entry from `tools/flaky.ron`, and point the rustup
  one at 4231 (Q2, Q3).

**Out (do not do):**
- Retrying a whole step or job (the ledger's one re-run stays as 2064
  made it).
- A mirror or a vendored registry.
- A retried install of the pinned toolchain (4231): rustup has no
  setting that retries its channel manifest (Q2).

## Implementation steps

1. Read cargo's and rustup's retry settings at the pinned Rust, and pick
   values that cover six minutes.
2. Set them in each workflow's top `env:` under `.github/workflows/` (and
   the template's workflows, `templates/shuyi-default/**/.github/workflows/`,
   when they run cargo).
3. Write the test of step 2, with a failing fixture.
4. Remove the entries from `tools/flaky.ron`.

## Acceptance criteria

- [x] Every workflow that runs cargo or rustup sets both retries.
- [x] Guard: the test fails on a workflow that runs cargo with neither set,
      and passes on the repository.
- [x] `tools/flaky.ron` has no entry naming 4226.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the workflows' test, over the repository and a fixture.

## Completion notes

- Every workflow that runs cargo or rustup (24 files: 20 of
  `.github/workflows/`, the template's `ci.yml`, `engine-changes.yml`,
  `export.yml` and `release.yml`) sets `CARGO_NET_RETRY: 40` and
  `RUSTUP_MAX_RETRIES: 10` at its top `env:`. cargo's 40 retries wait
  at least 380 seconds when each try fails at once (Q1), past the six
  minutes run 49198236046 lost; its default of 3 waits about 11.
- `cargo xtask check-workflows` gains rule 7
  (`crates/xtask/src/workflows/retries.rs`): a workflow with a step whose
  `run:` has `cargo` or `rustup` as a command word, or that uses a
  `cargo`/`rustup` action (`cargo-deny-action`), fails without both at
  its top `env:`, each at least its floor. Its fixtures and
  `the_repository_own_workflows_pass` are the test.
- `tools/flaky.ron`: the crates.io entry is gone; the static.rust-lang.org
  one names 4231.
- **Deviation:** the rustup half moved to 4231, and the title drops "and
  of the pinned Rust". rustup 1.29.1 fetches the channel's manifest and
  its `.sha256` once, with no retry and no variable that adds one;
  `RUSTUP_MAX_RETRIES` retries a component's download, with no wait
  between tries (Q2). Setting it here helps a download that breaks off,
  not a blip of minutes.
- The template's workflows' comment names no engine ticket, as games get
  it; the engine's `export.yml` stays the base's byte for byte (a test
  holds it), and `crates/cli/src/template/plans.golden` is written again.
- Docs: the command's usage (`crates/xtask/src/usage.txt`) and
  `run-gates`' `reference/tickets.md` name rule 7.

Book: none, CI's workflows only; no public API, template code or format a game writes against changes.
Site: none, `pages.yml` gains two environment variables of its downloads; how the site is built, checked or published doesn't change.
Skills: none, the template's workflows gain two environment variables, which no shipped skill describes.
Behaviour: templates: a new game's CI workflows set `CARGO_NET_RETRY: 40` and `RUSTUP_MAX_RETRIES: 10`.
Guard: `cargo xtask check-workflows` rule 7 (`workflows/retries.rs`) fails any workflow, engine or template, that runs cargo or rustup without both retries at its top `env:`.
Coordinated: 3385 (#1047 removes the linux-in-house latency entry beside this PR's in tools/flaky.ron; 3385 lands first, and this PR takes its removal at its merge of main)
Coordinated: 4202 (#1043 adds `check-workflows` rule 6; this PR's rule is 7, and whichever lands second keeps both in `workflows.rs`)
Follow-ups: 4231, 4232

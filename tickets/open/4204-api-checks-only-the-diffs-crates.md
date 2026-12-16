---
id: "4204"
title: "`cargo xtask api` lists and semver-checks only the API crates in the diff's closure, and caches the base's listings"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4204 — `cargo xtask api` lists and semver-checks only the API crates in the diff's closure, and caches the base's listings

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

CI's `api` job (ADR-0038) takes 10-15 minutes and runs on every PR that
touches a crate:

- its `if:` is `github.event_name == 'pull_request' &&
  needs.changes.outputs.crates == 'true'`, and `scripts/ci-changes.sh:22`
  sets `crates=true` for any `crates/*` path, `crates/xtask` included;
- `crates/xtask/src/api.rs:121` lists every crate of `API_CRATES` and
  semver-checks each against the base, built in `BASE_TARGET_DIR`
  (`:338`), every run;
- the job runs `cargo install --locked cargo-public-api@0.52.0` each time
  (its comment says `taiki-e/install-action` doesn't carry the tool).

An xtask-only PR (about a quarter of code PRs) can't change a public API,
and a one-crate PR changes at most the crates that depend on it.

CI's caches are saved from `main` only (ADR-0207, checked by
`cargo xtask check-workflows`), so the base listings are written by
`main`'s push runs and restored by PRs.

**Either order with 4201:** if 4201 is done, `api.rs` reads the changed
crates and the reverse closure from its `crates/xtask/src/ci_closure.rs`;
if not, write `ci_closure.rs` here (changed files to crates, and the
reverse closure over all-feature edges) and 4201 reuses it.

**Either order with 3960:** if 3960 is done, its check of removed lines
runs only over the crates listed here (a crate not listed has no removed
lines); if not, 3960 does the same when it lands.

## Nick input

None.

## Scope

**In:**
- `api.rs` maps the changed files (its `changed_files` already exists)
  to crates, takes the reverse closure, and lists and semver-checks only
  the `API_CRATES` in it. The rest are reported as `unchanged (not in the
  diff's closure)`.
- A change to `tools/exhaustive.ron`, `tools/constructors.ron`,
  `Cargo.lock`, `Cargo.toml` or `rust-toolchain.toml` forces a full run.
- The base's listing JSON is restored from a cache keyed by base commit,
  crate and toolchain (`actions/cache/restore`); `main`'s push run saves
  it (`actions/cache/save` with the `main` condition ADR-0207 requires).
- `cargo-public-api` comes from `cargo-binstall` (or a cached
  `~/.cargo/bin`), not `cargo install`.
- The job's `if:` reads whether the closure meets `API_CRATES` (a new
  `api` output of `changes.yml`, computed by `cargo xtask api --needed`).

**Out (do not do):**
- Checking each release against crates.io: 2028.
- Changing what a listing or a break is.

## Implementation steps

1. `api.rs`: `fn crates_to_check(files, meta) -> Vec<&ApiCrate>` using the
   closure (4201's module or a new `ci_closure.rs`).
2. The listing loop skips the others and prints one `unchanged` line each.
3. `cargo xtask api --needed <base> <head>` prints `true` or `false`.
4. `changes.yml`: an `api` output from `--needed`.
5. `ci.yml` `api` job: `if:` reads it; restore the base listings by key;
   install the tool with `cargo binstall --no-confirm
   cargo-public-api@0.52.0`.
6. A push-to-`main` step lists every API crate and saves the cache.

## Acceptance criteria

- [ ] **Guard:** unit tests with the `Runner` fake: a `crates/xtask`-only
      diff lists no crate; a `crates/core` diff lists every API crate
      depending on `shuyi-core`; a crate reached only through a
      feature-gated edge is listed; a `tools/exhaustive.ron` change lists
      all.
- [ ] `cargo xtask check-workflows` passes (the cache is saved on `main`
      only).
- [ ] The `api` job's time on an xtask-only PR (skipped) and a one-crate
      PR, before and after, is in the completion notes, from the jobs API.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `crates_to_check` over a fixture metadata, as the guard says.
- Unit: `--needed` for the same cases.

## Completion notes

*(Filled in by the session that completes the ticket.)*

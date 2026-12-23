---
id: "4204"
title: "`cargo xtask api` lists and semver-checks only the API crates a diff can change, and reads the base's side from a cache"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4204 — `cargo xtask api` lists and semver-checks only the API crates a diff can change, and reads the base's side from a cache

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

CI's `api` job (ADR-0038) takes 10-15 minutes and runs on every PR that
touches a crate. Its step *Show the public API change* took 13.4 of the
job's 15.5 minutes at most, over three runs read on 2026-12-22. What of
that is cold dependencies isn't known.

- **It runs when nothing public can change.** Its `if:` is
  `github.event_name == 'pull_request' &&
  needs.changes.outputs.crates == 'true'`, and `scripts/ci-changes.sh:24`
  sets `crates=true` for any `crates/*` path, `crates/xtask` included. An
  xtask-only PR (about a quarter of code PRs) can't change a public API.
- **It checks every crate.** `compare_crates` (`crates/xtask/src/api.rs:778`)
  goes over the 18 crates of `API_CRATES` in turn: the head's listing, the
  base's, then `cargo semver-checks`, which builds both sides again (17
  crates, as one is a proc-macro crate).
- **It builds in three folders** (`target`, `target/api-base-target`,
  `target/api-semver`), with two toolchains: the listings on the nightly
  `NIGHTLY`, semver-checks on the pinned stable.
- **It always starts cold.** The job runs only on pull requests, and its
  rust-cache saves only on `main`, so nothing ever writes the cache it
  asks for (ADR-0207 §3 says `api` has no twin).

A change inside a function of `shuyi-core` reaches a dozen crates, so
taking only the diff's closure helps an ordinary core PR little. What helps
there: a crate whose own folder, chosen features and listing are unchanged
has nothing of its own left for semver-checks to find.

**A trap in checking fewer crates.** `exhaustive::check`
(`crates/xtask/src/api/exhaustive.rs:414`) reports each crate of
`tools/exhaustive.ron` that isn't among the crates compared as "no crate of
`API_CRATES`: take it out", and `constructors::check` calls a listed path
it doesn't see gone. Both must know which crates were skipped.

CI's caches are saved from `main` only (ADR-0207, checked by
`cargo xtask check-workflows`), so the base's side is written by `main`'s
push runs and restored by PRs. The base's commit is a poor key for it: the
indexes bot pushes a docs-only commit after many merges, which has no
entry though its crates are the ones before it.

**Either order with 3960:** if 3960 is done, its check of removed lines
runs only over the crates listed here (a crate not listed has no removed
lines); if not, 3960 does the same when it lands.

**Either order with 4721:** if 4721 is done, `API_CRATES` holds names,
and `crates_to_check` returns names; if not, it returns `&ApiCrate`, and
4721 changes it.

**Either order with 3965:** if 3965 is done, a dependency cache for this
job must pass its rules (a minute saved a run, two minutes per GB) and fit
its budget; if not, add none: `main`'s caches are already past GitHub's
10 GB, and it would be evicted. The base's saved side is text and JSON:
the notes give its size.

Amended 2026-12-22 (audit): the xtask-only skip is one line of shell that
keeps the PR's label, semver-checks runs only where something moved, and
the base's cache is keyed by content.

## Nick input

None.

## Scope

**In**, in this order:
- **No run for an xtask-only PR.** In `scripts/ci-changes.sh`'s `crates`
  block, an arm before `crates/*` leaves `crates` false for
  `crates/xtask/*` and `crates/guard/*`, but for the check's own files
  (`crates/xtask/src/api*`, `contract*` and `rustdoc_index*`, which set it).
  Only `api` and `api-label` read `crates`, and `api-label` then writes
  `api: none`, which the game's watcher reads. No new output: skipping
  `api` with `crates` still true would leave the PR with no label.
- **Only the diff's crates.** `api.rs` maps the changed files (its
  `changed_files` exists) to crates, takes the reverse closure, and lists
  only the `API_CRATES` in it. The rest are reported as `unchanged (not in
  the diff's closure)`. `exhaustive` and `constructors` leave a skipped
  crate's entries alone.
- **Semver-checks only where something moved:** a listed crate whose own
  folder changed, or whose two listings differ, or whose chosen features
  differ between head and base.
- **A full run**, both tools over every crate, for a change to the check's
  own files above, `tools/exhaustive.ron`, `tools/constructors.ron`,
  `Cargo.lock`, the root `Cargo.toml` or `rust-toolchain.toml`.
- **`cargo xtask api-text --check` still runs** whenever the job does,
  with no crate listed too: `site/data/engine-terms.toml` starts the job
  for it alone.
- **The base's side from a cache.** `main`'s push run saves, for each API
  crate, its listing and its features, and its rustdoc JSON if step 5's
  trial holds. The key is a hash of the base's git trees of the API crates'
  folders, `Cargo.lock`, the root `Cargo.toml`, `rust-toolchain.toml`,
  `NIGHTLY` and the two tools' versions. On a miss the base is built as
  today. `main` builds only when the key is new.
- An ADR (`write-adr`) that amends ADR-0038 (which crates semver-checks
  runs on) and ADR-0207 §3 (`api` has a twin now).

**Out (do not do):**
- Checking each release against crates.io (2028 does it): it reads every
  crate, so it also sees what a skipped semver run would miss.
- Changing what a listing or a break is.
- How `cargo-public-api` is installed: its step takes under 1.5 minutes,
  and CI's tools come through `scripts/install-tool.sh` with a pinned hash,
  which `cargo binstall` would go round.
- Running the listings and semver-checks at the same time, or one head
  build for both tools: they share the runner's cores, and nothing was
  measured. With the base's side cached, little is left to overlap.

**Estimated size:** about 900 lines (code 350, tests 400, workflows and
docs 150).

**Split:** past 700 lines, split off the base's cache (steps 5-6) into a
new ticket; the skip, the closure and the semver rule land first.

## Implementation steps

1. The arm in `ci-changes.sh`, and `gates.rs`'s
   `the_classifier_reads_each_output` with it.
2. `api.rs`: `fn crates_to_check(files, meta) -> Vec<&ApiCrate>` using the
   closure (a new `crates/xtask/src/ci_closure.rs`: changed files to crates,
   and the reverse closure over all-feature edges). The listing loop skips
   the others and prints one `unchanged` line each; `exhaustive::check` and
   `constructors::check` take the skipped names.
3. `needs_semver(crate, files, base, head)`, by the three reasons above.
4. Read the job's step on a core PR with steps 1-3 in, cold as it is, and
   write what each part takes.
5. The trial: does `cargo-semver-checks` 0.51.0 take a saved JSON
   (`--baseline-rustdoc`, from its docs, not run here) with this job's
   features, and does it still report a removed feature? The saved JSON has
   every feature the base chose, and today's check takes those both sides
   have, so a PR that adds or drops a chosen feature builds the base as
   today. If the trial fails, semver-checks keeps `--baseline-root` and the
   base's worktree, and only the listings are cached.
6. `ci.yml`: a job on pushes to `main` that saves the base's side
   (`actions/cache/save` under ADR-0207's condition), its row in
   `tools/ci-jobs.ron`, and `actions/cache/restore` in `api`.
7. The ADR.

## Acceptance criteria

- [ ] **Guard:** unit tests with the `Runner` fake: a diff of
      `crates/xtask/src/gates.rs` alone lists no crate; a `crates/core` diff lists every API crate
      depending on `shuyi-core`; a crate reached only through a
      feature-gated edge is listed; a `tools/exhaustive.ron` change lists
      and semver-checks all.
- [ ] **Guard:** with the fake, a change inside a function of `shuyi-core`
      semver-checks `shuyi-core` alone, and one that moves a line of
      `shuyi-ui`'s listing adds `shuyi-ui`.
- [ ] A run that skips crates reports none of their entries in
      `tools/exhaustive.ron` and `tools/constructors.ron` (a test).
- [ ] An xtask-only PR gets the label `api: none` with no `api` job, a PR
      that changes `crates/xtask/src/api.rs` runs it, and one that changes
      only `site/data/engine-terms.toml` runs `api-text --check`.
- [ ] With the base's side restored, the fake sees no listing of the base,
      and none of its worktree if the trial held. A docs-only commit on
      `main` keeps the key (a test).
- [ ] A PR that drops a crate's feature still gets its finding (a test, or
      a scratch PR named in the notes).
- [ ] `cargo xtask check-workflows` passes (the cache is saved on `main`
      only).
- [ ] The notes give, from the jobs API, the `api` job's time on a
      one-crate PR and on a core PR, before and after, with and without the
      cache, the minutes `main`'s new job takes, and the saved size.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `crates_to_check` over a fixture metadata, `needs_semver`'s three
  reasons, the key over two trees, as the guards say.
- Unit: `exhaustive` and `constructors` with a skipped crate.

## Completion notes

*(Filled in by the session that completes the ticket.)*

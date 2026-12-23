---
id: "4259"
title: CI stops downloading Shuyi Crew from crates.io in jobs that never run it
type: infra
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-22
---

# 4259 — CI stops downloading Shuyi Crew from crates.io in jobs that never run it

## Context

Nick, 2026-12-22, on `shuyi-crew`'s and `shuyi-crew-plan`'s download
counts: "if we can stop mass downloading it constantly it would prob be
good bc right now it looks malicious like we're juicing the numbers
intentionally... dont let it affect our workflows or anything".

crates.io showed about 7,900 downloads of each six days after 0.2.0, and
1,433, 1,402 and 1,075 on 2026-12-16, -19 and -20, nearly all this
repository's CI.

**Why.** The pin is a dependency of `xtask` (ADR-0232), so the engine's
`Cargo.lock` holds both crates, and cargo downloads what the lock holds
in jobs that never run Shuyi Crew. Each count below is one download of
each crate, from the runs' logs (2026-12-22):

| Run | Downloads | Jobs |
| --- | --- | --- |
| CI on `main`, 51181493119 | 14 | saving a cache: compile-times, coverage, crew, perspectives, site, skills, trails-server, tutorial, wasm; printed by cargo: bench, three exports; lint |
| CI on `main`, 51192005066 | 16 | saving a cache: coverage, crew, eval, mcp-client, render, site, tickets, two trails-server, tutorial, tutorial-tries; printed: bench, two exports, test (macOS); lint |
| CI on `main`, 51192299793 | 13 | saving a cache: coverage, crew, eval, mcp-client, render, site, tutorial, tutorial-tries; printed: bench, two exports, test (macOS); lint |
| CI on a pull request, 51185651728 | 5 | mutants' baseline (printed), api, tickets, tutorial-tries, lint |
| CI on a docs-only push, 51197832988 | 2 | xtask-tests (printed), tickets |
| Indexes on `main`, 51199492558 | 1 | refresh (printed); the workflow has no cache |
| PR body, 51186332061 | 1 | body |

Only 11 of those 52 are printed by cargo (`Downloaded shuyi-crew`). The
others are silent, and are counted from what the log shows of their
cause:

- **A job that saves a cache.** rust-cache runs `cargo metadata
  --all-features` before it saves (`src/workspace.ts` at the pinned
  v2.9.3), which downloads every crate of the lock, its output hidden.
- **`lint`** has no cache, and `cargo deny --all-features` reads every
  crate.
- **An `xtask` built with `-q`** after a missed cache.

The caches miss because `main`'s are over GitHub's 10 GB and evicted
(3965), because a job runs only on pull requests, or because every key
changes with the lock.

## Nick input

None.

## Scope

**In:**
- The pin moves to `tools/crew`, a workspace of its own with its own
  lock (ADR-0255), at the same release, 0.2.0.
- What reads the pin follows: `crew.rs`, `check-siblings`, the ticket
  lint's Crew pin PR, the `crew pin` and `deny` gates, `crew-watch`,
  `crew-status`, the docs and the `work-ticket` skill.
- `cargo deny` reads the new lock where it read the old one.

**Out (do not do):**
- Moving the pin to another release, and any change to `shuyi-crew.ron`.
- The caches' size and eviction: 3965.
- Any change to what a job checks, or to a game's workflows.

## Implementation steps

1. `tools/crew/`: the manifest, the lock with the versions the engine's
   lock held, a `lib.rs` that names the crate. Remove it from `xtask`.
2. `crew.rs`'s `MANIFEST` and `LOCK`, and the build with
   `--manifest-path`; `siblings.rs` fails an engine's lock that holds
   either package.
3. The workflows, `scripts/crew-watch.sh`, the gates.
4. The docs, the ADR, and the open tickets that name the pin's place.

## Acceptance criteria

- [x] The engine's `Cargo.lock` holds neither package, and
      `check-siblings` fails one that does (a test).
- [x] `tools/crew/Cargo.lock` holds Shuyi Crew 0.2.0 and no package at a
      version the engine's lock didn't hold.
- [x] `cargo xtask crew`, `crew --check` and `crew-pin --check` pass, and
      CI's `crew` job runs the program.
- [x] `cargo deny` passes on both locks.
- [x] With an empty cargo home, `cargo fetch` and `cargo metadata
      --all-features` at the root download neither package.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `check-siblings` on an engine's lock with the packages, without
  them, and on one that doesn't parse; the pin's own lock passes.
- The tests of `crew.rs`, the ticket lint and the gates at the new paths.

## Completion notes

The pin is `tools/crew` (ADR-0255), at 0.2.0 as before. `cargo xtask
crew` builds it there, and every reader of the pin follows two constants
in `crew.rs`.

- **Checked with an empty cargo home** (2026-12-22): `cargo fetch
  --locked` and `cargo metadata --all-features` at the root download 345
  crates and neither of Shuyi Crew's; the first downloaded 351 before,
  both of them included. A CI run's count after the change is in the PR's
  body.
- **What still downloads them:** the `crew` job when `main` holds no cache
  of its own (3965 is about the evictions), `security.yml` weekly, and a
  release's gates.
- **The gates kept:** `cargo deny` left the packages with the engine's
  lock, so the `crew` job, `security.yml`, `release.yml` and the local
  `deny` gate read the pin's lock beside it.
- `tools/crew/Cargo.lock` was made from the engine's lock, so each of its
  versions is one the engine's lock held.
- The comment at the top of `shuyi-crew.ron` still says the pin is in
  `crates/xtask/Cargo.toml`: this ticket may not change that file. No
  ticket: the next `Crew pin:` PR edits the file and corrects it.
- A clone builds the program in `tools/crew/target/` (460 MB in debug on
  Windows), which `trim-targets` doesn't reach; it goes with the worktree.
- 4214's step on `shuyi-crew` is done here, and 4214 says so. 3716, 3957,
  3961, 3970, 3973 and 4075 name the pin's new place.

Guard: `check-siblings` fails an engine's `Cargo.lock` that holds
`shuyi-crew` or `shuyi-crew-plan`
(`the_engines_lock_holds_no_package_of_shuyi_crew`), and any manifest but
`tools/crew/Cargo.toml` that names them.

No break: nothing a game reads changes.

Book: none, no public API, schema or template changed.

Skills: none, no schema, template, format or problem code changed.

Coordinated: no peers (`cargo xtask tickets peers` named none to tell).

Follow-ups: none

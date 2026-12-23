---
id: "4209"
title: "`gates --fast` runs its read-only gates concurrently and the sibling ticket listings in parallel"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4209 — `gates --fast` runs its read-only gates concurrently and the sibling ticket listings in parallel

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/xtask/src/gates.rs:370` says "Every gate, fast to slow: a run
stops at the first failure", and `run_gate` (`:1250`) spawns and waits
each step (`:1277`) one after another. The ticket lint lists the sibling
repositories' tickets with one `gh api` call per folder, in turn, for each
sibling that some `blocked_by` names (`crates/xtask/src/tickets.rs`,
`repo_ticket_ids` at `:1323`, `list_on_github` at `:1663`): four calls at
most.

The finder put the median fast-gates wall time at about 16 s, bounded by
the ticket lint when the gates overlap. Most of the p90 is the engine
lint's build, which this ticket doesn't shorten: it is worth seconds.

**A listing can be cut short, and nothing notices.** A latent bug with no
date. `list_on_github` (`tickets.rs:1663`) uses GitHub's contents API,
`repos/<r>/contents/tickets/<folder>`, which lists up to 1,000 files of a
folder (its own comment says so). `gh_listing` (`:1689`) checks only that
`gh` succeeded, and `repo_ticket_ids` then answers `RepoTickets::Known`.
When a sibling's `tickets/done/` passes 1,000 files, the ids past the cut
are missing: `check_blocked_by_exists` (`:1277`) fails a ticket that names
one with `references unknown game ticket`, and `tickets ready` never counts
it done. The pre-push hook would refuse every push made with a `gh` login
that can read the game. (Without access to the game, as `ci.yml` says of
its own token, the lint only warns.) One auditor counted 831 done tickets
in a local checkout of the game on 2026-12-22. Which names the API cuts was
not checked; today's named game ids go up to 1426 and would probably still
be listed at 1,001 files.

**Either order with 4203:** if 4203 is done, no fast gate builds with
cargo, and the build token below has nothing to hold: leave it out; if
not, the engine lint holds the token.

Narrowing `fmt` to the changed `.rs` files was considered and left out:
`rustfmt --check <files>` also formats each file's out-of-line child
modules (`skip_children` is unstable), so it saves less than it seems.

**Either order with 3594:** if 3594 is done, its quick document checks are
read-only gates of the pool like the rest; if not, 3594 puts them there.

**Either order with 3449:** if 3449 is done, the pool goes into the gates
runner where 3449 moved it (`shuyi-process`); if not, into `gates.rs`, and
3449 moves the pool with the runner.

Amended 2026-12-22 (audit): a cut listing of a sibling's tickets becomes a
warning instead of a false error, and 4203 is no longer a blocker, as the
pool works without it.

## Nick input

None.

## Scope

**In:**
- The planned fast gates run on a scoped thread pool (at most 4), each
  gate's output buffered and printed in `GATES` order; every failure is
  reported, not just the first.
- At most one gate that runs cargo builds at a time (a token the pool
  hands out).
- **A sibling's listing is whole or it is no listing.** Read it by a way
  without the 1,000-file cap, in one call per repository: the GraphQL
  query, or the git trees API, `gh api
  'repos/<r>/git/trees/HEAD:tickets?recursive=1' --jq '.truncated,
  .tree[].path'` (confirm the `HEAD:tickets` form first), split by `open/`
  and `done/`. An answer that is cut, or a contents listing of exactly
  1,000 names, is `RepoTickets::Unavailable` with its reason, a warning,
  never `Known`.
- The siblings' listings run at the same time (scoped threads, or one
  GraphQL query).

**Out (do not do):**
- The full gates' order (CI's): unchanged.
- Narrowing `fmt`.

## Implementation steps

1. `gates.rs`: mark each gate `builds: bool` (true when a step starts
   with `cargo build`, `cargo run`, `cargo test` or `cargo clippy`).
2. `run_fast`: `std::thread::scope` with a 4-slot pool and a build token;
   each gate writes to a `Vec<u8>`; print in `GATES` order as each
   finishes in turn.
3. The summary lists every failed gate.
4. `tickets.rs`: `list_on_github` and `gh_listing` on the new call, with
   its cut answer refused; then the siblings read in scoped threads and
   joined in `sibling_ticket_ids`.

## Acceptance criteria

- [ ] **Guard:** a fixture listing of 1,500 names keeps its last id; a
      truncated answer, or a contents listing of exactly 1,000 names, gives
      `RepoTickets::Unavailable` (a warning, no ticket failed), never
      `Known`.
- [ ] **Guard:** a `gates.rs` test with sleeping fake gates (4 gates of
      200 ms each, read-only): the wall time is under the sum of sleeps
      (under 500 ms), and the summary order equals `GATES` order.
- [ ] **Guard:** the existing fast-set test
      (`fast_runs_the_quick_gates_and_the_lint_only_on_rust`) still holds
      the gate set; if the token is there, a test that two `builds: true`
      gates never overlap.
- [ ] Two failing fake gates are both reported.
- [ ] The fast gates' wall time on a clean tree, before and after (median
      of 5), is in the completion notes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the sleeping gates, the build token, the double failure.
- Unit: the sibling listings joined (a fake `gh` runner returning after a
  delay), and `gh_listing` on a whole and a cut answer.

## Completion notes

*(Filled in by the session that completes the ticket.)*

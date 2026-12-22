---
id: "4209"
title: "`gates --fast` runs its read-only gates concurrently and the sibling ticket listings in parallel"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4203"]
nick_input: none
completed:
---

# 4209 — `gates --fast` runs its read-only gates concurrently and the sibling ticket listings in parallel

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

`crates/xtask/src/gates.rs:367` says "Every gate, fast to slow: a run
stops at the first failure", and `run_gate` (`:1218`) spawns and waits
each step (`:1233`) one after another. The ticket lint lists the sibling
repositories' tickets with one `gh api` call per folder, in turn
(`crates/xtask/src/tickets.rs:1654-1661`).

The finder put the median fast-gates wall time at about 16 s, bounded by
the ticket lint once the gates overlap. Most of the p90 is the engine
lint, which 4203 (the blocker) removes; after it, this ticket is worth
seconds, not a minute, which is why it waits.

Narrowing `fmt` to the changed `.rs` files was considered and left out:
`rustfmt --check <files>` also formats each file's out-of-line child
modules (`skip_children` is unstable), so it saves less than it seems.

**Either order with 3594:** if 3594 is done, its quick document checks are
read-only gates of the pool like the rest; if not, 3594 puts them there.

**Either order with 3449:** if 3449 is done, the pool goes into the gates
runner where 3449 moved it (`shuyi-process`); if not, into `gates.rs`, and
3449 moves the pool with the runner.

## Nick input

None.

## Scope

**In:**
- The planned fast gates run on a scoped thread pool (at most 4), each
  gate's output buffered and printed in `GATES` order; every failure is
  reported, not just the first.
- At most one gate that runs cargo builds at a time (a token the pool
  hands out).
- The 4 sibling ticket listings run concurrently (scoped threads), or as
  one GraphQL query.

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
4. `tickets.rs:1654-1661`: run the listings in scoped threads and join.

## Acceptance criteria

- [ ] **Guard:** a `gates.rs` test with sleeping fake gates (4 gates of
      200 ms each, read-only): the wall time is under the sum of sleeps
      (under 500 ms), and the summary order equals `GATES` order.
- [ ] **Guard:** the existing fast-set test (`gates.rs:1855`) still holds
      the gate set; a test that two `builds: true` gates never overlap.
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
  delay).

## Completion notes

*(Filled in by the session that completes the ticket.)*

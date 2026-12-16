---
id: "4211"
title: "Count and cut the engine crates' feature variants built in the engine workspace"
type: research
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4205"]
nick_input: none
completed:
---

# 4211 — Count and cut the engine crates' feature variants built in the engine workspace

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

The engine's own loop builds several copies of the same crate, each with
another feature set:

- `crates/assets/Cargo.toml:162`: a dev self-reference listing 15
  features, `fuzz` included;
- `crates/cli/Cargo.toml:145` and `:149`: self and `shuyi-assets`
  dev-dependencies adding more sets;
- the golden-only dev-dependencies (4205, the blocker, removes them)
  added a third `shuyi-assets` set.

The finder counted 8 `shuyi-core` and 7 `shuyi-assets` rlibs in one other
worktree's target folder: a sample of whatever had been run there, not a
reproducible command. Low confidence until measured; hence research.

**Either order with 3965:** if 3965 is done, give the cache size before
and after in its terms (`main`'s caches); if not, 3965 reads the variant
count from `check-variants`.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-variants`: runs the local loop's builds (`cargo
  test --workspace --no-run`, `cargo clippy --workspace --all-targets`,
  `cargo xtask gates --fast`'s builds) with `--message-format json`,
  reusing `crates/xtask/src/tools_reuse.rs`'s `units()`, and counts
  distinct lib feature sets per engine crate.
- A ratcheted budget in `tools/compile-budget.ron` (`variants: { "shuyi-core":
  N, ... }`), lowered as cuts land.
- Then align each crate's dev self-reference to one shared test set
  (no_std builds kept separate), measuring each cut.

**Out (do not do):**
- The golden dev-dependencies: 4205.
- A game's build: 3383.

## Implementation steps

1. `crates/xtask/src/check_variants.rs` and its command.
2. Record today's counts as the budget.
3. Cut: make `shuyi-assets`' and `shuyi-cli`'s dev self-references use the
   features the workspace's other dev builds already turn on; re-count.
4. Lower the budget; the completion notes give each crate's count before
   and after, and the rebuild time after `touch crates/core/src/lib.rs`
   (`cargo test --workspace --no-run`, median of 3).

## Acceptance criteria

- [ ] **Guard:** `cargo xtask check-variants` fails when a crate's
      variant count goes above its budget (a fixture unit list), and runs
      in CI's `compile-times` job.
- [ ] The completion notes give the counts and the rebuild time before
      and after each cut.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: counting variants over a fixture of units.
- Unit: the budget check.

## Completion notes

*(Filled in by the session that completes the ticket.)*

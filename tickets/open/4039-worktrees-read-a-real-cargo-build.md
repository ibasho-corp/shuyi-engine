---
id: "4039"
title: "The worktrees tests read a real cargo build's target folder, so the next change of cargo's layout fails the bump-rust PR"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4039 — The worktrees tests read a real cargo build's target folder

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (turn every bug we have ever fixed into a property test).

3457 fixed `trim-targets` and `seed-target` after cargo 1.100 moved its
build folder's layout. The readers are hand-written
(`crates/cli/src/worktrees/layout.rs`: `is_profile` at line 111,
`newest_file` at 123, the fingerprint readers at 94 and 100) and their
tests build layouts by hand on temp folders
(`crates/cli/src/worktrees/layout/tests.rs:9-20`). No test there runs
cargo, so the next layout change passes every test and breaks on the
game's machine.

3085 already resolves fixture workspaces with real cargo in a test, so
the pattern is accepted. This is an oracle test, not a proptest.

## Nick input

None.

## Scope

**In:**
- A test that builds a tiny scratch workspace with the pinned cargo and
  runs the layout readers, `trim`'s report and `seed`'s link set on it.
- The test named in the `bump-rust` skill.

**Out (do not do):**
- Changing the readers unless the test fails on the pinned cargo.

## Implementation steps

1. In `crates/cli/src/worktrees/layout/tests.rs`, write a test that
   writes a two-crate workspace with no dependencies into a scratch
   folder and runs `cargo build --offline` with `CARGO_TARGET_DIR` set
   to a scratch target folder.
2. Assert on that folder: `is_profile` is true for `debug`; the newest
   fingerprint is found; `trim`'s report says the profile was built;
   `seed`'s link set names both crates' outputs.
3. When `cargo` can't be run, print the reason and return (the test
   passes skipped, as 3085's does).
4. Name the test in `.claude/skills/bump-rust/SKILL.md` as the check
   that the build folder's readers still match the new cargo.

## Acceptance criteria

- [ ] The test passes on the pinned toolchain, on every OS's CI.
- [ ] Renaming the folder `is_profile` looks for (by hand) fails it.
- [ ] The `bump-rust` skill names it.
- [ ] Guard (AGENTS.md rule 14): the real-cargo test.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the real-cargo test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "3577"
title: The code that reads cargo's folders is tested on a real build of the pinned cargo
type: bug
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3577 — The code that reads cargo's folders is tested on a real build of the pinned cargo

## Context

Three pieces of the CLI read cargo's private layout: the MCP server's
move aside (`crates/cli/src/mcp/aside.rs`, its twin in the build
folder), and the worktree tools (`crates/cli/src/worktrees/layout.rs`,
`seed.rs`, `trim/`). Rust 1.100 moved cargo to the build-dir layout
(Dependabot's #401). The move aside found no twin and silently did
nothing, so every session's server held its program and the next build
failed (3420); `trim-targets` saw every worktree as never built, and
`seed-target` linked 19 GB of stale files (3457, 3461). Their tests
build made-up folder trees by hand, so a change in cargo passes them.
The move aside alone had broken five times before (2545 to 2599; the
survey in 3574). `bump-rust` now asks for a manual run; this ticket
makes it a test.

## Nick input

None.

## Scope

**In:**
- A test (an integration test of `shuyi-cli`, or a `cargo xtask`
  check CI runs) that builds a tiny crate with the pinned cargo into a
  scratch target folder, then asks each reader what it finds: the twin
  of the built program, the layout `layout.rs` names, the build `trim`
  reads as recent. It fails when one finds nothing.
- It runs on CI's Linux and Windows legs, so a toolchain bump's PR
  fails it before merge.
- `bump-rust`'s manual step points at the test instead.

**Out (do not do):**
- Changing what the readers do with what they find.

## Implementation steps

1. Write the scratch build (a `cargo new` crate, `cargo build` with
   `CARGO_TARGET_DIR` set to a temporary folder).
2. Call each reader on it, and assert what it finds.
3. Edit `bump-rust`'s step 4, the manual run.

## Acceptance criteria

- [ ] The test fails if `aside::twins`, `layout` or `trim` find nothing in a real build.
- [ ] It runs in CI on Linux and Windows.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: the real build, read by each of the three.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, a `Guard:` line, and always a `Follow-ups:`
line naming the tickets it leaves or saying `Follow-ups: none`.)*

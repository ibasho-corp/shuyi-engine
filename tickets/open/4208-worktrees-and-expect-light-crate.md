---
id: "4208"
title: "worktrees and expect move to a std-only crate so seed-target, trim-targets and the gates' trim need no engine"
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

# 4208 — worktrees and expect move to a std-only crate so seed-target, trim-targets and the gates' trim need no engine

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

xtask still needs `shuyi-cli` for three std-only modules:

- `shuyi_cli::worktrees::seed` (`crates/xtask/src/main.rs:606`),
  `worktrees::trim` (`main.rs:1130`, `crates/xtask/src/trim.rs:11`);
- `shuyi_cli::expect` (`crates/xtask/src/script.rs:40`);
  `crates/cli/src/expect.rs` imports only std, `serde` and `serde_json`.

3963 (done) put `seed-target`, `trim-targets` and `gates` (which
starts `trim-targets` after a passing run) on its engine list for that
reason. `refs` already moved into xtask under 3963, and `mend-merges` is
already light there. What is left is `worktrees` (without `command.rs`,
the dispatcher) and `expect`. The commands that need the contract
(`template-lines`, `tools-reuse`, `cli-notices`, eval's `MCP_TIMEOUT`)
stay engine commands.

**Either order with 4203:** if 4203 is done, move `worktrees` and `expect`
into `shuyi-lint` only if its ADR allows tool modules beyond the lint;
otherwise a crate of their own (`shuyi-worktrees`); if not, write
`shuyi-worktrees` here and 4203 leaves it alone. Whichever of the two lands second does the last step of *Scope*.

**Either order with 4214:** if 4214 is done, its change to the seed and
the trim (the light xtask's `target/process`) moves with the modules; if
not, nothing to do (4214 makes it in the new crate).

**Either order with 3517:** if 3517 is done, its step 10's
`shuyi_cli::worktrees` stays as a re-export from the new crate; if not,
3517's step 10 keeps the re-export instead of the module.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/` (all but `command.rs`) and
  `crates/cli/src/expect.rs` move with `git mv` into a std + `serde` crate
  (`crates/worktrees`, `shuyi-worktrees`), re-exported by `shuyi-cli` at
  `shuyi_cli::worktrees` and `shuyi_cli::expect`.
- The light xtask (3963's `--no-default-features`) uses the new crate, so
  `seed-target`, `trim-targets` and `gates` leave 3963's engine list.
- **The trim after `gates --fast`**, once a day (ADR-0167), runs in the
  light build, as `trim-targets` needs no engine any more.
- **The last step, if 4203 is done** (else 4203 does it; from 3984):
  `scripts/git-hooks/pre-push` runs `cargo xtask-process gates --fast`,
  and a test over `GATES` fails a fast step that would build the engine
  with no `IfChanged`, `IfTouches` or `Local::When` condition, naming it.
  Until 4203 lands, the `imports` gate builds the engine on every push.
- `tools/layers.ron` line; published with the workspace; an ADR if this
  is a new crate (or a line in 4203's ADR if it joins `shuyi-lint`).

**Out (do not do):**
- `command.rs`, the `cargo shuyi worktrees` dispatcher: stays in
  `shuyi-cli`.
- The engine lint: 4203.
- Claiming the crate's name on crates.io: Nick's (a 0.0.0 placeholder,
  asked with the `ask-nick` skill before the PR merges).

**Estimated size:** about 450 lines (code 150, tests 200, docs 100),
renames not counted.

## Implementation steps

1. Create the crate; `git mv` the modules and their tests.
2. `shuyi-cli`: `pub use shuyi_worktrees::{worktrees, expect};` with
   `command.rs` left in `crates/cli/src/worktrees_command.rs` (or kept
   under a `worktrees` module that re-exports the rest).
3. `crates/xtask/Cargo.toml`: depend on it outside the `engine` feature;
   `main.rs`, `trim.rs` and `script.rs` use it.
4. 3963's engine list (its gate in xtask) drops `seed-target`,
   `trim-targets` and `gates`.
5. `tools/layers.ron`, the ADR.

## Acceptance criteria

- [ ] **Guard:** the cargo-metadata test of the light xtask (4203's, or
      added here if 4203 isn't done) fails if it reaches `shuyi-core`
      through `shuyi-cli`; and `seed-target`, `trim-targets` and `gates`
      run on a `--no-default-features` build (a test calling each with
      `--help`, or the refusal list's test).
- [ ] `cargo shuyi worktrees seed` and `trim` behave as before (their
      existing tests pass from the new crate).
- [ ] If 4203 is done: on a branch that changes only `tickets/`, the
      pre-push hook compiles no engine crate, and the notes give its peak
      private memory and time, before and after.
- [ ] The game still builds at its pin (it doesn't name these modules:
      `gh search code --repo ibasho-corp/visions-of-shuyi
      'shuyi_cli::worktrees'` and `'shuyi_cli::expect'` checked and quoted
      in the notes).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The moved modules' tests, unchanged.
- The light-xtask metadata test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

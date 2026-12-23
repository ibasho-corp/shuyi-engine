---
id: "4208"
title: "worktrees and expect move to a std-only crate so seed-target, trim-targets and the gates' trim need no engine"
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

**From 4203 (the blocker):** the light crate `shuyi-cli-base`
(`crates/cli-base`) holds the modules of `shuyi-cli` that need no engine
crate, and every fast gate already runs in the light build. `worktrees` and
`expect` move into that crate: no new crate, no new ADR but a line in
4203's, and no name to claim. The light pre-push hook is this ticket's
alone. If 4203 split its gates into a ticket of their own, add that one to
`blocked_by`.

**Either order with 4214:** if 4214 is done, its change to the seed and
the trim (the light xtask's `target/process`) moves with the modules; if
not, nothing to do (4214 makes it in the new crate).

**Either order with 3517:** if 3517 is done, its step 11's
`shuyi_cli::worktrees` stays as a re-export from the new crate, and
`expect`, which went down with `verify`, moves here from `shuyi-contract`;
if not, 3517's step 11 keeps the re-export instead of the module.

**Either order with 4547:** if 4547 is done, its clearer messages in
`expect.rs` move with the file; if not, nothing to do (4547 changes the
file where it finds it).

**Either order with 4299:** if 4299 is done, the re-exports of `worktrees`
and `expect` are `#[doc(hidden)]`; if not, nothing to do (4299 hides them).

Amended 2026-12-22 (audit): the modules join 4203's crate, and this ticket
alone owns the light pre-push hook.

## Nick input

None.

## Scope

**In:**
- `crates/cli/src/worktrees/` (all but `command.rs`) and
  `crates/cli/src/expect.rs` move with `git mv` into `shuyi-cli-base`
  (`crates/cli-base`; they use `serde` and `serde_json`, `seed.rs:67` and
  `expect.rs:14`), re-exported by `shuyi-cli` at `shuyi_cli::worktrees` and
  `shuyi_cli::expect`.
- The light xtask (3963's `--no-default-features`) uses them from that
  crate, so `seed-target`, `trim-targets` and `gates` leave 3963's engine
  list.
- **The trim after `gates --fast`**, once a day (ADR-0167), runs in the
  light build, as `trim-targets` needs no engine any more.
- **The last step** (from 3984): `scripts/git-hooks/pre-push` runs `cargo
  xtask-process gates --fast`. 4203's test over `GATES` already fails a
  fast step whose command needs the engine; the notes give the hook's peak
  private memory and time on a branch that changes only `tickets/`, before
  and after. This step needs `sound-parity budget` and `tutorial-steps
  --check` to run in the light build (4203): `sound budget` is
  `Filter::Always` and `Fast::Yes` with no condition (`gates.rs:427`), so a
  light run without it would be refused on every push.
- A line in 4203's ADR saying that `worktrees` and `expect` joined the
  crate.

**Out (do not do):**
- `command.rs`, the `cargo shuyi worktrees` dispatcher: stays in
  `shuyi-cli`.
- The engine lint: 4203.

**Estimated size:** about 450 lines (code 150, tests 200, docs 100),
renames not counted.

## Implementation steps

1. `git mv` the modules and their tests into `crates/cli-base`.
2. `shuyi-cli`: `pub use shuyi_cli_base::{worktrees, expect};` with
   `command.rs` left in `crates/cli/src/worktrees_command.rs` (or kept
   under a `worktrees` module that re-exports the rest).
3. `main.rs`, `trim.rs` and `script.rs` of xtask use the modules from
   `shuyi-cli-base` (4203 made it a dependency of both builds).
4. 3963's engine list (its gate in xtask) drops `seed-target`,
   `trim-targets` and `gates`. Then the pre-push hook.
5. The line in 4203's ADR.

## Acceptance criteria

- [ ] **Guard:** the cargo-metadata test of the light xtask (4203's) fails
      if it reaches `shuyi-core` through `shuyi-cli`; and `seed-target`,
      `trim-targets` and `gates` run on a `--no-default-features` build (a
      test calling each with `--help`, or the refusal list's test).
- [ ] `cargo shuyi worktrees seed` and `trim` behave as before (their
      existing tests pass from `shuyi-cli-base`).
- [ ] On a branch that changes only `tickets/`, the pre-push hook compiles
      no engine crate, and the notes give its peak private memory and time,
      before and after.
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

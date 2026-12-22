---
id: "4203"
title: "The engine lint and the imports check build no engine: the lint and rust_lines move to a light shuyi-lint crate run by the light xtask"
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

# 4203 — The engine lint and the imports check build no engine: a light shuyi-lint crate

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

The pre-push hook runs `cargo xtask gates --fast`, and its slowest step is
the engine lint: `crates/xtask/src/gates.rs:385-388` runs
`cargo run -q -p shuyi-cli --locked -- lint`, and `crates/xtask/Cargo.toml:40`
depends on `shuyi-cli` anyway. After an edit to core, assets, ui, platform
or cli, the hook rebuilds the whole engine first (the finder measured the
core-to-platform chain alone at about 50 s, then shuyi-cli at 138k lines
and xtask at 101k lines). The lint's p90 is 63 s, its max 130 s.

The lint itself is small and nearly std-only: `crates/cli/src/check_keys.rs`
(889 lines), `crates/cli/src/check_text.rs` (985) and
`crates/cli/src/rust_lines.rs` (284), 2,158 lines in all. They import std,
`crate::project::{CheckKeys, CheckText}`, `crate::rust_lines` and
`shuyi_assets::keymap::{Button, Key}` (`check_keys.rs:30`). xtask uses
`shuyi_cli::rust_lines` in `crates/xtask/src/imports.rs:31` and
`crates/xtask/src/template_lines.rs:17`.

3963 (done) built a light xtask without `shuyi-cli` (`cargo
xtask-process`), and its *Out* says: "Making `gates --fast` light: it runs the engine lint and
`check-imports`, which build the engine anyway". This ticket closes that
gap for those two steps. 4208 frees `gates` itself, whose trim needs the
engine. 3984, which wanted the same end by running both steps as
conditional subprocesses, was folded into the two.

The game imports `shuyi_cli::check_keys` (visions-of-shuyi
`crates/tools/src/content_layer.rs`), so `shuyi-cli` keeps the modules at
their old paths as re-exports.

**Either order with 3979:** if 3979 is done, its `--bin shuyi` lint step
is replaced by `cargo xtask engine-lint` here; if not, 3979 drops its
lint-step change (this ticket supersedes it) and keeps the MCP server's
feature alignment.

**Either order with 3448:** if 3448 is done, `shuyi-process` is a second
light crate; `shuyi-lint` stays separate (the engine lint is not the
ticket lint); if not, nothing to do.

**Either order with 3517:** if 3517 is done, the modules move out of
`shuyi-cli` after its split and the re-exports go in whichever crate holds
`project`; if not, 3517 leaves `check_keys`, `check_text` and
`rust_lines` where this ticket put them.

**Either order with 4208:** if 4208 is done and put `worktrees` and
`expect` in a crate of their own, leave them there; if not, 4208 may move
them into `shuyi-lint`. Whichever of the two lands second does the last step of *Scope*.

## Nick input

None.

## Scope

**In:**
- A new crate `crates/lint` (`shuyi-lint`), std plus `serde` (for the
  `CheckKeys` and `CheckText` config types), holding `check_keys`,
  `check_text` and `rust_lines` (moved with `git mv`).
- The key and button names reach `shuyi-lint` without `shuyi-assets`: a
  table of names in `shuyi-lint` (`KEY_NAMES`, `BUTTON_NAMES`), held
  equal to `shuyi_assets::keymap::{Key, Button}` by a test in `shuyi-cli`.
- `shuyi-cli` re-exports `shuyi_lint::{check_keys, check_text, rust_lines}`
  at `shuyi_cli::check_keys` etc., so `cargo shuyi lint` and the game are
  unchanged.
- `cargo xtask engine-lint`: the light xtask runs the lint in-process;
  `gates.rs`'s `engine lint` step becomes it. `check-imports` takes
  `rust_lines` from `shuyi-lint`, so both leave 3963's engine list.
- **The `imports` gate runs only when its inputs change** (from 3984). It
  is `Fast::Yes` today (`gates.rs:391`). It becomes `Fast::IfTouches`,
  with a predicate built from `crates/xtask/src/imports.rs`'s own
  constants (`IMPORTS`, `ROOTS`, `PAGES`) and each engine crate's
  `src/lib.rs`, never a second list. A book page alone still plans it
  (`scripts/ci-changes.sh` counts `site/content/learn/*` as `code`), held
  by a test of `plan()`.
- **The last step, if 4208 is done** (else 4208 does it):
  `scripts/git-hooks/pre-push` runs `cargo xtask-process gates --fast`, a
  test over `GATES` fails a fast step that would build the engine with no
  `IfChanged`, `IfTouches` or `Local::When` condition, naming it, and the
  notes give the pre-push hook's peak private memory and time on a branch
  that changes only `tickets/`, before and after.
- `tools/layers.ron` gains `shuyi-lint`'s line (pure tool crate, no
  `shuyi-*` dependency); the crate is published with the workspace
  (`publish.workspace = true`, ADR-0152) and `check-publish` holds it.
- An ADR (`write-adr`) for the new crate.

**Out (do not do):**
- Changing what the lint checks or prints.
- Claiming `shuyi-lint` on crates.io: Nick's (a 0.0.0 placeholder, asked
  with the `ask-nick` skill before the PR merges, since CI's
  `check-publish --index` fails until it is held).
- `worktrees` and `expect`: 4208.
- Running the fast gates concurrently: 4209.

**Estimated size:** about 1,200 lines (code 490, tests 480, docs 230),
renames not counted.

**Split:** past 900 lines, split off steps 5-6 (`cargo xtask engine-lint`
and the gates change) into a new ticket; the crate and the re-exports land
first.

## Implementation steps

1. `crates/lint/Cargo.toml` and `src/lib.rs`; `git mv` the three modules
   and their tests; move `CheckKeys` and `CheckText` out of
   `crates/cli/src/project.rs` into `shuyi-lint` and re-export them from
   `project`.
2. Replace `shuyi_assets::keymap::{Button, Key}` in `check_keys.rs` with
   `KEY_NAMES: &[&str]` and `BUTTON_NAMES: &[&str]` (the same names the
   keymap parses).
3. In `shuyi-cli`: `pub use shuyi_lint::{check_keys, check_text, rust_lines};`
   and a test that `KEY_NAMES` and `BUTTON_NAMES` equal every variant's
   name of `Key` and `Button`, in order.
4. `crates/xtask/Cargo.toml`: depend on `shuyi-lint` outside the `engine`
   feature; `imports.rs` and `template_lines.rs` use `shuyi_lint::rust_lines`.
5. `crates/xtask/src/engine_lint.rs`: `engine-lint` runs the lint over the
   repository exactly as `shuyi lint` does (same config, same output).
6. `gates.rs`: the `engine lint` step is `cargo xtask-process engine-lint`
   (3963's alias) and `check-imports` runs light; both leave the engine
   list of 3963.
7. `tools/layers.ron`, the ADR, `docs/README.md`'s map if a row names the
   lint's home.

## Acceptance criteria

- [ ] `shuyi lint`'s output on the repository is byte-identical before
      and after (a golden file of today's output, committed with the test).
- [ ] **Guard:** a test over `cargo metadata` of xtask with
      `--no-default-features` fails if it reaches `shuyi-core`,
      `shuyi-assets`, `shuyi-ui`, `shuyi-platform` or `shuyi-cli`.
- [ ] **Guard:** a `gates.rs` test fails if a fast gate's step names
      `-p shuyi-cli` or a command in 3963's engine list.
- [ ] **Guard:** `cargo xtask check-layers` holds `shuyi-lint`'s
      dependencies (no `shuyi-*` crate).
- [ ] The name-table test in `shuyi-cli` passes and fails when a `Key`
      variant is added without its name.
- [ ] After `touch crates/core/src/lib.rs`, the engine-lint and
      `check-imports` steps compile no engine crate (their `cargo` output
      lists none), and the engine-lint step's time before and after is in the completion notes
      (median of 5 runs each).
- [ ] The imports gate runs for an engine crate's `src/lib.rs`,
      `tools/imports.ron`, a book page or an example, and is skipped for
      `crates/core/src/arena.rs` alone (tests of `plan()`).
- [ ] If 4208 is done, the last step of *Scope* is done here.
- [ ] The game still builds at its pin with this branch (its
      `shuyi_cli::check_keys` import resolves), or a `Breaking:` line says
      what it changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- The moved modules' tests, unchanged, in `shuyi-lint`.
- Golden: `shuyi lint` on the repository.
- The cargo-metadata test, the gates test and the name-table test above.

## Completion notes

*(Filled in by the session that completes the ticket.)*

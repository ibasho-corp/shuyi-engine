---
id: "4203"
title: "No fast gate needs the engine: the lint and rust_lines move to a light crate, and four gates run in the light xtask"
type: infra
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: setup
completed:
---

# 4203 — No fast gate needs the engine: the lint and rust_lines move to a light crate

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

The pre-push hook runs `cargo xtask gates --fast`, and its slowest step is
the engine lint: the `engine lint` gate (`crates/xtask/src/gates.rs:384`)
runs `cargo run -q -p shuyi-cli --locked -- lint`, and
`crates/xtask/Cargo.toml` depends on `shuyi-cli` anyway. After an edit to
core, assets, ui, platform or cli, the hook rebuilds the whole engine first
(the finder measured the core-to-platform chain alone at about 50 s, then
shuyi-cli at 138k lines and xtask at 101k lines). The lint's p90 is 63 s,
its max 130 s (the finder's numbers, not measured again).

The lint itself is small and nearly std-only: `crates/cli/src/check_keys.rs`
(889 lines), `crates/cli/src/check_text.rs` (985) and
`crates/cli/src/rust_lines.rs` (284), 2,158 lines in all. They import std,
`crate::project::{CheckKeys, CheckText}`, `crate::rust_lines` and
`shuyi_assets::keymap::{Button, Key}` (`check_keys.rs:30`). xtask uses
`shuyi_cli::rust_lines` in `crates/xtask/src/imports.rs:31` and
`crates/xtask/src/template_lines.rs:17`.

3963 (done) built a light xtask without `shuyi-cli` (`cargo
xtask-process`), and its *Out* says: "Making `gates --fast` light: it runs the engine lint and
`check-imports`, which build the engine anyway". **Four fast gates need the
engine**, not two. A gate's `cargo xtask` step runs as the program that runs
the gates (`gates.rs`, `spawn`), and the light one answers a command marked
`| engine` in `crates/xtask/src/usage.txt` with exit code 2:

| Gate | Its command | What it needs of the engine |
| --- | --- | --- |
| `engine lint` | `shuyi-cli`'s `lint` | the three modules above |
| `imports` | `check-imports` | `rust_lines` |
| `tutorial steps` | `tutorial-steps --check` | `shuyi_embed::walk` alone, and `shuyi-embed` has no dependency |
| `sound budget` | `sound-parity budget` | nothing: `budget.rs` reads RON and git. It takes three plain types from `decoders.rs` and `mixer.rs`, which use `shuyi-sound` |

This ticket frees the four. 3984, which wanted the same end by running
steps as conditional subprocesses, was folded into this ticket and the one
that makes the hook light.

The game imports `shuyi_cli::check_keys` (visions-of-shuyi
`crates/tools/src/content_layer.rs`), so `shuyi-cli` keeps the modules at
their old paths as re-exports.

**Either order with 3979:** if 3979 is done, its `--bin shuyi` lint step
is replaced by `cargo xtask engine-lint` here; if not, 3979 drops its
lint-step change (this ticket supersedes it) and keeps the MCP server's
feature alignment.

**Either order with 3448:** if 3448 is done, `shuyi-process` is a second
light crate; this one stays separate (the engine lint is not the ticket
lint); if not, nothing to do.

**Either order with 3517:** if 3517 is done, the modules move out of
`shuyi-cli` after its split and the re-exports go in whichever crate holds
`project`; if not, 3517 leaves `check_keys`, `check_text` and
`rust_lines` where this ticket put them.

**Either order with 4022:** if 4022 is done, `rust_lines` is built on
`crates/cli/src/rust_spans.rs`, which xtask includes with `#[path]`: move
it into `shuyi-cli-base` with `rust_lines` and drop the include; if not,
nothing to do (4022 puts `rust_spans.rs` beside `rust_lines` in
`shuyi-cli-base`).

**Either order with 4299:** if 4299 is done, keep each re-export as public
or as hidden as it left the module (`check_keys` public, `check_text` and
`rust_lines` hidden); if not, nothing to do (4299 narrows them).

**Either order with 4209:** if 4209 is done, the engine lint no longer
takes its build token; if not, nothing to do.

Amended 2026-12-22 (audit): the `tutorial steps` and `sound budget` gates
are freed too, the crate is made for 4208's modules as well, and the light
pre-push hook is 4208's alone. CI's sound budget step moves to `tickets`,
and `tutorial-steps` gets a walk of its own.

## Nick input

**Setup:** hold the new crate's name, `shuyi-cli-base`, on crates.io as an
empty 0.0.0 placeholder before this PR merges: CI's `check-publish --index`
fails an engine crate whose name isn't held (as 2616 did for
`shuyi-server`). Ask with the `ask-nick` skill when the PR opens.

## Scope

**In:**
- **A new crate** `crates/cli-base` (`shuyi-cli-base`): the modules of
  `shuyi-cli` that need no engine crate, which `shuyi-cli` re-exports and
  the light xtask uses. It holds `check_keys`, `check_text` and
  `rust_lines` (moved with `git mv`). Its dependencies are `serde` (for the
  `CheckKeys` and `CheckText` config types), and `serde_json` when a module
  needs it. Its ADR says that later modules of that kind join it.
- The key and button names reach it without `shuyi-assets`: a table of
  names there (`KEY_NAMES`, `BUTTON_NAMES`), held equal to
  `shuyi_assets::keymap::{Key, Button}` by a test in `shuyi-cli`.
- `shuyi-cli` re-exports the three modules at `shuyi_cli::check_keys` etc.,
  so `cargo shuyi lint` and the game are unchanged.
- **`cargo xtask engine-lint`**: check-keys and check-text over the
  repository, in-process, and `gates.rs`'s `engine lint` step becomes it.
  - It reads only `check_keys` and `check_text` of the root `shuyi.ron`,
    with a two-field struct of its own. That file names no `rules` package,
    so `lint`'s clippy and `cargo tree` parts have nothing to do here.
  - It prints each finding's file, line, code and message. The codes' help
    text stays in `shuyi-cli` (`contract/codes.rs`): the gate's hint names
    `cargo shuyi explain <code>`.
- `check-imports` takes `rust_lines` from the new crate.
- **`sound-parity budget` runs light.** `DecoderLimit`, `MixerLimit`
  (with `MixerLimits`) and `MixerMemory` move into a module of their own in
  `sound_parity/`. `#[cfg(feature = "engine")]` goes on `decoders`, `mixer`,
  the arms that call them and the tests that use `shuyi_sound`, not on all
  of `sound_parity`.
- **`tutorial-steps` runs light.** `read_tree`
  (`crates/xtask/src/tutorial_steps.rs`) gets a small walk of its own in
  place of `shuyi_embed::walk`, skipping what `SKIP` names, so the light
  build gains no second engine-workspace crate.
- **CI's `Check the sound budget's raises` step moves** from `xtask-tests`
  (`ci.yml`, line 2222) to `tickets`, which checks out the whole history,
  and the `sound budget` gate's job becomes `tickets`. The step took 37,
  56, 59 and 97 s in four runs (measured by the audit, a mean of 62 s); how
  much of that is the engine's build isn't known.
- The four commands leave the engine list (`usage.txt`'s `| engine`).
- **The `imports` gate runs only when its inputs change** (from 3984). It
  is `Fast::Yes` today (`gates.rs:392`). It becomes `Fast::IfTouches`,
  with a predicate built from `crates/xtask/src/imports.rs`'s own
  constants (`IMPORTS`, `ROOTS`, `PAGES`) and each engine crate's
  `src/lib.rs`, never a second list. A book page alone still plans it
  (`scripts/ci-changes.sh` counts `site/content/learn/*` as `code`), held
  by a test of `plan()`.
- `tools/layers.ron` gains the crate's line (pure tool crate, no `shuyi-*`
  dependency), and `API_CRATES` its entry. It is published with the
  workspace (`publish.workspace = true`, ADR-0152), and `check-publish`
  holds it.
- An ADR (`write-adr`) for the new crate.

**Out (do not do):**
- Changing what `shuyi lint` checks or prints.
- `worktrees` and `expect`, and the pre-push hook running the light
  build (4208 does them, in this crate).
- Moving CI's `tutorial steps` step to another job.
- Running the fast gates concurrently (4209 does it).

**Estimated size:** about 1,250 lines (code 520, tests 500, docs 230),
renames not counted.

**Split:** past 900 lines, split off steps 6-8 (the gates and the two
other commands) into a new ticket; the crate and the re-exports land
first.

## Implementation steps

1. `crates/cli-base/Cargo.toml` and `src/lib.rs`; `git mv` the three
   modules and their tests; move `CheckKeys` and `CheckText` out of
   `crates/cli/src/project.rs` into it and re-export them from `project`.
   The root `shuyi.ron`'s `key_files` names `check_keys.rs` by its path:
   change it.
2. Replace `shuyi_assets::keymap::{Button, Key}` in `check_keys.rs` with
   `KEY_NAMES: &[&str]` and `BUTTON_NAMES: &[&str]` (the same names the
   keymap parses).
3. In `shuyi-cli`: `pub use shuyi_cli_base::{check_keys, check_text, rust_lines};`
   and a test that `KEY_NAMES` and `BUTTON_NAMES` equal every variant's
   name of `Key` and `Button`, in order.
4. `crates/xtask/Cargo.toml`: depend on `shuyi-cli-base` outside the
   `engine` feature; `imports.rs` and `template_lines.rs` use
   the new crate's `rust_lines`. `the_light_build_depends_on_no_engine_crate`
   (`crates/xtask/src/usage/tests.rs`) allows only `layers::TOOLS` beside
   xtask today, and ADR-0236 says the same: allow `shuyi-cli-base` by name,
   with why, and amend the ADR. It doesn't join `TOOLS`, which lists the
   crates that aren't shipped.
5. `crates/xtask/src/engine_lint.rs`: `engine-lint`.
6. `gates.rs`: the `engine lint` step is `cargo xtask engine-lint`, and the
   `imports` gate's predicate.
7. `sound_parity`: the limits' module and the feature's new places.
   `tutorial_steps`: its own walk, and out of the feature.
8. `usage.txt` drops the four marks, and the comments in `gates.rs` and
   `ci.yml` that say those commands need the engine change. Move the sound
   budget's CI step and the gate's job to `tickets`.
9. `tools/layers.ron`, `API_CRATES`, the ADR, `docs/README.md`'s map if a
   row names the lint's home.

## Acceptance criteria

- [ ] **Guard:** a test over `GATES` fails when a `cargo xtask` step of a
      gate whose `fast` isn't `Fast::No` parses to a command
      `usage::needs_engine` marks, and when a step of such a gate runs
      cargo on `shuyi-cli`. Written first, it names the four gates above.
      Neither a condition (`IfChanged`, `IfTouches`, `Local::When`) nor the
      gate's CI job excuses one.
- [ ] A fixture tree holds at least one hit for each of check-keys,
      check-text's literals and check-text's data names. `shuyi lint` and
      `engine-lint` report the same files, lines, codes and messages on it,
      and `shuyi lint`'s whole answer there is the one it gave before the
      move (a clean repository prints only `lint: OK`, which proves
      nothing).
- [ ] CI's `tickets` job runs `sound-parity budget`, and `xtask-tests`
      doesn't.
- [ ] **Guard:** the light xtask's dependency test passes with
      `shuyi-cli-base` allowed, and fails on `shuyi-cli` or `shuyi-sound`.
- [ ] **Guard:** `cargo xtask check-layers` holds `shuyi-cli-base`'s
      dependencies (no `shuyi-*` crate).
- [ ] The name-table test in `shuyi-cli` passes and fails when a `Key`
      variant is added without its name.
- [ ] `cargo xtask-process` runs `engine-lint`, `check-imports`,
      `tutorial-steps --check` and `sound-parity budget --base
      origin/main`, and still refuses the other `sound-parity` commands.
- [ ] After `touch crates/core/src/lib.rs`, those four commands compile no
      engine crate in the light build (cargo's output lists none), and the
      engine lint's time before and after is in the completion notes
      (median of 5 runs each).
- [ ] The imports gate runs for an engine crate's `src/lib.rs`,
      `tools/imports.ron`, a book page or an example, and is skipped for
      `crates/core/src/arena.rs` alone (tests of `plan()`).
- [ ] The game still builds at its pin with this branch (its
      `shuyi_cli::check_keys` import resolves), or a `Breaking:` line says
      what it changes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally, xtask's with and without `--no-default-features`.

## Tests required

- The moved modules' tests, in `shuyi-cli-base`, unchanged but for the one
  that reads `Key::ALL` and `Button::ALL`, which reads the two tables.
- The fixture tree through `shuyi lint` and `engine-lint`.
- The test over `GATES`, the light build's dependency test and the
  name-table test above.

## Completion notes

*(Filled in by the session that completes the ticket.)*

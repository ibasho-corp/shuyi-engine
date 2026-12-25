---
id: "3517"
title: File and crate sizes have a ratchet, and shuyi-cli's tool contract becomes a crate of its own
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3517 — File and crate sizes have a ratchet, and shuyi-cli's tool contract becomes a crate of its own

## Context

A blind-spot audit of the engine (2026-11-23) found very large crates and
nothing that stops them growing. Counted then and again on 2026-12-22,
every line of every `.rs` file of the crate, tests included:

| Crate | 2026-11-23 | 2026-12-22 |
| ----- | ---------- | ---------- |
| `shuyi-cli` | 82,193 | 142,409 |
| `xtask` | 35,842 | 114,792 |
| `shuyi-ui` | 83,025 | 114,683 |
| `shuyi-assets` | 46,341 | 80,273 |

The largest files grew too: `crates/xtask/src/tickets.rs` from 2,849 to
3,820 lines, `crates/platform/src/audio/player.rs` from 2,765 to 3,130,
`crates/ui/src/frame/glyph_buffer.rs` from 2,109 to 2,835. That is the
case for landing the ratchet first and alone.

- Nothing checks the size of a file or a crate. `clippy.toml` only allows
  `unwrap` and `expect` in tests.
- A game links the whole of `shuyi-cli`. The template's tool program
  calls `shuyi_cli::main_with`
  (`templates/shuyi-default/base/crates/game/examples/tools.rs:10`). Its
  tests use `shuyi_cli::contract::{check, run, playtest, session}` and
  `shuyi_cli::project`. The game does the same. A search with
  `gh search code --repo ibasho-corp/visions-of-shuyi 'shuyi_cli'`, at the
  game's pin `50472bbc`, finds `crates/tools/src/*.rs`. Those files use
  `shuyi_cli::{main_with, run, project, contract::{session, replay,
  playtest, autobalance}, frame_png, codec, skills, check_keys,
  app_info}`. The worker searches again first.
- A one-line edit anywhere in `shuyi-cli` rebuilds the whole crate. A
  change to the MCP server or the export rebuilds the contract under it
  too. Parallel agents also edit the same large files and conflict more
  often. The repository already budgets a game's rebuild (ADR-0049,
  ADR-0120, `tools/compile-budget.ron`).
- In a clean development build the engine's crates compile one after
  another (core, assets, ui, platform, cli). The audit of 2026-12-22 read
  a `--timings` report of a loaded machine: `shuyi-cli`'s library took
  64.7 s of 336.5, 50.7 of them its front end. A crate under `shuyi-cli`
  is one more link of that chain, so the split below is for rebuilds; a
  faster clean build is not assumed.

`worktrees`, `repos` and the MCP server are a game's own tools too
(3403, `contract/new/questions.rs`, ADR-0031), so the split keeps every
command, and draws its line between the contract and the commands built
over it.

**The edges that point up** (`grep -rnE 'crate::(mcp|export|web|reveal|repos|git_hooks)'`
on 2026-12-22): a module the contract crate would hold uses one that
would stay above it. Each must move or be passed in first:

| From | Uses | A way |
| ---- | ---- | ----- |
| `contract.rs` (`op_schemas`) | the session tools' types of `mcp`, `export::disclosure::ExposureReport` | the types go down, or `op_schemas` goes up |
| `contract/cli.rs` | `mcp::main`, `mcp::takes_project`, `reveal::main` | dispatched above |
| `contract/bake.rs`, `contract/export.rs` | `export` | both stay above |
| `contract/verify/ship.rs` | `contract::export` | passed in, as `verify_with`'s `web` is |
| `contract/doctor.rs` | `git_hooks`, `export::paths`, `export::windres` | these go down |
| `contract/paths.rs` | `web::{is_under, resolved}` | these go down |
| `contract/voice.rs` | `reveal::kit::today` | it goes down |
| `contract/new/questions.rs` | `repos` | `repos` goes down |
| `notices.rs` | `export::{live_link, paths}` | these go down |
| `private_assets.rs` | `web::copy_tree` | it goes down |

**Test helpers.** `shuyi-cli` has 27 `fn temp_repo`, `fn temp_dir` and
`fn scratch` helpers (2026-12-22).

Related tickets:

- 3520 (done) put the genre kits in `shuyi-ui` and `shuyi-core` behind
  default-on features. The crates' line counts stay the same.
- 3415 makes the compile-time gate time an edit to a library and to the
  rules.
- 3414 adds `crates/mcp-launch` and edits `crates/cli/src/mcp`, which
  stays where it is here.
- **From 3510 (done):** the publish list is the workspace's engine
  crates (ADR-0152). `shuyi-contract` is published once it is a member:
  it takes `version.workspace = true` and `publish.workspace = true`, an
  entry in `[workspace.dependencies]` pinned `=` the workspace's version
  (`shuyi-cli` depends on it), and `cargo xtask check-publish` holds it.
  CI's `check-publish --index` fails until its name is on crates.io.

**Either order with 4203:** if 4203 is done, `check_keys`, `check_text` and `rust_lines` live in `shuyi-cli-base` and `shuyi-cli` only re-exports them; keep the re-exports where `project` goes; if not, 4203 moves them after this split.

**Either order with 4208:** if 4208 is done, `shuyi_cli::worktrees` and `shuyi_cli::expect` are re-exports of `shuyi-cli-base`: keep `worktrees`' in `shuyi-cli`, and let the contract use the crate's `expect`; if not, step 11 keeps `worktrees` in `shuyi-cli`, `expect` goes down with `verify`, and 4208 moves both later.

**Either order with 4210:** if 4210 is done, the split's effect shows in the compile-times critical path; give it in the completion notes; if not, nothing to do.

**Either order with 4610:** if 4610 is done, `crates/ui/src/ctx.rs` is
under 1,500 lines and gets no entry in `tools/size-budget.ron`; if not,
list it at its count, and 4610 removes the entry.

**Either order with 4265:** if 4265 is done, its features `prompts`,
`outlines` and `serve` and their optional dependencies move with their
modules, and `shuyi-cli` forwards each, so a game names one crate; if not,
nothing to do (4265 puts them where the modules are).

**Either order with 4299:** if 4299 is done, re-export only the paths it
kept public, the hidden ones hidden, and keep `tools/public-modules.ron`
true for both crates; if not, re-export every old path, and 4299 narrows
them.

Amended 2026-12-22 (audit): the ratchet lands first and alone; the
contract split gets today's list of edges, a measurement before any move
with a rule to stop, and an edit in `shuyi-ui` and `shuyi-platform` among
what it measures.

## Nick input

None.

## Scope

**In:**
- `cargo xtask check-sizes`, a ratchet over a new data file,
  `tools/size-budget.ron`:
  - It counts each `.rs` file's lines under `crates/`. It leaves out test
    files as `gates::test_only` does, and also leaves out `*_tests.rs`.
  - A non-test file over the default limit (1,500 lines) fails, unless
    the file is listed with its own limit. Each file over 1,500 today is
    listed at its count today. An exception that falls to 1,500 or below
    fails as stale, as the flaky ledger's stale entries do.
  - Each crate's non-test lines have a budget at today's count. A crate
    over its budget fails.
  - A file or crate more than 2 % under its number also fails, with the
    number to write. `--write` lowers every number to its count. It
    never raises one. A raise is a hand edit with a `//` reason on the
    line, as in `compile-budget.ron`.
  - It runs in CI's `tickets` job beside `check-paths`, and is a gate in
    `gates.rs` that `--fast` runs.
- **The contract crate** (*Split* below), if step 6's numbers earn it: a
  new crate, `shuyi-contract` (`crates/contract`), holds the tool
  contract and what it stands on. That means the operations except
  `export` and `bake`, plus `project`, `game`, `codec`, `sha256`,
  `pool`, `frame_png`, `font_atlas`, `glyph_tiles`, `catalog`,
  `template`, `skills`, `notices`, `app_info`, `check_keys`,
  `check_text`, `lang_status`, `private_assets`, `repos` and `toy`. The
  worker places the modules this list doesn't name: `preview`,
  `git_hooks`, `help`, `expect`, `progress`, `text_font`, `check_leaks`,
  `corners` and `rust_lines`. One rule: `shuyi-contract` never depends on
  `shuyi-cli`. Each module moves with `git mv`, so `pr-size` (`-M`)
  counts the edits, not the move.
- `shuyi-cli` keeps the `shuyi` binary, `main_with`, the command
  dispatch, `mcp`, `export`, `web`, `bench`, `reveal`, `worktrees`,
  `watch` and `basic`, plus the `export` and `bake` operations. It
  re-exports each moved module at its old path
  (`pub use shuyi_contract::project;`, and a `contract` module that
  re-exports `shuyi_contract::contract::*` and adds `export` and
  `bake`). Every path the template and the game use stays the same.
- An ADR (`write-adr`) records the split: why the line sits there, the
  rule that nothing points up, and that a new command needing only the
  contract goes in `shuyi-contract`.
- `tools/layers.ron` gets a `shuyi-contract` line, and `shuyi-cli`'s
  line gains it (AGENTS.md rule 5).
- In the crates the split touches, one `#[cfg(test)]` temp-folder
  helper per crate replaces its copies.
- No new public type. The moved types keep their shape and their
  `#[non_exhaustive]` marks (ADR-0039). If CI's `api` job finds a change
  in a path, it gets a `Breaking:` line in the completion notes, and the
  game's PR that moves the pin follows (ADR-0038).

**Out (do not do):**
- Splitting `shuyi-ui` or `shuyi-core`.
- Making today's large files smaller. The ratchet records them as they
  are, and each one that shrinks later lowers its number.
- Moving the MCP server, the export or `worktrees` into crates of their
  own. A later ticket may split one further when the ratchet or a rebuild
  time asks for it.
- A shared test-support crate across `xtask`, `shuyi-app` and
  `shuyi-embed`.
- Claiming the new crate's name on crates.io: Nick's (a 0.0.0
  placeholder, asked with the `ask-nick` skill before the PR merges,
  since CI's `check-publish --index` fails until it is held).
- Counting lines in Markdown, data or snapshots. Only `.rs` files count.
- Byte budgets on the Markdown files agents read whole: 3513
  (`tools/context-budget.ron`, `cargo xtask check-context`).

**Either order with 3553:** 3553 puts `crash --symbols` and its
`addr2line` behind an off-by-default `symbols` feature. If 3553 is done,
move the feature and the optional dependency with `crash.rs` into
`shuyi-contract`, and keep `symbols = ["shuyi-contract/symbols"]` on
`shuyi-cli` so a game names one crate; if not, nothing to do here (3553
puts them in `shuyi-contract` and forwards them from `shuyi-cli`).

**From 2005 (done):** the crates are on crates.io since 0.1.0. Give
`shuyi-contract` its crates.io metadata and a place in the publish order
before `shuyi-cli`. A crate can trust `release.yml` only once it exists, so
before the next release its name needs an empty 0.0.0 placeholder and the
trusted publisher's setting. Both are Nick's clicks: write them in this
ticket's notes and ask him (`docs/releasing.md`).

**From 4010 (done):** `contract::dispatch`
(`crates/cli/src/contract/dispatch.rs`) is the one router of contract
ops, and `contract/cli.rs` only reads each op's flags and prints its
answer: move both with the rest, and `dispatch/tests.rs`' agreement test
with them.

**Estimated size:** about 1,900 lines (code 950, tests 500, docs 450):
the ratchet 500, the contract crate 1,400. The moved files count only
their edited lines.

**Split:** past 900 lines, so first, before any code: split off the
contract crate (steps 6–12, its scope, edges, criteria and tests) into a
new ticket, take it out of this one's title and heading, and land the
ratchet here. The clauses with 4203, 4208, 4210, 4265, 4299, 3553 and
2005 go with it: change their other sides, and 3904's *Out* line, to the
new id. 4610's clause is the ratchet's and stays.

## Implementation steps

1. Add `crates/xtask/src/sizes.rs` with `run(root, write: bool)`. List
   the `.rs` files under `crates/` the way `paths.rs` lists tracked
   files (`git ls-files`). Leave out a file when `gates::test_only` is
   true or its name ends in `_tests.rs`. Make `test_only` `pub(crate)` if
   it is not already. Count lines. Group them by crate with `cargo
   metadata` (a package's `manifest_path` folder).
2. Add `tools/size-budget.ron`: `Budget(file_lines: 1500, files: {...},
   crates: {...})`, with a header comment naming this ticket and
   `sizes.rs`. Fill `files` with each non-test file over 1,500 lines
   today and `crates` with each crate's non-test lines, both from the
   first run of `--write`.
3. Write the failures. Each one names the file or the crate, its count,
   its number and what to do. Over: make it smaller, or raise the number
   with a reason. Stale or more than 2 % under: the number to write, or
   `cargo xtask check-sizes --write`. A `files` entry for a file that no
   longer exists also fails. `--write` only lowers numbers and removes
   stale entries.
4. Wire `check-sizes` into `crates/xtask/src/main.rs` (the usage text
   and the match, beside `check-paths`). Add a gate to `gates.rs` with
   `Fast::IfChanged(".rs")` and a hint. Add a step `cargo xtask
   check-sizes` to `ci.yml`'s `tickets` job after `check-paths`. Add a
   line to the run-gates skill's list beside `check-paths`.
5. Document the ratchet where the docs map puts `xtask` checks
   (`document` skill).
6. **(The contract crate from here: measure first.)** `cargo build --bin
   shuyi --timings`, median of three, after a one-line edit in each of
   `crates/cli/src/mcp.rs`, `crates/cli/src/export.rs`,
   `crates/cli/src/contract/run.rs`, `crates/ui/src/lib.rs` and
   `crates/platform/src/lib.rs`; and a new game's clean tools build with
   the template's profile, its wall time and its chain of longest units.
   Work out from the line counts what share of `shuyi-cli` stays above
   the cut: it bounds what an edit in `mcp.rs` can save. If that is under
   a quarter of its rebuild, stop: write the numbers in the notes and
   split nothing.
7. **Pick the cut.** Map the edges again, and weigh two:
   - the contract over `shuyi-ui` and `shuyi-platform` (this *Scope*'s):
     an edit in `mcp`, `export`, `web` or `bench` no longer rebuilds the
     operations, and an edit in `shuyi-ui` still rebuilds both crates;
   - a lower crate that uses `shuyi-assets` at most: an edit in
     `shuyi-ui` or `shuyi-platform` no longer rebuilds it, but an edit in
     `mcp` still rebuilds the operations that run a game. Counted per
     file, about 37,000 of the lines name no other engine crate (the
     audit of 2026-12-22), but that ignores their edges to each other:
     most of `export` takes `GameTools`; `app_info` and `export` use
     `contract::target`'s types, whose module uses `shuyi_ui`; and
     `project`'s `Scale` is a `shuyi_ui` type.

   Take the second only if a quarter of the non-test lines can really
   move; otherwise the first. The ADR says which, and the numbers.
8. Break the edges of *Context*'s table. The session tools' types
   (`EventsOutput`, `FramePngInput`, `StartInput`, `StepInput` and the
   rest that `op_schemas` imports) move into `contract::session`, and
   `mcp` imports them from there, or `op_schemas` moves up: whichever
   keeps the printed schemas unchanged.
9. Create the crate with the workspace's package fields and `[lints]
   workspace = true`. Move its dependencies over from
   `crates/cli/Cargo.toml` with their comments, and its features (`toy`,
   `jis`, `corners`). `git mv` the modules. Rewrite `crate::` paths that
   now cross the line.
10. In `crates/cli/src/lib.rs`, re-export every moved public module at
    its old path. Build the template's game (`shuyi new` in the gates) and
    the toy example. Every `shuyi_cli::` path in *Context* must compile
    unchanged.
11. Update `tools/layers.ron`, the `xtask` dependency (`shuyi_cli::worktrees`
    stays in `shuyi-cli`), `shuyi-embed`'s `build.rs` if it writes into
    `shuyi-cli`'s folder, and `crates/cli/Cargo.toml`'s description.
    Replace the duplicated `temp_dir` and `temp_repo` helpers in
    `shuyi-cli` and `shuyi-contract` with one helper per crate.
12. Take step 6's measures again, and put before and after in the
    completion notes, with what got slower. Run `cargo xtask check-sizes
    --write` to record the two crates' new budgets. Write the ADR.

## Acceptance criteria

- [ ] `cargo xtask check-sizes` passes on the branch, and
      `tools/size-budget.ron` lists every non-test `.rs` file over 1,500
      lines and every crate.
- [ ] Adding 20 lines to a listed file, or 1,600 lines to a new non-test
      file, fails it with the file, its count and its number (a test in
      `sizes.rs`).
- [ ] A file at exactly 1,500 lines with no entry passes. A listed file
      cut to 1,500 lines fails as stale. A crate 3 % under its budget
      fails with the number to write. One 1 % under passes.
- [ ] `--write` lowers numbers and removes stale entries, and never
      raises a number (a test).
- [ ] A test file (`tests/`, `tests.rs`, `*_tests.rs`, `benches/`) of any
      length passes.
- [ ] CI's `tickets` job and `cargo xtask gates --fast` run the check.
- [ ] (The contract crate.) The notes give step 6's numbers before any
      move, and after; or, if they said stop, the numbers and why nothing
      was split, and the criteria below are dropped.
- [ ] (The contract crate.) `cargo tree -p shuyi-contract` has no
      `shuyi-cli`, and `cargo xtask check-layers` passes with its new line.
- [ ] (The contract crate.) The template's game, the toy example and the
      game's paths listed in *Context* compile with no edit, or each break
      has a `Breaking:` line.
- [ ] (The contract crate.) `shuyi --help`, `shuyi mcp`, `shuyi export`,
      `shuyi bake`, `shuyi verify --complete` and `cargo xtask
      trim-targets` behave as before (their existing tests pass
      unchanged).
- [ ] (The contract crate.) The ADR is written and listed in
      `docs/adr/README.md`.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit (`crates/xtask/src/sizes/tests.rs`): counting over a fixture tree
  with test and non-test files; each failure (over, stale, more than 2 %
  under, missing file); `--write` only lowering; the crate grouping.
- Integration (the contract crate): the existing tests of `shuyi-cli`,
  now split across the two crates, pass with only their import paths
  changed. The template game's `tests/it` builds and passes in the gates.
- A layers test (the contract crate): `check-layers` fails a
  `shuyi-contract` that depends on `shuyi-cli` (the existing layers check,
  with the new line).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

---
id: "3943"
title: "A new game's tools reuse its test build, and CI's templates job holds it"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-12
---

# 3943 — A new game's tools reuse its test build, and CI's templates job holds it

## Context

3932 gave `shuyi.ron`'s `game` part a `workspace` field: `shuyi` builds
and runs the tool program from the cargo workspace's `Cargo.toml` with no
`-p`, so cargo turns on each crate's features as `cargo test --workspace`
does, and reuses its crates. Built with `-p`, the engine's hello-grid
compiled 60 of its 194 units again after the workspace's test build
(Windows, 2026-12-11).

A game made by `shuyi new` is a workspace of its own
(`templates/shuyi-default/base/Cargo.toml.tmpl`, `members =
["crates/*"]`) whose `shuyi.ron` names `game: (package: "{{crate_name}}",
example: "tools", features: ["tools"])` without `workspace`. Its `cargo
test --workspace` and its first `cargo shuyi` call (or the MCP server's
`start`) then compile the crates they share twice, once per feature set,
as hello-grid did.

## Nick input

None.

## Scope

**In:**
- Measure, in a game made by `shuyi new`, the units `cargo shuyi check`
  compiles after `cargo test --workspace --no-run` (`--message-format
  json`, `"fresh": false`), with and without `workspace: "."`.
- If it compiles fewer, set `workspace: "."` in the template's
  `shuyi.ron` (and the stages' and the door's), and in the tutorial's
  steps that copy it.
- A test over a new game: its tools' build compiles no unit its
  workspace's test build has (as 3932's
  `the_workspaces_games_build_their_tools_from_its_test_build`).

**Out (do not do):**
- The engine's own examples (3932).
- The game's `shuyi.ron` (a game PR, after the pin moves).

**Estimated size:** about 120 lines (template 20, test 60, docs 40).

## Implementation steps

1. Make a game with `shuyi new`, and measure both builds.
2. Set the field in the templates, and write the test.
3. Update the book's line on `workspace` and the `shuyi-new-game` skill.

## Acceptance criteria

- [x] A new game's tools build compiles no unit its `cargo test
      --workspace` built (the test), or the notes say why the field stays
      off.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a new game's two builds compared, unit by unit.

## Completion notes

**Measured** (Windows, 2026-12-12) on a grid game from `shuyi new
--template grid` (two members, the game and its rules), in its own
target folder: `cargo test --workspace --no-run` compiled 200 units;
after it, the tools built with `-p demo --example tools --features
tools` compiled 0 of 192, and from the workspace's manifest 0 of 192.
`cargo shuyi check` then took 0.8 s and compiled nothing.

**Why the field stays off.** The template's game crate dev-depends on
itself with `features = ["tools"]` (its tests drive the tools), so the
workspace's test build already turns on every feature the tools need,
for the game and the crates it shares. Hello-grid had no such edge,
which is why 3932 needed `workspace`. Setting it here would gain nothing,
and would also need the template's `cargo shuyi` alias (`.cargo/config.toml`,
`run -q -p <crate> --example tools …`) to drop its `-p`, or the alias's
build and the MCP server's would differ instead.

**Deviations.**
- The ticket assumed the two builds differ; they don't, so neither the
  template's `shuyi.ron` nor the tutorial's steps change.
- The ticket didn't name the alias: `cargo shuyi` builds the tools
  itself, before `shuyi.ron`'s `game` is read. The guard checks both.
- The guard is `cargo xtask tools-reuse <game>`
  (`crates/xtask/src/tools_reuse.rs`), run by CI's `templates` job on the
  grid and the blank games after their tests, rather than a test in
  `crates/cli/tests/it/builds.rs`: that job already makes and tests a new
  game, so the check builds nothing more than xtask. It fails on a unit
  either build has that the test build hasn't, and on any unit compiled
  again; with `shuyi/script` added to the game's `features` it named 50
  units outside the test build and 51 compiled again. Not in the local
  `gates` list: the local templates gates build with
  `CARGO_INCREMENTAL=0` in a target of their own, which the check would
  need passed through; CI runs it.

Book: `tools-for-agents.md`, the paragraph on `workspace`, says a new game
needs none and why.
Skills: none, no schema, template, format or problem code changed.
No break.
Nick input: none.
Follow-ups: none

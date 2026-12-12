---
id: "3943"
title: "A new game builds its tool program from its workspace, so cargo shuyi reuses what cargo test built"
type: infra
milestone: After MVP
model: sonnet-5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3943 — A new game builds its tool program from its workspace, so cargo shuyi reuses what cargo test built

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

- [ ] A new game's tools build compiles no unit its `cargo test
      --workspace` built (the test), or the notes say why the field stays
      off.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: a new game's two builds compared, unit by unit.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

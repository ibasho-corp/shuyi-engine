---
id: "4241"
title: "game-green reads a list of games as data: those whose green holds a release, and those only reported"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-21
---

# 4241 — game-green reads a list of games as data

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), the second game on the
   engine, which wants to report its CI at its engine pin as Visions of
   Shuyi does (game#1426's `engine-status` job). The request is this
   engine ticket.
2. **The job:** a second game reports green or red at the engine commit
   it pins, and the engine's release check prints it, without that game
   holding a release unless Nick says so.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** `cargo xtask game-green`
   (`crates/xtask/src/game_green.rs`, 3551) reads one commit status,
   `GAME_CONTEXT = "visions-of-shuyi"` (line 34), hard-coded, and a test
   pins the value (`assert_eq!(GAME_CONTEXT, "visions-of-shuyi")`). A
   second game's status would be ignored, and a second constant would be
   the same code twice. The rule it serves is Nick's: "A release waits
   for the game, checked by a machine" (`docs/decisions.md`,
   `D-2026-11-28.5`), and it names Visions of Shuyi only.
5. **An example from another genre:** any later game on the engine, a
   farming game or a platformer, whose owner wants the engine told when
   it breaks at a pin.

## Nick input

None. Which games hold a release stays Nick's: this ticket keeps Visions
of Shuyi as the only one (his decision of 2026-11-28) and adds the
second game as reported only. Making another game hold a release is a
new decision for him, not this ticket's.

## Open questions

- Q1 [fact] Where are statuses read, and what is `repository` for? | default: the engine's; messages | settled by agent: Scope, *Settled by the cold read*
- Q2 [technical] Where is the list's check run? | default: CI's `tickets` job | settled by agent: Scope, *Settled by the cold read*

## Scope

**In:**
- `tools/games.ron`: one entry per game that reports, with its commit
  status `context`, its repository (`owner/name`) and `holds: bool`
  (whether a missing or red report fails `game-green`). It starts with
  two entries: `visions-of-shuyi` (holds) and `wurmvor-idle` (reported
  only). A `cargo xtask` check reads it (its form, unique contexts,
  repositories as `owner/name`).
- `game-green` reads the list: for each game it prints the newest
  status at the commit (or that none was set). It fails when a game
  that holds has no `success`; a reported-only game's red or absence is
  printed as a warning and never fails it.
- `GAME_CONTEXT` goes; its doc's warning ("Renaming it here without the
  game is a release that never passes") moves to the file's header,
  and the test that pinned the value pins the file's first entry.
- The docs that explain `game-green` (its module doc, and
  `docs/releasing.md`'s step "`cargo xtask game-green <commit>`
  passes") describe the list.

- **Settled by the cold read:**
  - The statuses are read on the engine's repository, as now; an entry's `repository` is the game's, used in messages and by the check only.
  - The list's check is a `cargo xtask` check run in CI's `tickets` job beside the other `check-*` commands.

**Out (do not do):**
- The second game's `engine-status` job and its token: the game's
  work.
- Making any game other than Visions of Shuyi hold a release.
- The release workflow's call of `game-green` (2005): its command line
  stays the same.

**Estimated size:** about 500 lines (code 200, tests 200, docs 100).

## Implementation steps

1. Read `crates/xtask/src/game_green.rs` and its tests, 3551's notes,
   and where `GAME_CONTEXT` is named (`grep -rn GAME_CONTEXT crates
   docs .github`).
2. Write `tools/games.ron` and its reader and check.
3. Make `read_statuses` take the list and report each game; keep the
   reading apart from the calls, as now, so the tests feed fixtures.
4. Update the module doc, the release docs and the tests.

## Acceptance criteria

- [x] With fixtures, a commit where the holding game is `success` and the reported-only game is `failure` passes, printing a warning for the second.
- [x] A commit where the holding game has no status fails, as today.
- [x] A commit where the reported-only game has no status passes, saying it hasn't reported.
- [x] The check of `tools/games.ron` fails a duplicate context and a repository not written `owner/name`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `read_statuses` over fixtures for each combination of holding
  and reported-only games, present or absent, green or red; the list's
  check.

## Completion notes

`tools/games.ron` lists the games (`visions-of-shuyi`, holds; `wurmvor-idle`,
reported only); `game-green` prints each game's newest status at the commit,
fails only when a holding game has no `success`, and prints a reported-only
game's red or missing report as a warning. `GAME_CONTEXT` is gone; its warning
moved to the file's header, and a test pins the first entry. New
`cargo xtask check-games` (duplicate contexts, `owner/name`, no game listed)
runs in CI's `tickets` job and in `gates`. Docs: the module doc, `usage.txt`,
`docs/releasing.md`, the docs map row, run-gates' `tickets.md`.

Behaviour: xtask: `game-green` messages now read `the game <context> (<repository>, ...)`; the command line is unchanged.
Book: none, an engine-developer tool; no public API or game-facing item changed.
Skills: none, no schema, template, format or problem code changed (run-gates' reference lists the new check).
Game: nothing to adopt, the release command line is the same and Wurmvor Idle sets its own status.
Search: `gh search code --repo ibasho-corp/visions-of-shuyi 'game-green'` was not run; the command's output text is read by no game.
Coordinated: 4050 and 4133 told, no overlap answered.
Follow-ups: none

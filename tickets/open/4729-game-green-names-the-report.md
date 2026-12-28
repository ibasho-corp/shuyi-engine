---
id: "4729"
title: "`cargo xtask game-green` says how a game reports today when it has no report"
type: bug
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4729 — game-green names the report

## Context

Found while releasing 0.1.1 (4727). `cargo xtask game-green <commit>` fails
when a game that holds a release has no status on the commit, and says
"move its pin here and let its CI pass"
(`crates/xtask/src/game_green.rs`, `Err(format!(… "it hasn't reported on
this commit" …))`). Since game#1766 Visions of Shuyi builds on released
versions and moves no pin: its report on an unreleased commit is a
workflow started by hand. [`docs/releasing.md`](../../docs/releasing.md)'s
*Before a release*, step 2, says how.

## Nick input

None.

## Scope

**In:**
- The message says to start the game's report on this commit, and names
  `docs/releasing.md`, *Before a release*, step 2. The test
  `a_holding_game_with_no_status_fails` holds the new words.
- The comment at the head of `tools/games.ron`, which names game#1426's
  `engine-status` job as what writes the status.

**Out (do not do):**
- What `game-green` accepts, and which games hold a release.

## Implementation steps

1. Change the message and its test.
2. Change the comment in `tools/games.ron`.

## Acceptance criteria

- [ ] No text under `crates/xtask/src/` tells a game to move its pin for a release.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `a_holding_game_with_no_status_fails` with the new words.

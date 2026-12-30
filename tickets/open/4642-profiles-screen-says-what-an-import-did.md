---
id: "4642"
title: "The profiles screen says what the game's import screen did"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4642 — The profiles screen says what an import did

## Context

A request from the game (game#1415), found while doing 3254. 3254 gave
`ProfilesScreen` an opt-in import action that pushes the game's own import
screen (`ProfilesScreen::importing`,
`crates/ui/src/screens/profiles.rs`). The game's wrapper of this screen
then shows that screen's outcome ("imported 3 saves") in the message line
under the panel, until the cursor moves. The engine's screen has no way to
be told it, so the game would keep its wrapper for this one line.

## Nick input

None.

## Scope

**In:**
- A way for the screen an import pushed to hand back a line for the
  profiles screen to show (a `ScreenResult` it takes in `uncovered`, or a
  method), cleared as the export notice is.
- The `shuyi-screen` skill and the book's *Saves and settings* page.

**Out (do not do):**
- The import screen itself: it stays the game's.

## Implementation steps

1. A public result type (`#[non_exhaustive]`, with a constructor,
   ADR-0039) and `Screen::uncovered` on `ProfilesScreen`.
2. Show it under the panel, after the screen's own message and before the
   export notice; clear it on a cursor move.

## Acceptance criteria

- [ ] A pushed screen that pops with the result shows its line under the
      panel, and moving the cursor clears it.
- [ ] A screen that pops with nothing changes nothing.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the screen on the headless harness, with a screen that pops with
  the result.

## Completion notes

*(Filled in by the session that completes the ticket.)*

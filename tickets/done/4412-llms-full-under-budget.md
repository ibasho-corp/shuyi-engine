---
id: "4412"
title: "llms-full.txt is over its budget on main, so every pull request fails site: Learn is shortened"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
---

# 4412 — llms-full.txt is over its budget on main

## Context

`cargo xtask llms` fails CI's `site` job when `llms-full.txt` passes
`FULL_BUDGET_BYTES`, 400,000 bytes (ADR-0197). #1211 (4132) and #1224
(3811) each fitted on their own base and went over together: `main` at
`d2755afa8` built 400,800 bytes, so `main`'s `site` job and every open pull
request's failed, and the website couldn't publish from `main`.

The class is a text budget broken by two pull requests merged side by side.
2876, 2886 and 2895 fixed earlier cases. The lasting fix is 3989, which is
open and not worked here.

## Nick input

None.

## Scope

**In:**
- Shorten the book's chapters that go into `llms-full.txt`, to at least
  6,000 bytes under the budget, losing no fact, code example or heading.

**Out (do not do):**
- Raising the budget, or changing how a budget is checked (3989).
- The pages open pull requests are editing: `games-and-screens.md`,
  `saves-and-settings.md`, and the pages on languages and dialogue.

## Implementation steps

1. Cut wordiness and repeated text from the longest chapters, the quick
   checks' answers included.
2. Measure with the `site` job's command.

## Acceptance criteria

- [x] `llms-full.txt` is at least 6,000 bytes under 400,000: it is 393,046.
- [x] No heading, snippet or code block of a chapter is removed.
- [x] `check-book`, `check-context`, `check-links`, `docs-rules` and `gates --fast` pass.

## Tests required

- None: text only. The `site` job measures the file.

## Completion notes

Shortened eight chapters of the book: actions, assets and formats, the frame
and skins, the quick start, rules as commands, targets and export, testing,
and tools for agents. `llms-full.txt` went from 400,800 bytes to 393,046.
It is still inside the 20,000-byte margin, so the command warns.

Coordinated: no peers (no live session was working an open ticket of this repository)

Follow-ups: none (3989 is already written)

Guard: none, a merge race can't be stopped before the merge (decision of 2026-11-28); `cargo xtask llms` fails when the file is over its budget, and 3989 makes it fail only the pull request that grew the text

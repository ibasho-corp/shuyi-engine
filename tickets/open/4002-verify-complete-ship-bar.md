---
id: "4002"
title: "`shuyi verify --complete`: a game's completeness bar as a `ship:` section in `play.ron`, each item checked through the contract"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4002 — verify --complete

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

An agent working unattended for hours needs a done bar it can check
itself; the Reddit run's prompt had a 17-point Definition of Done.
`play.ron` (3475) already names a game's loop, how it is won and lost,
and scenarios (`verify --guide` reads the controls from the game's
keymap, not `play.ron`); the template's `play.ron` has one
scenario, "the title opens". This extends that schema; it adds no
second file.

## Nick input

`None.`

## Scope

**In:**
- A `ship:` section in `play.ron` listing the parts a game must have:
  a reachable title, menus by Confirm, pause, settings with rebinding,
  HUD values in the scene, win, lose and restart, at least N levels,
  music and sound cues in `audio.ron`, credits, no placeholder text
  (`{{`, `TODO`), and a web export that builds.
- Each item read through the contract (scene, events, screens, assets),
  never the game's source.
- `verify --complete` answers item by item, each failure with a
  problem code that `explain` describes; on MCP too.
- The template's `play.ron` gets the bar, commented.

**Out (do not do):**
- Judging the look (4003). Measuring fun.

**Estimated size:** about 900 lines (code 400, tests 300, docs 200).

## Implementation steps

1. Extend the `play.ron` schema and `crates/cli/src/contract/verify.rs`.
2. Add the problem codes and their explain texts.
3. Add the bar to the template, a Learn page section, and the shuyi-test skill's section.

## Acceptance criteria

- [ ] On a fresh `shuyi new` game it lists exactly the missing items.
- [ ] Each failure has a problem code that `explain` describes (the problem-code table test).
- [ ] The schema change is additive: an old `play.ron` without `ship:` still verifies.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

Contract tests on fixture games; the problem-code table test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

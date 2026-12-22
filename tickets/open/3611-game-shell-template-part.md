---
id: "3611"
title: "The rest of the game shell: Continue and save slots on a new game's title, level to level with checkpoints, and loading, death and victory screens, in one look"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["4083", "4103", "3276"]
nick_input: none
completed:
---

# 3611 — The rest of the game shell

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The brief the sprint answers asks for each of these screens, and the
Reddit run made all of them. 4083 gives a new game its title menu, its
pause, its options, key bindings and credits, and the end of a run, all
worked by the mouse and the keys. 3276 plans save slots. No part puts the
rest together, so an agent rebuilds it each time or skips it.

Nothing yet owns going from one level to the next: this part does.

## Nick input

`None.`

## Scope

**In:**
- A `shell` part in `templates/shuyi-default` that any stage composes
  with, built on 4083's title and screens and styled by 4103's look.
- The title gains Continue, disabled with no save. A save that fails to
  read starts New and logs a problem, never a crash (3276's slots).
- The options rows a new game starts with: volumes, key bindings, reduced
  motion, and the window's mode and size where `ctx.platform` allows
  (ADR-0060, never `cfg!`). The engine saves them (`Ctx::change_settings`).
- Level to level: an ordered list of levels in RON, a checkpoint at
  each level's start, and the engine's `LevelSelect` (4123) over that
  list, which keeps the levels won. The part writes no level select of
  its own.
- Loading, death (retry from the checkpoint) and victory screens.
- A `play.ron` scenario for each menu path it adds.
- **Either order with 2878:** if 2878 is done, the victory screen opens
  through the select's ending, and the level list's file names are its
  ids. If not, 2878 does that here when it lands.
- **Either order with 4085:** if 4085 is done, the template's title tests
  are in `tests/title.rs`: this part's title replaces that file with its
  own tests; if not, 4085 makes the file, and this part brings its own.
- **Either order with 3827:** if 3827 is done, the title and each level
  cue its tunes; if not, 3827 does.

**Out (do not do):**
- Cloud saves. Achievements. A game's own story screens.
- The title menu itself, the pause, Options, Key bindings and the credits
  screen: 4083 and 3201.

**Estimated size:** about 1,000 lines (code 450, tests 300, docs 250).

**Split:** past 1,000 lines, split off level to level and level select into a new ticket.

## Implementation steps

1. Write the part under `templates/shuyi-default` and its answer in `template.ron`.
2. Wire Continue and the checkpoints to 3276's slots, with a corrupt-save test.
3. Add the level list, and compose `LevelSelect` with it and the part's checkpoints.
4. Add `play.ron` scenarios: Continue resumes, a level leads to the next, a death retries, the last win shows victory. A scenario runs one session, so settings that survive a restart are tested by an integration test in the template that runs two sessions over one `Storage`.
5. Update `docs/templates.md` and the shuyi-new-game skill.

## Acceptance criteria

- [ ] `shuyi verify` passes every menu-path scenario on desktop and the web.
- [ ] Continue is disabled with no save, and resumes the saved level with one.
- [ ] A truncated save file starts New and logs a warning.
- [ ] Window settings are hidden on a target whose profile has no window.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The template's CI; `play.ron` scenarios; a corrupt-save unit test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

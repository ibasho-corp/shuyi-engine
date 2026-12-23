---
id: "3611"
title: "The rest of the game shell: Continue and Load on a new game's title, level to level with checkpoints, and loading, death and victory screens, in one look"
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
worked by the mouse and the keys. 3276 makes the save slots, the autosave
and the slots screen, in the engine. No part puts the rest together, so
an agent rebuilds it each time or skips it.

Nothing yet owns Continue on the title, nor going from one level to the
next: this part does.

Amended 2026-12-22 (audit): this ticket alone owns Continue and Load on
the title, shown only when a slot exists, and the options rows, which
4083 wires, are out.

## Nick input

`None.`

## Scope

**In:**
- A `shell` part in `templates/shuyi-default` that any stage composes
  with, built on 4083's title and screens and styled by 4103's look.
- 4083's engine title screen gains two rows, Continue and Load. Both show
  only when a slot exists, as its Quit row shows only where the platform
  can quit. Continue loads 3276's `SaveSlots::newest()`, and Load opens
  its `SaveSlotsScreen`. The rows are engine code: the part only hands
  the title its slots. A save that fails to read starts New and logs a
  problem, never a crash.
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
- The title menu itself, the pause, Options and its rows, Key bindings
  and the credits screen: 4083 and 3201. `OptionsScreen` already leaves
  out Fullscreen where the platform has no window.

**Estimated size:** about 900 lines (code 400, tests 270, docs 230).

**Split:** past 1,000 lines, split off level to level and level select into a new ticket.

## Implementation steps

1. Write the part under `templates/shuyi-default` and its answer in `template.ron`.
2. Add the Continue and Load rows to the engine's title screen, and wire them and the checkpoints to 3276's slots, with a corrupt-save test.
3. Add the level list, and compose `LevelSelect` with it and the part's checkpoints.
4. Add `play.ron` scenarios: Continue resumes, a level leads to the next, a death retries, the last win shows victory. A scenario runs one session, so Continue after a restart is tested by an integration test in the template that runs two sessions over one `Storage`.
5. Update `docs/templates.md` and the shuyi-new-game skill.

## Acceptance criteria

- [ ] `shuyi verify` passes every menu-path scenario on desktop and the web.
- [ ] With no slot the title shows neither Continue nor Load. With one, Continue resumes the saved level at its checkpoint, after a restart too, and Load opens the slots screen.
- [ ] A truncated save file starts New and logs a warning.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

The template's CI; `play.ron` scenarios; a corrupt-save unit test.

## Completion notes

*(Filled in by the session that completes the ticket.)*

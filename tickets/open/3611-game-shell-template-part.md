---
id: "3611"
title: "The game shell template part: a title with New, Continue, Settings, Credits and Quit, settings that persist, save slots, level to level, and loading, death, victory and credits screens"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["4103", "3201", "3276", "4123"]
nick_input: none
completed:
---

# 3611 — The game shell template part

## Context

Part of the sprint of 2026-12-15 (`docs/ROADMAP.md`, *The sprint of 2026-12-15*; [decision of 2026-12-14](../../docs/decisions.md#2026-12-14-a-one-week-sprint-toward-agent-made-games-that-look-finished)).

The brief the sprint answers asks for each of these screens, and the
Reddit run made all of them. Shuyi has the pieces (pause and run-end
3275, save bundles 2138, the Options screen, mouse menus 2405, credits
3201) and 3276 plans save slots, but no part puts them together, so an
agent rebuilds the shell each time or skips it.

Nothing yet owns going from one level to the next: this part does.

## Nick input

`None.`

## Scope

**In:**
- A `shell` part in `templates/shuyi-default` that any stage composes
  with, styled by 4103's look.
- The title: Continue disabled with no save; a save that fails to read
  starts New and logs a problem, never a crash (3276's slots).
- Settings persisted the engine's way: `Ctx::change_settings`, saved
  under the `Storage` key `SETTINGS_KEY` (`crates/ui/src/settings.rs`):
  volumes,
  window mode and size where `ctx.platform` allows (ADR-0060, never
  `cfg!`), key bindings, reduced motion.
- Level to level: an ordered list of levels in RON, a checkpoint at
  each level's start, and the engine's `LevelSelect` (4123) over that
  list, which keeps the furthest level reached. The part writes no
  level select of its own.
- Loading, death (retry from the checkpoint), victory and credits
  (3201) screens.
- A `play.ron` scenario for each menu path.
- **Either order with 3827:** if 3827 is done, the title and each level
  cue its tunes; if not, 3827 does.

**Out (do not do):**
- Cloud saves. Achievements. A game's own story screens.

**Estimated size:** about 1,300 lines (code 600, tests 350, docs 350).

**Split:** past 1,000 lines, split off level to level and level select into a new ticket.

## Implementation steps

1. Write the part under `templates/shuyi-default` and its answer in `template.ron`.
2. Wire Continue and the checkpoints to 3276's slots, with a corrupt-save test.
3. Add the level list, and compose `LevelSelect` with it and the part's checkpoints.
4. Add `play.ron` scenarios: New starts, Continue resumes, Credits roll, Quit exits. A scenario runs one session, so settings that survive a restart are tested by an integration test in the template that runs two sessions over one `Storage`.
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

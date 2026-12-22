---
id: "3283"
title: "The panel look hook sees the player's settings"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3283 — The panel look hook sees the player's settings

## Context

1. **The game ticket:** game#1450
   (<https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1450-the-engines-boxes-read-the-window-look-from-the-settings.md>),
   filed by game#1381 / game#1433 on 2026-12-02, which framed every
   engine box through 3280's hook.
2. **The job in one sentence:** a game draws the engine's boxes in its
   picture frames only when the player's settings say so (a "window look:
   pictures / lines" option), and in the engine's lines otherwise.
3. **No friction review:** a gap in 3280's hook, found the day it was
   used. `GameData::panel_look(&self, kind, look)` (3280, ADR-0176) gets
   the game's data and nothing else, while the player's settings live in
   `Ctx` (`Ctx::settings`, engine pin `81ff016`). The game works round it
   with a copy of its option in its `GameData` (a `Cell<bool>`) that each
   of its skins refreshes before it draws an engine screen or widget
   (`frames::sync`), marked `engine-friction: engine#3283`. A screen the
   engine opens with no skin of the game's in between (the layout picker
   from the first-key hook) sees whatever was copied last.
4. **The generic shape:** the hook gets the settings: the look of a box
   can depend on an option the player picked, as a theme does
   (`GameData::theme_def(theme)` is handed the theme).
5. **An example from a game that isn't tactics:** a visual novel whose
   options offer "classic text box / framed text box", or a farming game
   with a high-contrast option that drops its wooden frames.

## Nick input

None.

## Scope

**In:**
- `Ctx::panel_look(kind, look)` hands the game its settings with the
  kind and the look: a new defaulted `GameData` method taking
  `&Settings<Self::Settings>` (for example
  `panel_look_with(&self, settings, kind, look)`, its default calling
  `panel_look`), or the shape the review picks, additive under ADR-0039
  so a game that implements today's `panel_look` keeps working.
- Its doc, ADR-0176's note, the book's *The frame and skins* line on the
  hook, and the toy's framed panel using a setting.

**Out (do not do):**
- Any other hook, or settings in other `GameData` methods.
- The game's change (game#1450 deletes its copy once the pin passes
  this).

**API:** additive. If it breaks, a `Breaking:` line in the completion
notes. The game's PR that moves the pin (game#1450) follows this one.

## Implementation steps

1. The new defaulted method and `Ctx::panel_look` calling it with
   `&self.settings`.
2. A test: a toy game whose hook frames a box only when a setting says
   so, the setting changed through `change_settings`, the next paint
   framed or not with nothing else done.
3. Docs: the method, ADR-0176's note, the book.

## Acceptance criteria

- [ ] A game's hook reads the settings: changing a setting changes the
      next paint of an engine box, with no copy kept by the game (a test).
- [ ] A game that implements only `panel_look` draws as before (its
      tests unchanged).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the default calls `panel_look`; the settings reach the hook.
- Snapshot / integration: the toy's box framed by a setting.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:`
line: what now fails if the problem comes back, or `Guard: none, <why>`.)*

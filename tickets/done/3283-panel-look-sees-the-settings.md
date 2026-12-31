---
id: "3283"
title: "The panel look hook sees the player's settings"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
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
3. **No friction review:** found the day 3280's hook was used.
   `GameData::panel_look(&self, kind, look)` (3280, ADR-0176) gets the
   game's data and nothing else, while the player's settings live in
   `Ctx`. The game keeps a copy of its option in its `GameData` (a
   `Cell<bool>`) that its skins refresh before they draw an engine screen
   or widget (`frames::sync`), marked `engine-friction: engine#3283`.
4. **The engine already has the way.** `GameData::apply_settings(&mut
   self, now, before)` (`crates/ui/src/ctx.rs`) hands every change of the
   settings to the game's data: `load_settings` calls it with `before`
   `None`, and `preview_settings` calls it, which `change_settings`,
   `restore_settings` and `preview_volume` go through. So a game keeps the
   option there and reads it in `panel_look`. It holds for a screen the
   engine opens with no skin of the game's in between, since the value is
   set when the settings load. As the audit read the game on 2026-12-22,
   it already implements this hook for its map's look (the worker checks).
   What is missing is that no doc of `panel_look` says so.
5. **An example from a game that isn't tactics:** a visual novel whose
   options offer "classic text box / framed text box", or a farming game
   with a high-contrast option that drops its wooden frames.

Amended 2026-12-22 (audit): no second hook is needed, since
`apply_settings` already hands the game its settings; this ticket is now
the doc sentence and the test that shows the way.

## Nick input

None.

## Scope

**In:**
- One sentence in the doc of `GameData::panel_look`: to follow a setting,
  keep it in `apply_settings`. It also says that a value from outside the
  settings (the game's skin set, say) is read in `panel_look` itself, not
  kept in a copy. The same sentence may go on `nine_slice`, `key_caps` and
  `blank_cell`, and in ADR-0176's note.
- The book's *The frame and skins* line on the hook says it too.
- A test with today's API, and the toy's framed panel following a setting.

**Out (do not do):**
- A second hook that takes the settings (`panel_look_with`, say), or
  settings in other `GameData` methods.
- The game's change. game#1450 was written for a new method: the
  completion notes say that it needs no engine change, only its option
  kept in its `apply_settings`, starting at the setting's default until
  the profile's settings load, and `frames::sync` gone.

**API:** none; docs and a test.

## Implementation steps

1. A test: a toy game whose `apply_settings` stores a flag and whose
   `panel_look` frames a box only when it is set; the setting changed
   through `change_settings`, the next paint framed or not with nothing
   else done; and the same from settings loaded from storage.
2. Docs: `panel_look`'s sentence, ADR-0176's note, the book.

## Acceptance criteria

- [x] With `apply_settings` keeping the flag, changing the setting changes
      the next paint of an engine box, and a saved setting is framed on
      the first paint after the load (tests).
- [x] The doc of `GameData::panel_look` names `apply_settings`.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the flag kept by `apply_settings` reaches `panel_look`, after a
  change and after a load.
- Snapshot / integration: the toy's box framed by a setting.

## Completion notes

`GameData::panel_look`'s doc and the book's paragraph on the hook now say
to keep a setting in `apply_settings` and to read any other value in the
hook. The toy gained the hook `framed_when_fast`, and a test paints the
options screen before and after `change_settings` and after a load from
storage. The test is in the options skin's tests, where the painting is.

Deviations:

- ADR-0176 is unchanged: an accepted ADR isn't edited.
- The sentence is on `panel_look` only, not also on `nine_slice`,
  `key_caps` and `blank_cell` (the Scope left it open).
- The toy's flag is its existing record of what `apply_settings` was
  handed (`Toy::applied`), not a new field.

The game, as read on 2026-12-30, already implements `apply_settings`
(`crates/ui/src/screen.rs`) and keeps `windows_framed` there.

Game: game#1450 needs no engine change, though it was written for a new
settings-taking method: keep the option in the game's `apply_settings`,
starting at the setting's default until the profile's settings load, and
delete `frames::sync`.

Skills: none, no schema, template, format or problem code changed.

Guides: none, no direction, module or move added.

`site/content/learn/book/frame-and-skins.md` is also changed by 2329's
branch (a new section, apart from this paragraph).

Follow-ups: none

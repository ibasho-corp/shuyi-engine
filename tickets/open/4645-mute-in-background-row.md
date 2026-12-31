---
id: "4645"
title: "The player's Mute in background: a row in Options"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4645 — The player's Mute in background: a row in Options

## Context

A game says what it does while its window hasn't the focus with
`GameSettings::BACKGROUND`
([ADR-0077](../../docs/adr/0077-a-background-policy-in-the-games-settings-paused-or-muted-without-focus-applied-by-app.md),
3093): it may pause, and it may go silent. The player has no say. One
listens to the game's music while reading a guide in another window; the
next wants it quiet the moment they look away. ADR-0077 §1 left the
player's own setting to 3043, which now holds only the web's lost save:
its plan of the row is here, whole. The other half of that plan, fewer
frames in the background, is 4627.

A hidden web tab is not this row's: it suspends the game (3043), and the
sound is held whatever the row says.

## Nick input

None.

## Scope

**In:**
- `Settings::mute_in_background: bool` (`crates/ui/src/settings.rs`), whose
  default is the game's `GameSettings::BACKGROUND.audio ==
  BackgroundAudio::Mute`, so Restore defaults returns to it. Additive:
  `Settings` is made with its constructor.
- `App` (`crates/platform/src/app.rs`, `is_muted`) mutes while unfocused
  when the player's setting is on, in place of reading the game's policy.
  A policy a start sets (`Start::background`, a game on the short path)
  gives the setting's default there.
- `OptionRow::mute_in_background()` (`crates/ui/src/screens/options.rs`), a
  toggle through `preview_settings` like `OptionRow::fullscreen()`, with the
  text key `options.row.mute_in_background` ("Mute in background").
- The toy (`crates/ui/src/toy.rs`) shows the row after the sound volume.
- The setting is one field of the engine's saved record
  (`crates/ui/src/settings/saved.rs`, 4161). An older record loads the
  game's default. No game writes it.
- ADR-0077 §1 and §2 are amended (the `write-adr` skill). The book's
  `saves-and-settings.md` and `docs/platform-backends.md` say it.

**The saved form:** once the engine's own records are on the migration chain
(2110, or the ticket it leaves them to), the form raises its `VERSION` for
the field and adds a fixture. Before that, the field is in the form's first
version there.

**Either order with 2351:** if 2351 is done, the row's English goes in the
engine's built-in text; if not, in the toy's `en.ron`, and 2351 moves it.

**Either order with 3358:** if 3358 is done, a game paused and muted while
unfocused holds its audio with `Audio::suspend`, so the player's setting
decides that too, and 3358's tests keep holding; if not, 3358 checks the
row.

**Out (do not do):**
- Fewer frames in the background (4627).
- A row for whether the game pauses: that stays the game's.
- The web's hidden tab (3043).
- Turning the sound down in the background instead of off.

## Implementation steps

1. Read ADR-0077, `is_muted` and its callers in
   `crates/platform/src/app.rs`, and how 4630 added `show_frame_rate` (the
   same shape: a setting, a saved field, a row, a text key).
2. The setting, its default and the saved field, with a test of an older
   record.
3. `App` reads the setting; the start's policy gives its default.
4. The row, its key and the toy's text; the options' snapshots.
5. The ADR, the docs and the book.

## Acceptance criteria

- [ ] With the setting on, a game without the focus plays at volume 0, and
      at the player's volumes once the focus is back. With it off, it is
      heard throughout, whatever the game's policy says.
- [ ] A new player's setting is the game's policy, `Start::background`'s
      included, and Restore defaults returns to it.
- [ ] A settings record written before the change loads the game's default.
- [ ] The toy's Options shows the row after the sound volume, and it
      toggles.
- [ ] The saved form's clause and those with 2351 and 3358 are met.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the default under each policy; an older saved record.
- Integration (`App`, headless): the volumes without the focus, for the
  setting on and off and each policy.
- Snapshot: the toy's Options.

## Completion notes

*(Filled in by the session that completes the ticket.)*

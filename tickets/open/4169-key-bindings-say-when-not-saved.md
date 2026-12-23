---
id: "4169"
title: "The Key bindings screen says so when the new keys couldn't be saved, and every failed save of the engine's own is in the log"
type: bug
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4169 — Key bindings say when they weren't saved

## Context

Found by the audit of 2026-12-22, by reading the code.

A player changes their keys while the disk or the browser's storage is
full, and leaves the screen. `KeyBindingsScreen::leave`
(`crates/ui/src/screens/key_bindings.rs:983-991`) drops both storage
errors with `let _ =`, plays the usual sound and closes. The keys work
until the game quits, and the old ones are back at the next launch.
Nothing told the player, and nothing is in the log for a bug report.
The Options screen handles the same failure: it stays open and shows
`options.message.not_saved`
(`a_failed_save_keeps_the_change_says_so_and_stays`,
`crates/ui/src/screens/options/tests.rs:811`).

The other places that drop such an error lose little, and their docs say
the change lasts for the session, but none leaves a log line:

| Where | What is lost |
| ----- | ------------ |
| `screens/layout_picker.rs:154` | the layout is asked again |
| `game.rs:572` | the fullscreen setting |
| `screens/profiles.rs:523`, `:559` | which profile opens next |
| `screens/options.rs:1205` | Discard after another save |
| `tips.rs:48` | a tip shows again |

`Ctx::write_settings`, `set_layout_bindings`, `set_pad_bindings` and
`switch_profile` log nothing. `request_frame_cap` logs its own failure
(`ctx.rs:1887`), and so does the level select, which 4123 (its Q3) chose
to keep out of the player's sight. 4107 is about reads that fail.

## Nick input

None.

## Scope

**In:**
- **One private helper in `Ctx`** logs a failed write of the engine's own
  at `Warn`, category `Storage`, as `<key>: not saved: <error>`. It is
  called where the write happens: `write_settings`, one shared function
  for the two writes of `KEYBINDINGS_KEY`, and `Profiles::save`'s callers
  (`switch_profile`, `keep_profiles`). `request_frame_cap` stops logging
  its own, or the failure is there twice.
- **A repeated failure is logged once** until a write of that key works
  again, so a full disk doesn't fill the log.
- **`KeyBindingsScreen::leave`**: when either write fails, the screen
  stays open, plays `MenuSound::Denied` and shows the text of
  `options.message.not_saved`. A second Cancel leaves: the bindings then
  equal the ones in `Ctx`, so nothing is written again.
- **A game without that text key** (one with no Options screen) keeps
  today's behaviour, and has the log line. Ask `Lang::has` first, since
  `Ctx::text` panics in debug builds on a missing key. No new required
  key.
- The layout picker, the shortcut, the profile switch and Discard behave
  as today, and now leave the log line.
- `TipsSeen::mark` takes only a `Storage`, so it can't log. Leave it, and
  name it in the scan's list with that reason.

**Out (do not do):**
- A notice over any screen when saves don't work (4170 does it).
- A store whose read failed (4107), and what a shortcut saves (4168).

## Implementation steps

1. Add the helper and the shared `KEYBINDINGS_KEY` write in
   `crates/ui/src/ctx.rs`, with tests over
   `FaultyStorage::new().failing_writes()`.
2. Change `KeyBindingsScreen::leave`, and its module docs.
3. Write the source scan beside the one in
   `crates/ui/src/screens/tests.rs`: in `crates/ui/src`, outside tests,
   `let _ =` on one of the `Ctx` calls that give a `StorageError` or a
   `ProfileError` needs an entry in a list with its reason. Fill the list
   with the sites above.

## Acceptance criteria

- [ ] With a storage that can't be written, a rebound key and Cancel: the
      screen stays, shows the message and plays Denied; the key works; a
      second Cancel closes it.
- [ ] The same for a controller's button.
- [ ] In a game without `options.message.not_saved` the screen closes as
      today, with one log line and no panic.
- [ ] Each of these leaves exactly one `Warn` line naming its key: a
      settings change, a frame cap request, a rebinding, a layout picked,
      a profile switch. Ten failed settings changes in a row leave one.
- [ ] **Guard:** the source scan fails on a new `let _ = ctx.` of such a
      call that isn't in its list.
- [ ] The completion notes have a `Behaviour:` line.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s clippy and tests pass locally.

## Tests required

- Unit: the log lines in `ctx/tests.rs`; the screen's cases in
  `screens/key_bindings/tests.rs`; the scan.

## Completion notes

*(Filled in by the session that completes the ticket.)*

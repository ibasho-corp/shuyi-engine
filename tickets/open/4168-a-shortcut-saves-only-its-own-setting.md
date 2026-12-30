---
id: "4168"
title: "A setting saved by a shortcut never saves the Options screen's unkept changes with it, and Discard goes back to what is saved"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/ctx.rs", "crates/ui/src/settings.rs", "crates/ui/src/screens/options.rs", "crates/ui/src/game.rs"]
---

# 4168 — A shortcut saves only its own setting

## Context

Found by the audit of 2026-12-22, by reading the code.

The Options screen promises that a change "is saved only when the player
keeps it". Until then it is a preview, held in `Ctx::settings`, beside
`Ctx::stored_settings`, what the storage holds. But `Ctx::change_settings`
(`crates/ui/src/ctx.rs:1781-1789`) writes `self.settings.clone()`, so it
writes every unkept preview along with its own change.
`Game::toggle_fullscreen` (`crates/ui/src/game.rs:570`, the window's
fullscreen shortcut) and `Ctx::request_frame_cap` go through it.

**The input that shows it:** open Options, confirm *Restore defaults*,
press the fullscreen shortcut, close the window without answering "Keep
these changes?". Every default is now in the player's file. Answering
Discard rewrites the file correctly, so the loss needs the game to end, or
the profile to change, before the answer.

`choose_layout` (`ctx.rs:1726-1736`) already avoids this: it changes one
field of a copy of `stored_settings`. That fixed one caller, not the
function. The test `discard_after_another_save_puts_the_saved_settings_back_too`
(`crates/ui/src/screens/options/tests.rs:961`) says in a comment that the
shortcut saves "with the unkept speed left out", which is false, and it
reads the storage only after Discard, so it hides the fault.

**The screen's own copy adds two more faults.** `OptionsScreen` keeps
`opened_with`, the settings as it opened, for `changed()` and Discard:

- the shortcut alone makes `changed()` true, so leaving asks to keep
  changes the player didn't make there, and Discard switches the window
  back although the shortcut had saved it;
- after a profile switch, Discard wrote the old profile's settings into
  the new one (fixed by 4161, with a second copy taken).

## Nick input

None.

## Scope

**In:**
- **`change_settings` saves only what its closure changed.** It compares
  the live settings before and after the closure and puts each changed
  field on a copy of `stored_settings`, which it writes. The signature
  stays, and the closure still runs once, on the live settings, so a
  toggle gives the same value live and saved.
- **`Settings::with_changes(self, before, after)`**, private to the
  crate: the merge. It takes `Settings` apart field by field with no
  `..`, so a new field doesn't compile until the merge has it. `volumes`
  merges by group. `layout` stays as stored. `game`, the game's own part,
  merges whole, because `GameSettings` offers no finer way: say in
  `change_settings`' doc that a change of the game's own settings saves
  that part's previews too.
- **`request_frame_cap` and `toggle_fullscreen`** need no change of their
  own; test both.
- **The screen compares with what is saved.** `opened_with` goes.
  `changed()` compares `ctx.settings()` with `ctx.stored_settings` (the
  layout aside, as today), and Discard puts `stored_settings` back.
  `opened_unsaved`, for rows that aren't settings, stays and becomes an
  `Option`, which is then the first-frame flag.
- **A change that applied but couldn't be saved** (a full disk) now shows
  as changed the next time Options opens, so the player can try Keep
  again. That is wanted: test it.
- **From 4161 (done):** `opened_with` holds the profile it was taken in,
  and is taken again after a switch. That goes with `opened_with`, and the
  test `discard_after_a_profile_switch_leaves_each_profile_its_own_settings`
  stays green. `opened_unsaved` is taken again at a switch too: keep that.
- **Either order with 3062:** if 3062 is done, its `Game::set_fullscreen`
  is covered as it is, and its test of Discard expects the window to keep
  the mode the system set; if not, nothing to do (3062 writes it so).
- **Either order with 3519:** if 3519 is done, the module values it put in
  the `opened_with` snapshot are compared with the saved ones instead; if
  not, nothing to do (3519 does it).

**Out (do not do):**
- What a settings read that failed may write (4107).
- `preview_settings`, `keep_settings` and `restore_settings`: they keep
  their meaning.
- The saved form (4161).

## Implementation steps

1. Write the test of *Context*'s input first and see it fail.
2. Add `Settings::with_changes` with its property test.
3. Change `change_settings`. When the merged copy equals
   `stored_settings`, write nothing.
4. Remove `opened_with` from `OptionsScreen`; change `changed`,
   `leave_with` and `take_opened`.
5. Fix the test at `options/tests.rs:961`: read the storage right after
   the shortcut, and expect fullscreen to stay after Discard.
6. Fix the docs of `change_settings`, `preview_settings` (which says the
   next `change_settings` saves a preview) and `restore_settings`, and the
   book's *Saves and settings* chapter where it compares the two calls.
7. Search the game's repository for `preview_settings` followed by
   `change_settings` used to save the preview, and write what it found in
   the notes.

## Acceptance criteria

- [ ] With *Restore defaults* previewed, the fullscreen shortcut changes
      only `fullscreen` in the storage; after Discard the window's mode
      stays and every other setting is back.
- [ ] The same with `request_frame_cap`.
- [ ] With an unkept preview of `fullscreen` itself (live on, saved off),
      the shortcut leaves it off both live and saved.
- [ ] An unkept music volume isn't saved by a change of the sound volume.
- [ ] A shortcut alone doesn't make leaving Options ask anything.
- [ ] Options open over a profile switch, then Discard: both profiles keep
      their own settings.
- [ ] After a change whose write failed, Options says changed, and Keep
      saves it once the storage works.
- [ ] **Guard:** a property test over generated previews and one
      `change_settings` call: every field the call didn't change reads
      from the storage as before it.
- [ ] The completion notes have `Behaviour:` lines for `change_settings`
      and for Discard.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and `shuyi-ui`'s and `shuyi-platform`'s clippy and tests pass locally.

## Tests required

- Property: the merge, with every field and several sound groups
  generated.
- Unit: the cases above in `ctx/tests.rs`, `options/tests.rs` and
  `game/tests.rs`, with `FaultyStorage` for the failed write.

## Completion notes

*(Filled in by the session that completes the ticket.)*

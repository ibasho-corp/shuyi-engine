---
id: "2441"
title: "Text boxes take the system's own shortcuts: copy, paste, undo, select all, by word, and a held key that repeats"
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3232"]
nick_input: none
completed:
---

# 2441 — Text boxes take the system's own shortcuts

## Context

Split from 3232 (its steps 3 to 5), which built the editing core,
`shuyi_ui::widgets::text_field::TextField`. The core has the edits
(`EditKey` in `crates/ui/src/input/fixed.rs`, `TextField::edit`,
`insert`, `selected`), and the keyboard reaches those a `Chord` can name:
the arrows, `Home`, `End`, `Delete`. Undo, redo, select all and the word
edits have no key yet, and nothing copies or pastes.

- `Chord` (`crates/assets/src/keymap.rs`) holds a key and Shift only, so
  no chord says "Ctrl+V". ADR-0337 §3 decides the way: the backend turns
  its system's shortcut into an `EditKey`.
- miniquad 0.4.11 has `window::clipboard_get` and `clipboard_set`
  (Windows, macOS, X11, Wayland). On the web its loader keeps the text of
  the browser's last `paste` event and writes `clipboard_set`'s text on the
  next `copy` or `cut` (`crates/cli/web/mq_js_bundle.js`).
- `FrameInput::pressed_chords` has no repeats, and `shuyi-app` leaves the
  system's out (`key_down_event` in `crates/app/src/keys.rs`), so a held
  Backspace or arrow acts once in a text box.
- Rule 5 (`AGENTS.md`): only the backend reads the system's clipboard; a
  field does no I/O.

**Who needs it:** a level code pasted from a friend's message, a seed
copied out to share, a long chat line mended.

## Nick input

None.

## Scope

**In:**

1. **The platform's own shortcuts** (`crates/app/src/keys.rs`), read only
   while the last frame said `Frame::typing`, so play never sees them:
   - Ctrl (Cmd on macOS) with `C`, `X`, `V`, `A`, `Z`, and Ctrl+Shift+`Z`
     and Ctrl+`Y` for redo; Ctrl (Alt on macOS) with the arrows for word
     moves, selecting with Shift, and with `Backspace` for a word back.
   - They come as a new `RawInputEvent::Edit(EditKey)`, additive as the
     enum is `#[non_exhaustive]`, and `FrameInput::edits()`. The key's own
     `Down` still comes. A field must not do both: with Ctrl+Left it moves
     by a word, not by a word and a character, and Ctrl+Backspace deletes a
     word alone.
   - The system's repeats of a held arrow, `Backspace` or `Delete` come as
     edits too, so a held key walks the caret. `EditKey` gains what that
     needs (a delete of the character before the caret).
   - A `cfg!` in the backend is allowed; no screen reads it.
2. **Paste:** on the paste shortcut `shuyi-app` reads the clipboard, cuts
   the text at its first line break and at 4,096 characters, and sends each
   character as `RawInputEvent::Pasted(char)` (serialised with `one_char`,
   as `Text`). `FrameInput::pasted() -> &str` collects them, and the field
   hands them to `TextField::insert`, one step and whole or not at all. A
   session record holds them, so a replay pastes the same text.
3. **Copy and cut:** `EditKey::Copy` and `Cut`, `FieldEvent::Copied`, and
   `Ctx::copy_text(text)`, which `App` hands after the frame to a new
   `Platform::set_clipboard(&mut self, text: &str)`, by default doing
   nothing. A cut is a copy, then a delete. The headless backend keeps the
   last text: `Harness::clipboard() -> Option<&str>`, and
   `Harness::paste(text)` sends what the backend would.
4. `WidgetInput` carries the edits and the pasted text, so a field held as
   a widget gets them.

**Out (do not do):**
- Copy and paste on a pad, or a system keyboard's paste (2380).
- Multi-line paste: 3268.
- The pointer: 4136.

**Estimated size:** about 800 lines (code 380, tests 320, docs 100).

**Either order with 2507** (the editor's inspector): if 2507 is done, its
text boxes are `TextField`s and take these shortcuts with no change there;
if not, nothing to do.

## Implementation steps

1. Read ADR-0337, `text_field.rs`, `input/frame.rs`, `game.rs` (the
   raw-event loop), `platform.rs` and `offer_file`'s way out through
   `app.rs`, `session.rs`, and `crates/app/src/keys.rs`.
2. `RawInputEvent::Edit` and `Pasted`, `FrameInput`, `TextField::handle`.
3. `Ctx::copy_text`, `Platform::set_clipboard`, the headless backend and
   the Harness.
4. `shuyi-app`. On the web, check how miniquad's loader orders the
   browser's `paste` and `copy` events against the key, try it in the
   browser build, and say in the PR what works. If copy there needs the
   selection handed over before the key, write that follow-up.
5. Docs: `docs/platform-backends.md` (`set_clipboard`, `Edit` and `Pasted`,
   and when a backend sends them), the `input-actions` skill and the
   shipped `shuyi-input` skill, the book's paragraph on `TextField`
   (`site/content/learn/book/games-and-screens.md`).

## Acceptance criteria

- [ ] With "Lee" selected in "Ann Lee", Copy gives
      `Harness::clipboard() == Some("Lee")` and leaves the text; Cut gives
      the same and leaves "Ann ". Copy with no selection leaves the
      clipboard as it was.
- [ ] Pasting "Mira\nextra" in a name box gives "Mira". Pasting "Kai!" is
      refused whole. In the volume box "37" gives 37, and "3a" and "1000"
      are refused.
- [ ] Ctrl+Left moves by one word exactly, and Ctrl+Backspace deletes one
      word exactly, through the backend's events.
- [ ] A held Left walks the caret at the system's rate.
- [ ] A session record of a paste plays back to the same text and state
      hash, with no clipboard read.
- [ ] While no box takes text, `shuyi-app` sends no `Edit` and no `Pasted`
      event (a unit test on the shortcut function, given the last frame's
      `typing`).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each shortcut to its `EditKey`, on and off macOS's keys; the cut of
  a pasted text at a line break and at 4,096 characters.
- Integration: a Harness script that types, selects, copies and pastes in
  Hello, Grid's profile name box; a session record with a paste played back.

## Completion notes

*(Filled in by the session that completes the ticket.)*

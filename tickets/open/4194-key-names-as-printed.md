---
id: "4194"
title: "A key prompt says what is printed on the player's own key, and its words are in the player's language"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4194 — A key prompt names the key the player sees

## Context

Found by the audit of 2026-12-22, read in the code and in miniquad
0.4.11's source. **Nothing was tried on a real keyboard yet.**

**The wrong key.** A keymap binds a key by its place on a US keyboard. On
Windows miniquad turns the scancode into a key code (`native/windows.rs`,
lines 693 to 698), and the web page sends the browser's `code`, a place
too. The prompt then prints the keymap's own name (`key_name`,
`crates/ui/src/input/help_keys.rs:135`, through `Chord::to_string`). So on
a French AZERTY keyboard a game played with W, A, S and D says "W" for the
key printed Z, and "A" for the key printed Q: two of the four are wrong.
On a German keyboard Y and Z are swapped. The Key bindings screen does the
same (`slot_names`, `crates/ui/src/screens/key_bindings.rs:545`): the
player presses Z and sees `w` in the slot.

**The words.** The same functions print `Backspace`, `PageDown`,
`MouseRight` and `Kp0`: the keymap file's spelling. A game fully
translated into Japanese shows them in the middle of a sentence, and in
English `MouseRight` is an identifier, not a word. Pads do it too:
`L-stick`, `Crank forward` and `Menu item 1` are fixed in
`crates/ui/src/input/pad.rs:159`. ADR-0213 says "no language file is
needed for them". Only three words come from the language file today: not
mapped, arrows, and what joins a chord.

Both faults are in the same few functions, so one naming function mends
both.

## Nick input

None.

## Scope

**In:**
- **`KeyNames`** in `shuyi_ui::input`, plain data: a label for a key where
  one is known, and the words for the named keys and pad parts.
  `HelpKeys` holds a reference to one, so it stays `Copy`, and gains
  `chord_name(chord)` and `button_name(chord)`. A label wins, then a word,
  then today's name. `HelpKeys::new` uses an empty one, so its answers
  stay as they are.
- **Every place that prints a chord goes through it:** `key_name`,
  `all_key_names`, `cursor_keys_styled`, the Key bindings slots, the
  layout picker and the fixed keys of `input/fixed.rs`. The functions
  there take no `HelpKeys`, so add ones that give the `Chord` and let the
  caller name it. The old ones stay.
- **Labels from the platform at the start.** `PlatformFacts` gains the
  labels, empty by default:
  - Windows: `shuyi-app` asks the system for the character of each letter,
    digit and punctuation key's scancode in the active layout
    (`MapVirtualKeyExW`), at the start and when the window gets the focus
    again;
  - web: the browser's `navigator.keyboard.getLayoutMap()` where it
    exists. It is missing in some browsers.
- **Labels learned from typing,** everywhere else. A frame with one
  unshifted press of such a key and one printable character of `Text`
  gives the key its label, in lowercase. Not while a text box takes text,
  since an input method can change it. Until the key is pressed the prompt
  shows today's name, and the docs say so.
- **The words are optional text keys:** `keys.name.<key>`,
  `keys.shift_join` and `pad.name.<part>`, for the keys and pad parts
  whose name is a word. Letters, digits, F-keys and what is printed on a
  pad (`A`, `LB`, the shapes) have none. A game without the keys sees
  today's names, and nothing panics. The engine's English says `Right
  click`, `Num 0`, `Page Down`.
- **Keymap files and saved bindings don't change.** Rules never read a
  label.
- **Tests and records show US names** unless they say otherwise: a
  headless run's facts hold no labels.
- An ADR: a binding is a place, a prompt is what the player sees there. It
  amends ADR-0213's line on language files.

**Out (do not do):**
- The X11 build, where a key's symbol is read instead of its place, and
  the French digit row gives no key at all (3327, parked).
- Binding by letter instead of by place.
- The engine's words in other languages (2352, parked).

**Estimated size:** about 1,200 lines (code 450, tests 600, docs 150).

**Split:** past 900 lines, split off the words (steps 5 and 6) into a new
ticket blocked by this one.

## Implementation steps

1. Write `KeyNames` and move every printer onto `HelpKeys::chord_name`.
   No snapshot changes in this step.
2. Learn labels in `Game`, from the frame's own `Down` and `Text` events.
   Keep them in `Ctx`.
3. A session record keeps the whole `PlatformFacts`
   (`crates/platform/src/session.rs:69`) and each frame's events, so a
   replay gets both kinds of label. Give the new field a serde default, so
   an older record still loads, and test a replay's help text.
4. The Windows and web labels in `shuyi-app` and `crates/cli/web`.
5. The words, made again when the language or the text files change.
6. Their English in the engine's language file, or in the toy's and the
   template's if the engine has none yet. The ADR, the book and
   `skills/shuyi-input`.
7. Try it on Windows with the French layout added in the system's
   settings, and write what was seen in the notes.

## Acceptance criteria

- [ ] A Harness test sends `Down` of the W key with the text `z`. After it
      the help line, a key cap and the slot of the Key bindings screen say
      `z`, and the saved binding still says `w`.
- [ ] The same with the label in `PlatformFacts` shows `z` from the first
      frame.
- [ ] With Caps Lock on (the text is `Z`) the label is the same. With
      Shift held, or a name box open, nothing is learned.
- [ ] A toy language with `keys.name.space` shows its word in a help line
      and in a slot. With no such key, every existing snapshot is
      unchanged.
- [ ] A replay of a run that learned a label draws the same help text.
- [ ] **Guard:** a test walks `Key::ALL` and `Button::ALL` and fails on a
      name of more than one letter with no text key, and a source scan
      fails on a `Chord` printed by `to_string` under `crates/ui/src`
      outside the naming function and the settings file.
- [ ] The notes say what was tried by hand and what was not.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the order label, word, name; each rule of learning; the Windows
  scancode table against `to_key`.
- Property: a random list of events never changes a binding.
- Integration: the Harness flows above.

The engine's lint reads a single letter in a string as a key (`SH2101`):
write such labels in tests as `char`s.

## Completion notes

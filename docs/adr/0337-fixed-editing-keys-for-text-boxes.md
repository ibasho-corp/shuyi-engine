# ADR-0337: A text box's editing keys are fixed, and one core edits every text box

- **Status:** Accepted
- **Date:** 2027-01-02
- **Related tickets:** 3232 (this), 2441 (the system's shortcuts, copy and
  paste), 2346 (typed text and the IME), 3268, 3272 and 4136 (text areas,
  chat, the pointer)
- **Extends:** ADR-0036 (a text box's fixed keys); ADR-0266 (the text
  field is a widget)
- **Governs:** `crates/ui/src/widgets/text_field.rs`,
  `crates/ui/src/widgets/text_field/`, `crates/ui/src/input/fixed.rs`

## Context

The name box, the options screen's volume box and the dialogue preview's
line box each had their own few lines of editing: a letter added at the
end, and the last one deleted. None had a caret. More text boxes are
planned (the debug console, chat, a hex colour, an inspector).

Rule 8 says engine code reacts to actions, never to keys. A text box can't:
games bind letters to actions (`a` to Left, `x` to Cancel), so while a
player types, an action says nothing about what they meant. ADR-0036
already fixed `Enter`, `Backspace` and `Escape` in a text box. Two parked
tickets (1149 and 2507) planned paste "on an action, never a key".

## Decision

1. **One core.** `shuyi_ui::widgets::text_field::TextField` holds the text,
   the caret, the selection and the undo history, and every text box of the
   engine holds one. A box that shows no caret holds an `end_only` field.
2. **Its editing keys are fixed keys**, read in
   `shuyi_ui::input::fixed` (`text_key`, `edit_key`): the left and right
   arrows, `Home`, `End` (selecting with Shift), `Delete`, and the three of
   ADR-0036. They are not actions, are in no keymap and can't be rebound. A
   controller's player spells on the letter grid and never meets them.
3. **The platform's own shortcuts are edits too**: an `EditKey` names each
   edit (by word, select all, undo, redo), and a backend turns its system's
   shortcut into one, as only it knows whether that is Ctrl or Cmd. A screen
   never reads a modifier. Ticket 2441 sends them, and brings copy and paste
   the same way: pasted text comes in as input, so a session record replays
   it, and copied text goes out after the frame, as `Ctx::offer_file`'s file
   does. So paste is no action either, in 1149 and 2507 too.
4. **A box's keys are the box's before they are actions.** A widget that
   takes text gives no action away in a frame in which something was typed or
   one of its keys went down.
5. **A filter judges the whole text an edit would give**, not the character
   typed: with a caret, a letter goes in the middle. An edit it refuses
   changes nothing. A text refused from the start (a name saved under other
   rules) can still be deleted from.
6. **The caret moves by `char`**, and an undo goes back 64 steps.

## Consequences

- Every text box behaves the same way, and an edit added to the core is in
  all of them.
- A player can't rebind these keys, as in the system's own text boxes.
- A check must allow every start of what it allows, or it can't be typed.
- A name saved with a letter the font no longer draws takes new letters only
  once that one is deleted.
- Until 2441, undo, redo, select all and the word edits have no key of the
  engine's: a game reaches them through `TextField::edit`.

## Alternatives considered

- **Editing on actions, rebindable** — a letter bound to an action would
  move the caret instead of being typed.
- **Ctrl in `Chord`** — every keymap file, the Key bindings screen and the
  help text would learn a modifier that only text boxes use, and the macOS
  keys would still differ.
- **A filter of one character** (`NameRules::allows`) — it can't refuse a
  space typed before the first letter, or a delete that leaves two spaces
  together.
- **A filter that is a trait** — a field would be generic over it, and a
  screen couldn't keep two kinds in one list. A `fn(&str) -> bool` covers
  the boxes planned.

---
id: "4604"
title: "A game update that adds a required action keeps every key and button the player chose, and gives the new action a free one"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/ui/src/input/bindings.rs", "crates/ui/src/input/bindings/tests.rs"]
---

# 4604 — A game update keeps the player's rebound keys

## Context

Found by the audit of 2026-12-22, by two auditors on their own, by reading
the code.

`repair` (`crates/ui/src/input/bindings.rs:575`) reads a layout's saved
keys, or the saved buttons, over the new build's defaults:

1. it starts from the defaults and empties the actions the save holds;
2. it places each saved chord. `SlotTable::place` takes a chord off
   whichever slot holds it, also the default slot of an action the save
   has never heard of;
3. if a required action then has no key, it returns `defaults.clone()`
   (line 637). Every key the player chose in that layout is gone.

**When it happens.** In version 1.0 the player moves Attack from `f` to
`e`. Version 1.1 adds a required action Interact, whose only default key
is `e`. On load Attack takes `e`, Interact has none, and the whole layout
goes back to the defaults. The buttons go through the same function.
`shuyi::action_set!` makes every action required unless it says
`optional`, so any added action can do it. A renamed action does it when
the player had put its default key on something else. `saved()` writes
every action, so a save of the same version never triggers it.

**Nobody is told.** `Ctx::load_player_keys` (`crates/ui/src/ctx.rs:1531`)
logs a warning. The save still holds the player's keys at that point, but
the next `set_layout_bindings` or `set_pad_bindings` writes the emptied
form over them. The player hurt most is the one who depends on remapping,
such as a player with one hand.

Two tests hold the reset as right:
`a_required_action_left_unmapped_resets_the_layout`
(`bindings/tests.rs:514`) and
`a_required_action_left_without_a_button_resets_the_buttons_only` (`:879`).
An optional action that loses its key this way gets no warning at all
(`:505`).

No earlier ticket fixed this. 4344 says these repairs stay as they are,
and keeps a copy only of a record refused whole. 4107 is about reads that
fail.

- **From 2432 (done):** an action needs a key only where
  `keys_required(action, pointer_only)` says so
  (`crates/ui/src/input/bindings.rs`), and the repair below asks that:
  `PlayerKeys::from_ron_of` already hands `repair` the game's
  `pointer_only`.

## Nick input

None. The player's own keys are kept and only the new action is placed;
the Key bindings screen and the help text, which read the keymap, show
where it went.

## Scope

**In:**
- **The repair goes action by action.** For each required action with no
  key, in `ActionSet::ALL` order, the first of these that works, in the
  action's own group:
  1. one of its own default items that nothing holds;
  2. a default item of any action that nothing holds now, in action then
     slot order. In the example this is `f`, the key the player freed when
     Attack moved. No key is named in the code (`AGENTS.md` rule 8): the
     candidates are the keymap file's own;
  3. its first default item, taken back from the action holding it, if
     that one has another filled slot or isn't required.

  Each round gives one action a key and leaves no required action without
  one, so it ends after at most as many rounds as there are actions.
- Only if an action still has no key after that does the table go back to
  its defaults, as today.
- **An action the defaults themselves leave without a key** (`[]` in the
  keymap file, which the loader accepts) is not repaired and doesn't reset
  the table. Today it resets every saved layout.
- **An action saved with every slot empty**, or whose chords no longer
  read, is repaired the same way.
- **A warning for each move**, naming the action and the item, and, for
  step 3, the action it was taken from. A warning too for an optional
  action that isn't in the save and lost its default.
- The rules in `PlayerKeys::from_ron`'s doc comment (`bindings.rs:502`),
  which state the reset. A `Behaviour:` line.

**Out (do not do):**
- A notice on screen that a key moved. `from_ron` is public and answers
  `(Self, Vec<String>)`; handing the moves on as data would change it.
  4344 plans `PlayerKeys::read`, which could carry them.
- The saved form's version and how it is read (4344).
- The keymap file's own checks (2427), and failed reads (4107).

## Implementation steps

1. Write the example above as a failing test, for a key and for a button.
2. Split the end of `repair` into a function over `SlotTable`, with the
   three steps. It needs the defaults, `allowed` and `warn`. A default
   item is always allowed: `LayoutBindings::from_def` refuses the others.
3. Rewrite the two tests that hold the reset. Info took Confirm's only
   default: Info keeps it, and Confirm gets the first free default.
   Actions saved empty get their own defaults back, and the rest of the
   layout stays the player's.
4. The property below, then the doc comment.

## Acceptance criteria

- [ ] The example: Attack keeps `e`, every other key the player chose is
      where it was, and Interact has `f`. The same for a button.
- [ ] A save that `to_ron` of this build wrote reads back the same and
      with no warning, as before, and
      `a_file_saved_before_input_was_generic_round_trips_byte_for_byte`
      passes unchanged.
- [ ] A keymap whose defaults give a required action no key: the player's
      saved layout is kept.
- [ ] A save read, then one key changed and written: the file still holds
      the player's other keys.
- [ ] **Guard:** a proptest over random defaults, random saved tables and
      actions missing from the save. No required action that has a default
      is left without an item; no item is twice in a group; and every
      saved item that reads and is allowed stays on its action unless a
      warning names it.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: each of the three steps, the fallback, the optional action's
  warning, and the defaults with an empty action; keys and buttons.
- Property: the one above.
- Integration: a `Ctx` over a stored file, as the fourth box says.

## Completion notes

*(Filled in by the session that completes the ticket.)*

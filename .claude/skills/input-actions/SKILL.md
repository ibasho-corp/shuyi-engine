---
name: input-actions
description: The engine's own side of input — which engine crates may know keys and buttons, adding a UiAction, the generic input types, and the engine's examples and tests. The rules every game keeps (actions, never keys; the keymap; help text from it; controllers; targets' buttons) are the shipped skill shuyi-input. Use when changing the engine's input handling, an ActionSet, UiActions, keymap files, rebinding, controllers, pointer or analog input, help text or any text that names a key.
---

# Input in the engine

Every input rule that holds in every game is the shipped skill
[`shuyi-input`](../../../skills/shuyi-input/SKILL.md): react to actions,
never keys; name keys through the player's keymap; expect any key or
none; the defaults are the game's, in its keymap file; fixed keys are
data; held and repeated input comes from the input state; controllers
are keys too, named by position; screens declare their actions, and
`cargo shuyi check --target` checks they fit; a target without a
keyboard has its buttons in the keymap file. Read it first: the engine's
own screens, widgets and examples keep those rules too. This skill holds
only what is the engine's own. The rules come from the game this engine
came from (game ADR-0015, ADR-0031, ADR-0034, ADR-0053), made generic by
its ticket 1106.

## Only these places know about keys and buttons

- `shuyi-app`'s key and pad readers turn platform codes into the engine's
  `Key`, `Chord` and `Button`.
- The keymap file *format* (`shuyi-assets`) and the input runtime
  (`shuyi-ui::input`), a text box's fixed keys in its `fixed` module
  (ADR-0337): a box that takes text holds a `TextField`.
- Test code.
- The rebinding screen, which captures keys through the helpers it is
  given.

Everywhere else, engine code reacts to `FrameInput` actions (`is_pressed`,
`is_held`) and nothing else. `cargo shuyi check-keys` enforces this in a
game's code, and `cargo run -q -p shuyi-cli -- lint` in the engine's own,
as the root `shuyi.ron` sets it: a file that names keys by design is
listed in its `key_files`, with the reason.

## The engine's own rules

1. **A new `UiAction` only if every game's widgets need it**, and with an
   ADR. A game that needs more input adds an action to its own
   `ActionSet`: written by `shuyi::action_set!` (`crates/shuyi/src/action_set_macro.rs`,
   ADR-0237), or by hand, the long form. The macro's six answer as
   `UiAction`'s impl does (a test in `crates/shuyi/tests/action_set.rs`
   holds them to it), so a change to what the six do changes both. A
   template part or an example that adds actions to the six uses the
   macro; `examples/hello-grid` keeps its impl as the long form's example.
2. **An engine example's defaults live in its own keymap file.** The
   engine never picks a game's keys.
3. **The input types are generic over a game's actions**: `Keymap<A>`,
   `InputState<A>`, `FrameInput<A>`, `PlayerKeys<A>`, `HelpKeys<A>`.
4. **Pointing is not a key** (ADR-0134): hover, and a click or a tap on
   a widget or a tile, goes through the widget (`Menu::point`,
   `GridSkin::tile_at`) and gives what its keys give, so nothing binds
   it and `controls_fit` never sees it. It is never the only way: a
   screen that takes the pointer takes the same keys as before. Its
   painter records its hit areas (`GlyphBuffer::hit`). Pointer buttons
   as game actions in `TickInput`, stick axes and the pointer there are
   parked ticket 1121's: rebindable actions and axes, quantized to
   integers for deterministic records.
5. **The other mouse buttons and the modifiers are `Key`s** (ADR-0213):
   `shuyi-app`'s pointer reader sends `MouseRight` and the rest as
   `Down`/`Up` by the primary's rules, its key reader `Shift`, `Ctrl` and
   `Alt`, always plain chords. A click carries the actions held as it went
   down (`PointerInput::held`, an `ActionBits`); engine code never reads a
   modifier any other way.

## Tests

`shuyi-input`'s tests section holds for the engine's tests too. Harness
scripts in the engine may press the default keys of the example or toy
game.

## Checklist before pushing input work

- [ ] No key or button types outside the places above.
- [ ] A widget that takes the pointer takes its keys too, and its painter
      records its hits.
- [ ] `shuyi-input`'s checklist, for each engine screen, widget and
      example the change touches.
- [ ] `cargo run -q -p shuyi-cli -- lint` passes on the engine's own code.

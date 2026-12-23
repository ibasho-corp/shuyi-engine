---
id: "2314"
title: "Option rows for an enum setting: one call over its values, their text keys and two closures, and option rows hold closures"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 2314 — Option rows for an enum setting

## Context

- **The game ticket:** game#1168
  ([`1168-options-rows-on-the-engines-enum-rows.md`](https://github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1168-options-rows-on-the-engines-enum-rows.md))
  waits for this one. Found by the game's first engine-friction sweep,
  game#1153.
- **The job:** "offer one of a setting's values on the options screen".
- **Friction:** the game's options screen, 519 lines against an
  estimate of 300 (1.7×), outcome 2. `RowValue::Choice`
  (`crates/ui/src/screens/options.rs`) takes plain function pointers
  (`values`, `get`, `set` by index), which capture nothing. So for each
  enum setting the game writes the list of values, their text keys, and
  index lookups both ways; to share that it wrote a `Named` trait, five
  impls and a `choice()` helper (84 lines). The engine's own
  `OptionRow::text_speed` writes the same lookup by hand.
- **The generic shape:** one call over the values with their text keys, a
  closure that reads the setting and one that writes it, and option rows
  that hold closures:

  ```rust
  // On OptionRow<G>:
  pub fn choice<T: Copy + PartialEq + 'static>(
      key: &'static str,
      values: &'static [(T, &'static str)],
      get: impl Fn(&Ctx<G>) -> T + 'static,
      set: impl Fn(&mut Ctx<G>, T) -> bool + 'static,
  ) -> Self
  ```

- **Why closures, not a trait.** A trait covers only values a type knows.
  Rows known at run time stay written by hand, and 2404 plans
  `OptionRow::toggle(action)`, which has to carry its action; a `fn`
  pointer can't. `DebugEntry` went to boxed closures for the same reason
  (3284, `crates/ui/src/debug.rs`).
- **Outside tactics:** any game's difficulty, text speed, window mode
  or color theme.

Amended 2026-12-22 (audit): option rows take closures, in place of a
`ChoiceSetting` trait over `fn` pointers, which couldn't carry a row's own
data.

## Nick input

None.

## Scope

**In:**
- In `crates/ui/src/screens/options.rs`, the functions that option rows
  hold become `Rc<dyn Fn…>`: `RowValue`'s variants, `Question::yes` and
  `Rows`. Their constructors (`RowValue::toggle`, `choice`, `choice_shown`,
  `names`, `volume`, `action`, `Question::new`, `OptionsScreen::new`) take
  `impl Fn(…) + 'static` and are no longer `const`. `Question` loses `Copy`
  and keeps `Clone`.
- `OptionRow::choice`, as in Context, with no trait, documented, the docs
  with a game's own three-value enum. A value not in `values` shows as the
  first, and an index past the end changes nothing, as today's rows do.
- The engine's three rows of this shape are each one call: `text_speed`
  (`TextSpeed`), `motion` (`Motion`) and `scale` (`ScaleMode`). `scale`
  reads `Ctx::scale_mode`, and its write sets `Settings::scale` to `None`
  when the game's own scale is picked.
- **Either order with 2404 (parked):** if 2404 is done, move its
  `OptionRow::repeat_speed` and `OptionRow::chord_time` onto
  `OptionRow::choice`; if not, nothing to do (2404 builds them on it).

**Out (do not do):**
- The level select, the profiles, the key bindings, the painters and
  `Start`'s hooks: nobody has reported friction there.
- Any game's rows.

**For the game:** a `Breaking:` line in the completion notes. A call site
that passes closures or functions compiles unchanged; one that needs a
constructor to be `const`, or copies a `Question`, does not. The game's PR
that moves its pin follows this one (game#1168).

## Implementation steps

1. Make `RowValue`'s variants, `Question::yes` and `Rows` hold
   `Rc<dyn Fn…>`, and change their constructors.
2. Write `OptionRow::choice`.
3. Move `text_speed`, `motion` and `scale` onto it; their tests and
   snapshots unchanged.

## Acceptance criteria

- [ ] A test builds a row from a three-value enum whose closures reach a
      field of the test game, steps it both ways and reads it back.
- [ ] A test builds three rows in a loop, each capturing its own key, and
      each reads and writes its own value.
- [ ] `text_speed`, `motion` and `scale` are each one `OptionRow::choice`
      call.
- [ ] The options screen's tests and snapshots are unchanged.
- [ ] The completion notes have the `Breaking:` line.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit, as above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

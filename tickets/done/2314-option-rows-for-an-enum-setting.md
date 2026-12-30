---
id: "2314"
title: "Option rows for an enum setting: one call over its values, their text keys and two closures, and option rows hold closures"
type: feature
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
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

- [x] A test builds a row from a three-value enum whose closures reach a
      field of the test game, steps it both ways and reads it back.
- [x] A test builds three rows in a loop, each capturing its own key, and
      each reads and writes its own value.
- [x] `text_speed`, `motion` and `scale` are each one `OptionRow::choice`
      call.
- [x] The options screen's tests and snapshots are unchanged.
- [x] The completion notes have the `Breaking:` line.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit, as above.

## Completion notes

`RowValue`'s variants, `Question::yes` and `Rows` hold `Rc<dyn Fn…>`,
their constructors take closures, and `OptionRow::choice` is the one call
for a setting of a few values. `text_speed`, `motion` and `scale` are each
one call of it; hello-grid's map look row is too.

Deviations:

- "Compiles unchanged" (Scope, *For the game*) holds for functions and for
  closures that read only what every game has. A closure that reads the
  game's own type (`ctx.settings().game…`, `ctx.game…`) inside a `vec!`
  of rows no longer infers the game, as a generic bound gives it no type
  where a `fn` pointer did. The call names it:
  `RowValue::<MyGame>::choice`. It has its own `Breaking:` line.
- The options tests that built variants or a `Question` by hand now call
  the constructors, and `copy = q` is `q.clone()`; what they assert and
  every snapshot are unchanged.
- Built on 4630's branch (`OptionRow::show_frame_rate`), which lands
  first; its row calls `RowValue::toggle`.
- `LevelSelect::with_options` takes a closure too, as `Rows` does.

Docs: the book's saves and settings chapter and the `shuyi-screen` skill
name `OptionRow::choice`. No ADR: `DebugEntry` already holds closures.

The game: `gh search code --repo ibasho-corp/visions-of-shuyi` for
`RowValue` finds its `crates/ui/src/screens/options.rs`, which game#1168
rewrites.

Game: game#1168

Coordinated: told 2152, 2247, 2329, 2436, 2437, 3393, 4174 and 4630 before the first edit; 2323, 3811 and 3848 have no live worker and were not told. 4630 (lands first; this is built on its branch), 2329 (adds a bullet to the `shuyi-screen` skill and changes the painters, none of `options.rs` or `levels.rs`; the second to land merges)
Coordinated: shared with 2323's run: this PR rewrites two sentences of its ticket, on `OptionRow::choice`

Follow-ups: none

Breaking: shuyi-ui: `RowValue`, `Question::yes`, `Rows`: they hold `Rc<dyn Fn…>`, so a variant or a `Question` built from a function pointer no longer compiles; call the constructor

```migration
since: 0.1.1
what: Option rows hold closures, and their constructors are no longer const.
old: "Question::yes: fn(&mut Ctx<G>) -> &'static str, Rows<G> = fn(&Ctx<G>) -> Vec<OptionRow<G>>"
new: "Question::yes: Rc<dyn Fn(&mut Ctx<G>) -> &'static str>, Rows<G> = Rc<dyn Fn(&Ctx<G>) -> Vec<OptionRow<G>>>"
before: |
  const ROW: RowValue<MyGame> = RowValue::toggle(is_on, set_on);
after: |
  let row = RowValue::toggle(is_on, set_on);
```

Breaking: shuyi-ui: `Question`: it is `Clone` and no longer `Copy`

```migration
since: 0.1.1
what: A Question is cloned, not copied.
old: "Question<G>: Copy"
new: "Question<G>: Clone"
before: |
  let again = question;
  ask(question);
after: |
  let again = question.clone();
  ask(question);
```

Breaking: shuyi-ui: `RowValue`'s constructors: a closure that reads the game's own settings or data may need the game named

```migration
since: 0.1.1
what: A row constructor no longer infers the game for a closure that reads the game's own types.
old: "RowValue::choice(values: fn, get: fn, set: fn)"
new: "RowValue::choice(values: impl Fn, get: impl Fn, set: impl Fn)"
before: |
  RowValue::choice(values, |ctx| ctx.settings().game.look.index(), set)
after: |
  RowValue::<MyGame>::choice(values, |ctx| ctx.settings().game.look.index(), set)
```

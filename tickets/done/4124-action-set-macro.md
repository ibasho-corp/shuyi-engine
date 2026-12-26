---
id: "4124"
title: "A game's actions in a few lines"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-16
---

# 4124 — A game's actions in a few lines

## Context

The smoke task (`evals/tasks/box-pushing.ron`) asks for one action
beyond the engine's six: `Undo`. In the reference
(`site/tutorial/10-ship`) that one action costs 81 code lines of the
975 (2921's script, 2026-12-16):

- `action.rs` (60): the enum, `FIXED_KEYS`, and `impl ActionSet` (47):
  `ALL`, `name` as a `match`, `is_repeatable`, `is_required`,
  `is_rebindable`, `group`, `ui` as a `match`, `fixed_keys`;
- `options.rs`' `KEY_ROWS` (21): one row a action, its text key
  `key_bindings.action.<name>` and `RowGroup::Required`.

The same 47-line impl is in the `door` template part
(`templates/shuyi-default/door/crates/game/src/stages/door.rs`, 60 code
lines with its enum) and in `examples/hello-grid/src/action.rs` (62).
The smoke run's agent wrote its own as well, and `cargo shuyi lint`
failed 10 times on it: `SH2101` on `Key::Escape` in its fixed keys and
`SH2102` on each action's name (`evals/smoke/91fefa9b.md`, 3749).

`ActionSet` (`crates/assets/src/keymap/action_set.rs:130`) has no
defaults for these methods. `UiAction`'s own impl (`:185`) already says
what the six do. `KeyBindingsScreen::new` takes `&'static
[KeyRow<A>]` (`crates/ui/src/screens/key_bindings.rs:237`). The
facade crate `shuyi` re-exports both `assets` and `ui`
(`crates/shuyi/src/lib.rs`), so a macro there can name both.

## Nick input

None.

## Open questions

- Q1 [technical] A `macro_rules!` or a derive in a proc-macro crate? | default: `macro_rules!` in the `shuyi` facade: no new crate or dependency, and 4113's `with_fields!` is the precedent | settled by agent: `macro_rules!` in `crates/shuyi/src/action_set_macro.rs`, ADR-0237
- Q2 [technical] How does the Key bindings screen get a row's label? | default: a defaulted `ActionSet::label_key(self) -> Option<&'static str>`, which the macro writes as `key_bindings.action.<name in lower case>` (the keys the tutorial and hello-grid already use), and `KeyBindingsScreen::all(ctx)` builds the rows from `ALL` with it | settled by agent: as the default, the name in snake case (`NextUnit` is `key_bindings.action.next_unit`, as the toy's `en.ron` writes its keys; one word is its lower case), made by a `const fn` at compile time; ADR-0237
- Q3 [technical] Do actions the game adds repeat while held? | default: only when the macro line says `repeat`. The six keep `UiAction`'s answers | settled by agent: as the default; `repeat` is the one flag, and a misspelled one is a `compile_error!` naming it
- Q4 [technical] Does the macro derive serde's traits, through a hidden re-export? | default: yes, as the scope says | settled by agent: no. Nothing in the engine or the tutorial serializes an action (`grep` of `crates/` and `site/tutorial/`), and the facade would take `serde` and name itself as `::shuyi` in `#[serde(crate)]`. The macro passes the enum's own attributes through, so a game that saves actions writes `#[derive(Serialize, Deserialize)]` above it; ADR-0237
- Q5 [technical] Which actions does `KeyBindingsScreen::all` list? | default: every action of `ALL` | settled by agent: every action the player can rebind that has a `label_key`, the required ones first and then the optional ones, each in `ALL`'s order (the screen's groups come together, `KeyRow`'s doc). `UiAction`'s own impl stays without a `label_key` (**Out**: `UiAction` unchanged)

## Scope

**In:**
- `shuyi::action_set!`, `#[macro_export]` in `crates/shuyi/src/action_set_macro.rs`,
  and in the prelude:
  ```text
  shuyi::action_set! {
      /// Everything a player can ask for.
      pub enum Action: UiAction + {
          /// Take back the last move.
          Undo: repeat,
      }
  }
  ```
  It writes the enum (the six, then the game's, with their docs and the
  derives an action needs; no serde derive, the enum's own attributes
  passed through instead, Q4) and
  `impl ActionSet`: `ALL`, `name` from the variant's name, the six's
  `is_repeatable`, `ui` and fixed keys as `UiAction` has them, the
  game's from their flags, `is_required` and `is_rebindable` true,
  `group` `()`, and `label_key` (snake case, Q2).
- `ActionSet::label_key`, defaulted to `None`, so the change breaks no
  impl. `KeyBindingsScreen::all(ctx)` builds a row for every rebindable
  action with a label key (Required, then Optional, by `is_required`,
  Q5), leaking nothing: the rows are built once and kept in the screen.
- An ADR (`write-adr`): a game's action set written by a macro beside
  the hand-written impl, which stays the long form (ADR-0036).
- The `door` part, and the book's steps 05 to 10 (`action.rs`, and
  `options.rs`' `KEY_ROWS`), move onto it. Chapter `05-undo.md` and
  `actions.md` teach the macro first and the impl as the long form.
- The `shuyi-input` skill and the engine's `input-actions` skill.
- A compile-message fixture (`crates/xtask/compile-messages/`, 2510)
  for a misspelled flag in the macro.

**Out (do not do):**
- `examples/hello-grid`: it keeps its hand-written impl as the long
  form.
- Groups (`RowGroup::Shared`) and actions that can't be rebound from
  the macro: a game that needs them writes the impl.
- Changing `UiAction` or the keymap file.

**Estimated size:** about 1,200 lines (code 250, tests 300, the
tutorial and the door part 150, the ADR, the book and the skills 500).

**Split:** past 1,000 lines, split off the book's steps 05 to 10 and
chapter 05 (step 5) into a new ticket.

## Implementation steps

1. Read `action_set.rs` (the trait, `UiAction`'s impl, the sample in
   `keymap/sample.rs`), `key_bindings.rs` (`KeyRow`, `RowGroup`,
   `KeyBindingsScreen::new`), and the tutorial's `action.rs` and
   `options.rs`.
2. Add `label_key` and `KeyBindingsScreen::all`.
3. Write the macro and the ADR. Test that a macro set's every method
   answers as the tutorial's hand-written `Action` does.
4. Move the `door` part onto it and check a fresh `shuyi new` with the
   door answer (fmt, clippy, tests, `cargo shuyi check-keys`, `cargo
   shuyi lint`).
5. The book: patch step 05, re-record 05 to 10 (`cargo xtask
   tutorial-steps --record 05`, and on), and rewrite chapter 05 and
   `actions.md`.
6. The skills and the compile-message fixture.

## Acceptance criteria

- [x] For every action, the tutorial's `Action` written by the macro
      answers `name`, `from_name`, `is_repeatable`, `is_required`,
      `is_rebindable`, `ui` and `fixed_keys` as the hand-written one
      did (a test over `ALL`).
- [x] `site/tutorial/10-ship` has no `impl ActionSet` and no
      `KEY_ROWS`, and its code lines are at least 60 fewer than 975.
- [x] A fresh game with the `door` answer passes `cargo shuyi
      check-keys` and `cargo shuyi lint` with no `SH2101` or `SH2102`.
- [x] `KeyBindingsScreen::all` shows the same rows, in the same order
      and groups, as the tutorial's `KEY_ROWS` (a snapshot of the
      screen's view).
- [x] `cargo xtask api` reports no break: `label_key` is defaulted.
- [x] `cargo xtask tutorial-steps --check` and `cargo xtask
      template-lines --check` pass. If 3464 is done, box-pushing's row
      is lowered.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the macro with no extra action, one, and three (one with
  `repeat`). `label_key`'s default. `KeyBindingsScreen::all`'s rows.
- Property: for any action of a macro set, `from_name(name(a)) ==
  Some(a)`, and `for_ui(ui(a)?) == Some(a)` for the six.
- Snapshot / integration: the Key bindings screen's view for the
  tutorial's set, and the compile-message fixture.

## Completion notes

What was done:

- `shuyi::action_set!` (`crates/shuyi/src/action_set_macro.rs`, in
  `shuyi::prelude`), a `macro_rules!` that writes the six and the game's
  own actions and their `ActionSet` impl; its label keys are made by
  `const fn`s in the hidden `shuyi::__action_set`. A word other than
  `repeat` after an action is a `compile_error!` naming it, held by the
  fixture `crates/xtask/compile-messages/action_set_macro.rs`.
- `ActionSet::label_key`, defaulted to `None`; `KeyBindingsScreen::all`,
  whose rows the screen now keeps as a `Cow<'static, [KeyRow]>`
  (`new` still borrows a game's table).
- `crates/shuyi/tests/action_set.rs`: the box pusher's `Action` by the
  macro against its hand-written impl and `KEY_ROWS` (every method over
  `ALL`, and the Key bindings screen's whole view from `all` equal to the
  one from `new(&KEY_ROWS)`, with its labels and heading spelled out),
  and sets of none, one and three of a game's own.
- ADR-0237. The `door` part and the book's steps 05 to 10 use the macro
  and `KeyBindingsScreen::all`; neither names a key any more, so their
  `shuyi.ron`'s `key_files` lines are gone (the door part's `shuyi.ron`
  held nothing else, and is removed). `site/tutorial/10-ship`'s code
  lines went from 975 to 898 (`cargo xtask template-lines`).
- The book: chapter 05 teaches the macro, chapter 08 `all`, and
  *Actions, never keys* the macro first (a new snippet, `FarmAction`,
  in `site/snippets/src/actions.rs`) and the garden's impl as the long
  form. The `shuyi-input` and `input-actions` skills say the same.

Checked: a fresh door game (the `perspectives` fixture's
`fixture-a-and-fixture-b`) passes fmt, clippy with `-D warnings`, its
tests, `cargo shuyi check-keys` and `cargo shuyi lint` with no finding;
so do the book's steps 05, 08 and 10 (CI's `tutorial` job runs all ten).

Deviations:

- No serde derive and no hidden serde re-export (Q4): nothing serializes
  an action, and the path `#[serde(crate)]` needs would assume the game
  names its dependency `shuyi`. The tutorial's `Action` derived serde's
  traits and used neither.
- Label keys in snake case, not lower case (Q2): the same for one word,
  and `next_unit` for `NextUnit`, as the toy's keys are written.
- `KeyBindingsScreen::all` leaves out an action the player can't rebind
  or one with no label key, and lists the required ones first (Q5).
- `actions.md`'s new snippet lives in `site/snippets/src/actions.rs`,
  which the ticket didn't name.
- 3464's clause on this ticket is rewritten as what now holds.
- Two lists the ticket didn't name: the root `shuyi.ron`'s `key_files`
  takes `crates/shuyi/src/action_set_macro.rs` (the fixed `Escape` of the
  sets it writes, as `UiAction`'s file is listed), and `tools/imports.ron`
  allows `shuyi::action_set` at the facade's root, as it does
  `shuyi::files`, so a game writes `shuyi::action_set! { … }` with no
  `use`.

Behaviour: shuyi-ui: the Key bindings screen refuses to close while any
required action the player can rebind has no key (or no button), whether
or not it has a row, naming one with no row by its keymap name; before,
only its rows' actions were checked, so a table that left a required
action out could save it unbound (CodeRabbit's review of #1020, on
`KeyBindingsScreen::all`, which leaves out an action with no label).

Size: 1,281 counted lines, past the ticket's 1,000-line split point:
the book's steps 05 to 10 and chapter 05, its **Split:** part, were
finished and tested (each step's fmt, clippy and tests, and
`tutorial-steps --check`) before the count passed 1,000, so they land
here rather than in a stacked PR. It would split cleanly there: the
macro, `label_key`, `all`, the door part and the ADR, then the book.

Book: chapters `box-pusher/05-undo.md`, `box-pusher/08-polish.md` and
`actions.md` updated.

Skills: `skills/shuyi-input/SKILL.md` teaches the macro and
`KeyBindingsScreen::all`; no schema, format or problem code changed.

No break: `label_key` has a default body, `KeyBindingsScreen::new` is
unchanged, and the screen's rows field is private. The game's code has no
`label_key` and no macro named `action_set` (`gh search code --repo
ibasho-corp/visions-of-shuyi 'label_key'` and `'action_set'`: its
`keymap::action_set` is the engine's module, re-exported).

Nick input: none.

Coordinated: 4123, 4125 (4123 split its box pusher steps off to 4125, which bases on this branch and re-records steps 06 to 10 on top of it; this ticket lands first)
Coordinated: 2890 (2890's `tools/book-budget.ron` caps each chapter's words; whichever of the two lands second recounts `actions.md`, `box-pusher/05-undo.md` and `box-pusher/08-polish.md`, with a `//` comment on a raised row)
Coordinated: 4047, 3999 and 3842 told; no overlap

Follow-ups: none

# ADR-0237: A game's action set written by `shuyi::action_set!`, the hand-written impl kept as the long form, and the Key bindings screen's rows built from the set

- **Status:** Accepted
- **Date:** 2026-12-16
- **Related tickets:** 4124
- **Extends:** ADR-0036 §3 (a game's own actions beside the six, written by a macro)
- **Governs:** `crates/shuyi/src/action_set_macro.rs`, `crates/assets/src/keymap/action_set.rs`, `crates/ui/src/screens/key_bindings.rs`, `templates/shuyi-default/door/`, `site/tutorial/`

## Context

A game that adds one action to the engine's six writes the whole
`ActionSet` impl by hand. The book's box pusher, which adds `Undo`,
spent 81 of its 975 code lines on it (the 2026-12-16 count of
`evals/tasks/box-pushing.ron`'s reference): the enum, `FIXED_KEYS`, an
impl of 47 lines (`ALL`, `name` as a `match`, `is_repeatable`,
`is_required`, `is_rebindable`, `group`, `ui` as a `match`,
`fixed_keys`), and 21 lines of `KEY_ROWS` for the Key bindings screen,
one row an action with its text key. The `door` template part and
`examples/hello-grid` wrote the same impl. The release smoke run's agent
wrote its own too, and `cargo shuyi lint` failed it ten times: `SH2101`
on `Key::Escape` in its fixed keys and `SH2102` on each action's name as
a literal (`evals/smoke/91fefa9b.md`).

Every one of those impls says the same thing about the six (what
`UiAction`'s own impl says, ADR-0036 §3), and one thing about each of the
game's actions: whether it repeats while held.

## Decision

1. **`shuyi::action_set!`**, a `macro_rules!` exported by the `shuyi`
   facade (`crates/shuyi/src/action_set_macro.rs`) and named by
   `shuyi::prelude`:

   ```rust
   shuyi::action_set! {
       /// Everything a player can ask for.
       pub enum Action: UiAction + {
           /// Take back the last move.
           Undo: repeat,
       }
   }
   ```

   It writes the enum, the six (`Up`, `Down`, `Left`, `Right`, `Confirm`,
   `Cancel`) and then the game's actions in the order written, deriving
   `Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash` by their
   `::core` paths, with every attribute and doc written above the enum or
   an action passed through; and its `ActionSet` impl:
   - `ALL` in that order; `name` is the variant's name (`stringify!`);
   - the six answer as `UiAction` does: `ui` is the move, the four
     directions repeat, plain `Escape` cancels (`fixed_keys`);
   - a game's action has `ui` `None` and repeats only when its line says
     `: repeat`, the one flag. Any other word there is a
     `compile_error!` naming it and `repeat`, held by the compile-message
     fixture `crates/xtask/compile-messages/action_set_macro.rs`;
   - every action is required and rebindable, `Group = ()`;
   - `label_key` is `key_bindings.action.<name in snake case>`, made at
     compile time by `const fn`s in the hidden module
     `shuyi::__action_set` (an `_` before each capital but the first:
     `NextUnit` is `next_unit`, as the toy's `en.ron` and the box pusher
     already write their keys).
2. **No serde derive.** Nothing in the engine or the book serializes an
   action, so the macro derives none and the facade takes no `serde`. A
   game that saves its actions writes `#[derive(Serialize,
   Deserialize)]` above the enum, which the macro passes through.
3. **`ActionSet::label_key(self) -> Option<&'static str>`**, defaulted to
   `None`, so no impl breaks: the text key of the action's label on the
   Key bindings screen. `UiAction`'s own impl keeps the default.
4. **`KeyBindingsScreen::all(ctx)`** lists every action of the set the
   player can rebind that has a label key: those `is_required` says must
   keep a key under `RowGroup::Required`, then the others under
   `RowGroup::Optional`, each group in `ALL`'s order. The rows are built
   once and kept in the screen, whose rows are now a `Cow<'static,
   [KeyRow]>`: `KeyBindingsScreen::new` still borrows a game's `'static`
   table, and nothing is leaked.
5. **The hand-written impl stays the long form**, and the book teaches
   the macro first and the impl after it. A set the macro doesn't write
   (actions that share a key, `RowGroup::Shared`; actions the player
   can't rebind; a set without the six) writes the impl and its rows by
   hand. `examples/hello-grid` keeps its impl, as the long form's worked
   example.
6. The `door` template part and the book's steps 05 to 10 use the macro,
   and `KeyBindingsScreen::all` in place of `KEY_ROWS`.

## Consequences

- The box pusher's `action.rs` is a dozen lines, and its `options.rs`
  has no `KEY_ROWS`: no key or action name is written as a literal in a
  game's code for its actions, so `cargo shuyi lint` has nothing to find
  there and the game's `shuyi.ron` lists no `key_files`.
- A game's action set has two spellings. The macro covers the common
  one; its doc and the book's chapter on actions say when to write the
  impl instead.
- The macro's output is checked by `crates/shuyi/tests/action_set.rs`:
  every method of the box pusher's `Action` answers as its hand-written
  impl did, and the Key bindings screen's view from `all` equals the one
  from its hand-written rows.
- A game's six now carry the macro's docs, not the game's own words.
- `label_key`'s snake case is a rule a game's `en.ron` follows; a label
  key missing there shows as the text loader shows any missing key.

## Alternatives considered

- **A derive in a proc-macro crate.** Reads like any derive, and could
  take flags as attributes, but adds a crate to the engine and `syn` to
  every game's build, for a list a `macro_rules!` matches whole.
- **Serde's derives through a hidden re-export**, as the ticket first
  planned. Nothing needs them; the facade would depend on `serde` and
  write `#[serde(crate = "::shuyi::…")]`, a path that breaks for a game
  that renames the dependency.
- **The label as the name in lower case** (`nextunit`). Matches the
  one-word keys the book used, but not the toy's or the game's
  multi-word ones (`key_bindings.action.next_unit`).
- **`KeyBindingsScreen::all` leaking a `Vec` to keep `&'static` rows.**
  No change to the screen's field, but a leak each time the screen
  opens.
- **Flags for required, rebindable and a group.** Each would make the
  macro a second spelling of the whole trait; the long form covers them.

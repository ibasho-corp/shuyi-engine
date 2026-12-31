---
id: "3840"
title: "shuyi-assets writes each named enum's variant list once: one named_enum! for onebit's Base and Spelled, plural::Category, GraphicsTier, CreditGroup, Key and Button"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3840 — Each named enum's variants written once

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

Several enums in `crates/assets/src` list their variants again and again:

- `onebit.rs` has `enum Base` (:84), `ALL: [Self; 11]` (:113), `name()`
  (:128), `enum Spelled` (:278), `Spelled::of` (:294) and `pattern`
  (:316): six lists of the same 11 names.
- `keymap.rs` has two near-identical macros that already solve this for
  their enums: `keys!` (:34) and `buttons!` (:296).
- `message/plural.rs:20` `Category`, `target.rs:184` `GraphicsTier` and
  `credits.rs:98` `CreditGroup` write their `ALL` and `name()` by hand.

A new pattern or category is several edits that must agree.

Amended 2026-12-31 (an audit of the game): the macro is public. The game has
29 `ALL` lists and 17 functions that match a variant to its name or key, all
by hand (its `main` at `d3f0d2e92`), and the audit estimates 250 lines gone
there. A platformer's list of power-ups has the same shape. The size goes from
about 90 lines removed to that and about 150 added for the docs and tests.

## Nick input

None.

## Scope

**In:**
- One public `shuyi_assets::named_enum!`, lifted from `keys!`/`buttons!`: the
  enum, `ALL`, `name()`, an optional `from_name`, and per-variant docs.
  Its arms keep each enum's `ALL` type (array or slice) and its name
  spelling.
- `Key` and `Button` use it in place of `keys!` and `buttons!`.
- `Base` uses it, and it also emits `Spelled`'s mirror (`Spelled::of`
  and `pattern`).
- `plural::Category`, `GraphicsTier` and `CreditGroup` use it.
- **For a game's own enum:** `$crate` paths throughout, a doc comment with an
  example that compiles, and a test that uses it from outside the crate. The
  `mirror` arm stays undocumented: it is for `Spelled` alone.
- **Behaviour:** none. The public API listing gains the macro alone (same `ALL`
  types and const-ness), and `Spelled`'s serde shape is unchanged.

**Out (do not do):**
- Renaming any variant or changing any name string.
- The engine's enums outside `shuyi-assets`, and the game's: each moves in
  its own repository's time.

### Before and after

Before (`onebit.rs`, the 11 names in six places):

```rust
pub enum Base { Black, White, Dither25, ... }
pub const ALL: [Self; 11] = [Self::Black, Self::White, Self::Dither25, ...];
pub const fn name(self) -> &'static str { match self { Self::Black => "Black", ... } }
```

After (once):

```rust
named_enum! {
    pub enum Base: [Self; 11] {
        /// ...
        Black,
        ...
    }
    mirror Spelled;
}
```

About 90 lines go.

## Implementation steps

1. Write `named_enum!` from `keys!`/`buttons!`; move `Key` and `Button`
   onto it; `cargo xtask api` unchanged.
2. `Base` and the `Spelled` mirror.
3. `Category`, `GraphicsTier`, `CreditGroup`.

## Acceptance criteria

- [ ] `keys!` and `buttons!` are gone; one `named_enum!` serves all
      seven enums.
- [ ] CI's `api` job's listing is unchanged: no `Breaking:` line.
- [ ] Guard (AGENTS.md rule 14): `onebit/tests.rs` round-trips every
      pattern through `name` and back, and the plural and keymap name
      tests pass; with each list written once, a variant can't be
      missing from `ALL` or `name()`.
- [ ] The pattern-map fixtures that pin `Spelled`'s serde shape pass
      unchanged.
- [ ] The completion notes count the lines removed (about 90 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `ALL`, `name()` and `from_name` round trips for each enum.
- The existing onebit, plural and keymap tests.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4114"
title: "Every screen is found on the stack through trait upcasting, and every as_any and as_any_mut copy goes"
type: infra
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: low
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4114 — Every screen found through trait upcasting

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (delete half the codebase without breaking anything: find the fluff (same behaviour, far fewer lines)).

3255 plans to delete each screen's hand-written `as_any`/`as_any_mut`
through a new pub `AsAny` blanket supertrait. Two things changed:

- **The count.** `grep -rnE "fn as_any\(&self\)|fn as_any_mut\(&mut self\)"
  crates examples templates` (`crates/ecs` excluded) finds 54 copies,
  plus the trait's 2 defaults (`crates/ui/src/screen.rs:191`, `:196`), not
  the 22 that 3255 counts (`tickets/open/3255-every-screen-is-found-on-the-stack.md`,
  Context item 3).
- **The mechanism.** `rust-toolchain.toml` pins Rust 1.100.0. Trait
  upcasting (`&dyn Screen<G>` to `&dyn Any`) is stable since 1.86, so
  `Screen<G>: Any` is enough, and no `AsAny` trait is needed.

The request is the game's: game#1416 waits for engine#3255 to delete its
31 copies of `as_any` and 7 of `as_any_mut` (sweep game#1397), about 150
lines. A screen that forgets them is silently not found: `find` returns
`None`. Two examples from other genres: a platformer's test finds its
pause menu on the stack to read its focused row, and a farming game's
file-dropped hook finds its import screen.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/screen.rs`: `pub trait Screen<G: GameData>: Any`;
  `ScreenStack::find`/`find_mut` (and `Game::screen`/`screen_mut` if
  they exist) upcast to `&dyn Any` and downcast.
- `Screen::as_any` and `as_any_mut` are removed, and so is every copy
  in `crates`, `examples` and `templates` (54).
- No `AsAny` trait.
- `skills/shuyi-screen/SKILL.md` and the book stop telling a screen to
  write `as_any` (`grep -rn as_any skills site`).
- **Breaking:** a game's `fn as_any` in an `impl Screen` no longer
  compiles; the fix is to delete it. game#1416 follows with the game's
  pin move. A screen holding a non-`'static` borrow can't implement
  `Screen` any more: search the engine, its examples and the game first
  and name the result in the notes.
- This PR also moves 3255 to `done/`, its notes naming this ticket: it is
  the same work, kept open because game#1416 waits for its number.

**Out (do not do):**
- Any other change to the `Screen` trait.
- `crates/ecs`' own `as_any` (not a screen).

### Before and after

Before (54 times, about 4 lines each with blank lines):

```rust
fn as_any(&self) -> Option<&dyn Any> { Some(self) }
fn as_any_mut(&mut self) -> Option<&mut dyn Any> { Some(self) }
```

After: nothing in the screen. `find` does
`(screen as &dyn Any).downcast_ref::<T>()`.

About 200 lines go from the engine, and about 150 from the game later.

## Implementation steps

1. `Screen<G>: Any`; `find`/`find_mut` through upcasting; drop the two
   trait methods.
2. Delete every copy; build every crate, example and template.
3. Update the skill and the book.
4. The PR says game#1416 follows it.

## Acceptance criteria

- [ ] `grep -rn "fn as_any" crates examples templates` finds only
      `crates/ecs`' own.
- [ ] Guard (AGENTS.md rule 14): with the trait methods removed, a
      reintroduced `fn as_any` in an `impl Screen` fails to compile; a
      test pushes a screen that writes nothing for it and finds it with
      `find::<ThatScreen>()` and `find_mut`.
- [ ] The existing find tests pass (`options/tests.rs:595`,
      `profiles/tests.rs:416`, `key_bindings/tests.rs:1553` and others).
- [ ] 3255 is in `done/`, its criteria marked done by this ticket.
- [ ] CI's `api` job reports the break, and the completion notes have
      its `Breaking:` line and migration block.
- [ ] The completion notes count the lines removed (about 200 expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `find`/`find_mut` on a screen with no `as_any`, and on a stack
  of several screens of different types.

## Completion notes

*(Filled in by the session that completes the ticket.)*

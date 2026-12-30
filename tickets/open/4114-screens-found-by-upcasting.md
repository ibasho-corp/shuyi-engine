---
id: "4114"
title: "Every screen is found on the stack through trait upcasting, and every as_any and as_any_mut copy goes"
type: infra
milestone: After MVP
tier: 0
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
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

**One pair is no copy.** The template's `Flow`
(`templates/shuyi-default/flow/crates/game/src/stages/flow.rs:177-185`)
holds a stage and returns `self.stage.as_any()`, not itself. ADR-0186 §1
promises that `find::<StageScreen>()` finds the stage through it. Upcast,
a `Flow` is only a `Flow`, and the stage's record
(`top_down_grid.rs:74`), its tools and its tests would get `None`.
Nothing would say so: the perspectives fixtures never call
`screen::<T>()` through a flow. The built-in template has one stage
today, so `shuyi new` writes no `Flow` yet; the loss would come with its
second one. So a screen that holds another needs a way to say it.

Copies also sit outside the count above: `site/tutorial` (02 to 10) and
its patches 02 and 03, `site/snippets/src/screens.rs`, three skills'
examples, `evals/references/tic-tac-toe` and
`tools/outside-module/probe-game`.

Amended 2026-12-22 (audit): `Screen` gains `held` and `held_mut`, so a
stage inside a `Flow` is still found, and the copies outside `crates`,
`examples` and `templates` are in scope.

## Nick input

None.

## Scope

**In:**
- `crates/ui/src/screen.rs`: `pub trait Screen<G: GameData>: Any`;
  `ScreenStack::find`/`find_mut` (and `Game::screen`/`screen_mut` if
  they exist) upcast to `&dyn Any` and downcast.
- `Screen` gains `held(&self) -> Option<&dyn Screen<G>>` and `held_mut`,
  `None` by default, for a screen that holds another and shows it as its
  own. `find` and `find_mut` test each screen from the top, then the
  screens down its `held` chain, before the next one below.
- `Screen::as_any` and `as_any_mut` are removed, and so is every copy in
  `crates`, `examples` and `templates` (54), and in `site`, `skills`,
  `evals` and `tools`. `Flow`'s pair becomes `held` and `held_mut`,
  returning its stage.
- The fixture move's `leaves`
  (`crates/cli/tests/fixtures/templates/perspectives/moves/`) upcasts its
  `&dyn Screen` instead of calling `as_any`.
- An amendment to ADR-0186 §1 (the `write-adr` skill): the flow passes
  its stage on through `held`.
- No `AsAny` trait.
- `skills/shuyi-screen/SKILL.md` and the book stop telling a screen to
  write `as_any` (`grep -rn as_any skills site`).
- **Breaking:** a game's `fn as_any` in an `impl Screen` no longer
  compiles; the fix is to delete it, or, where it returned a held
  screen's, to write `held` and `held_mut`. game#1416 follows with the
  game's pin move. A screen holding a non-`'static` borrow can't implement
  `Screen` any more: search the engine, its examples and the game first
  and name the result in the notes.
- This PR also moves 3255 to `done/`, its notes naming this ticket: it is
  the same work, kept open because game#1416 waits for its number.
- **Either order with 3294:** if 3294 is done, its `Holder` implements
  `held` and `held_mut` instead of the `as_any` pair, and its probe's
  list changes with them; if not, the template's `Flow` implements them
  (3294 moves them to `Holder`).
- **Either order with 3295:** if 3295 is done, the pause on focus loss
  compares types down the `held` chain and the method that told a
  screen's type goes; if not, nothing to do (3295 reads the chain).
- **From 4132 (done):** `PageHost`'s `as_any` pair
  (`crates/ui/src/screens/pages.rs`) returns the page shown's: it becomes
  `held` and `held_mut`, so the host itself is found too, and its test's
  list of `Screen`'s methods changes with it.

**Out (do not do):**
- Any change to the `Screen` trait but these four methods.
- `crates/ecs`' own `as_any` (not a screen).

### Before and after

Before (54 times, about 4 lines each with blank lines):

```rust
fn as_any(&self) -> Option<&dyn Any> { Some(self) }
fn as_any_mut(&mut self) -> Option<&mut dyn Any> { Some(self) }
```

After: nothing in the screen. `find` does
`(screen as &dyn Any).downcast_ref::<T>()`, where `screen` is the
`&dyn Screen<G>`. The stack holds `Box<dyn Screen<G>>`, and a `&Box`
upcasts too, to the box's own type: that compiles and finds nothing, so
take `as_ref()` first.

About 200 lines go from the engine less about 40 for `held` (estimated),
and about 150 from the game later.

## Implementation steps

1. `Screen<G>: Any`; `held` and `held_mut`; `find`/`find_mut` through
   upcasting and down the chain; drop the two `as_any` methods.
   `find_mut` checks `is::<T>()` before it descends, which the borrow
   checker takes.
2. `Flow` implements `held` and `held_mut`; the fixture's `leaves`
   upcasts; the fixture's `cross`
   (`crates/game/tests/moves/fixture-a-to-fixture-b.rs`) finds its stage
   with `h.screen::<Fixture>()` and `h.screen_mut::<Fixture>()` before it
   presses Confirm.
3. Delete every copy; build every crate, example and template, the
   tutorial's steps, the snippets, the skills' examples, the eval
   reference and the probe game.
4. Update the skills and the book. The tutorial's patches 02 and 03
   carry the copy, and `box-pusher/02-board.md:389` embeds its `as_any`
   anchor: both go, with the text around them. `games-and-screens.md:198`
   and `testing.md` (:74, :531) say a screen needs it. Amend ADR-0186.
5. The PR says game#1416 follows it.

## Acceptance criteria

- [ ] `grep -rn "fn as_any" crates examples templates site skills evals tools`
      finds only `crates/ecs`' own.
- [ ] A game with a `Flow` finds its stage by type, by `screen` and by
      `screen_mut` (the perspectives fixture's move test). It fails with
      `Flow`'s `held` pair left out.
- [ ] Guard (AGENTS.md rule 14): with the trait methods removed, a
      reintroduced `fn as_any` in an `impl Screen` fails to compile; a
      test pushes a screen that writes nothing for it and finds it with
      `find::<ThatScreen>()` and `find_mut`.
- [ ] The existing find tests pass (`options/tests.rs:595`,
      `profiles/tests.rs:416`, `key_bindings/tests.rs:1553` and others).
- [ ] 3255 is in `done/`, its criteria marked done by this ticket.
- [ ] CI's `api` job reports the break, and the completion notes have
      its `Breaking:` line and migration block.
- [ ] The completion notes count the lines removed (about 160 net
      expected).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `find`/`find_mut` on a screen with no `as_any`, and on a stack
  of several screens of different types; a screen held two deep, found by
  both; a holder found as itself.
- Integration: the perspectives fixture's stage found through its `Flow`.

## Completion notes

*(Filled in by the session that completes the ticket.)*

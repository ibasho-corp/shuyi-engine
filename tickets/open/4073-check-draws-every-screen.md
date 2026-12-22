---
id: "4073"
title: "check draws every screen a game lists and names each text key it lacks, all in one answer"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/cli/src/contract/check.rs", "crates/cli/src/basic.rs", "crates/ui/src/ctx.rs", "docs/contract.md"]
---

# 4073 — check draws every screen and names each text key it lacks

## Context

Found by the audit of 2026-12-21. An agent adds a row to its options
screen and forgets the row's English. `check` passes. The game panics
the moment a player opens the screen.

- `check` answers what the data files' loaders found, and nothing else:
  `BasicTools::check` is `self.game.data().err()`
  (`crates/cli/src/basic.rs:392-394`).
- The tools already build every screen a game lists. `controls()` calls
  `BasicGame::every_screen` (`basic.rs:483-498`,
  `crates/platform/src/basic.rs:389`) to read its actions. It draws
  none.
- `Ctx::text` panics in a debug build on a key the source text lacks
  (`crates/ui/src/ctx.rs`, its `debug_assert!`). It stops at the first
  key, so a screen with five missing keys takes five runs to fix.

What is open doesn't cover it. 2351 gives the engine's own keys their
English. 2353 is a walk that a game's tests write, in a made-up
language. 4003 makes a picture of every screen.

## Nick input

None.

## Scope

**In:**
- **`Ctx::text` can collect:** when a tool turns it on, a missing key is
  recorded with the screen being drawn, and the key itself is shown, as
  in a release build. Off, it panics in a debug build, as today.
- **`check` draws each screen of `every_screen` once**, headless, with
  the collector on. Every missing key is an error with a problem code
  (the first free `SH2nnn`), naming the key and each screen that asked
  for it.
- **A screen that panics while it is drawn** is a warning with the
  panic's message and place, through `replay::caught`. It is only a
  warning because a listed screen may need state it wasn't given, and a
  sound game must not fail.
- A game whose tools list no screens gets a limit that says none was
  drawn.
- `docs/contract.md` says what this can't see: a key used only after
  some play, such as the name of a card not in the first hand.
- **Either order with 2351:** if 2351 is done, the engine's own keys
  count as present through its merged English; if not, nothing to do
  (2351 merges its English into the source text, which this reads).
- **Either order with 2353:** if 2353 is done, its walk turns the same
  collector on, so a missing key is one more problem it lists; if not,
  nothing to do (2353 does that when it lands).

**Out (do not do):**
- Playing the game to reach more screens: 2353 and 3479.
- Cut text, contrast and pictures: 2353, 3483 and 4003.
- Keys missing from a language pack: `lang-status`.

**Estimated size:** about 300 lines (code 120, tests 130, docs 50).

## Implementation steps

1. The collector in `Ctx`, off by default.
2. The draw of each screen in `BasicTools`, behind a provided method of
   `GameTools` that other games may offer.
3. The errors and warnings in `contract/check.rs`, the code and its
   page.
4. The docs.

## Acceptance criteria

- [ ] A blank game with an options screen, one of its keys removed from
  `en.ron`: `check` fails and names the key and the screen.
- [ ] Three keys removed: one `check` names all three.
- [ ] A listed screen that panics without its state gives a warning, and
  `check` still passes.
- [ ] Every template's new game and every example passes `check`.
- [ ] Outside `check`, a missing key still panics in a debug build.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the collector on and off.
- Integration: the criteria above, on a blank game and a toy with two
  screens.

## Completion notes

*(Filled in by the session that completes the ticket.)*

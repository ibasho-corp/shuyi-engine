---
id: "4073"
title: "check draws every screen a game lists and names each text key it lacks, each placeholder nothing fills and each plural given no number, all in one answer"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-31
touches: ["crates/cli/src/contract/check.rs", "crates/cli/src/basic.rs", "crates/ui/src/ctx.rs", "docs/contract.md"]
---

# 4073 — check draws every screen and names each fault of its text

## Context

Found by the audit of 2026-12-21. An agent adds a row to its options
screen and forgets the row's English. `check` passes. The game panics
the moment a player opens the screen.

- `check` answers what the data files' loaders found, and nothing else:
  `BasicTools::check` is `self.game.data().err()`
  (`crates/cli/src/basic.rs:392-394`).
- The tools already build every screen a game lists. `controls()` calls
  `BasicGame::every_screen` (`basic.rs:483`,
  `crates/platform/src/basic.rs:415`) to read its actions. It draws
  none.
- `Ctx` panics in a debug build on a key the source text lacks. It stops
  at the first key, so a screen with five missing keys takes five runs to
  fix. There are two `debug_assert!`s for it, in `text` and in
  `text_styled_with_keys` (`crates/ui/src/ctx.rs:1075` and `:1154`).
  `text_with`, `text_styled` and `label` all end in the second and never
  reach the first.

The other half of the mistake is silent in every build. The text says
`{n}` and the screen passes `count`: the player reads `{n}`
(`fill_form`, `crates/ui/src/text.rs:244`). Or the text is
`{n, plural, one {# key} other {# keys}}` and the screen passes
`&n.to_string()`: text always picks `other`, so the player reads "1 keys"
(`Choice::pick`, `crates/assets/src/message.rs:736`).
`check_key_placeholders` leaves a lowercase name alone, as a value no
file can know.

What is open doesn't cover it. 2351 gives the engine's own keys their
English. 2353 is a walk that a game's tests write, in a made-up
language, which copies placeholders as they are. 4003 makes a picture of
every screen.

Amended 2026-12-22 (audit): the collector covers every text call of `Ctx`,
not `Ctx::text` alone, and unfilled placeholders, plurals with no number
and characters no face draws are found in the same draw.

## Nick input

None.

## Scope

**In:**
- **`Ctx` can collect the faults of its text**, when a tool turns it on:
  - *a missing key*: one private function checks that a key exists, and
    `text` and `text_styled_with_keys` both call it in place of their
    `debug_assert!`s. On, it records the key and shows the key itself, as
    a release build does. Off, it panics in a debug build with today's
    message, which a test reads (`crates/ui/src/ctx/tests.rs:94`);
  - *an unfilled placeholder*: a `{name}` that neither the arguments, the
    built-in `device` and `target` nor a key's name fills;
  - *a plural with no number*: a plural or selectordinal whose value is
    missing, or is text that reads as an `i64`. A larger number is lent as
    text by design, so it is no fault.

  The last two are found in `Ctx`'s private `fill_styled`, which every
  filled text goes through, `fill_text`'s included. What is drawn doesn't
  change (ADR-0127 points 3 and 4), and with the collector off nothing
  more is read.
- **`check` draws each screen of `every_screen` once**, headless, with
  the collector on. Every fault is an error with a problem code of its
  kind (the first free `SH2nnn`s), listed once for each key, naming the
  key (or the text, for `fill_text`, which has no key), the placeholder,
  the names the screen passed, and each screen that drew it.
- **The draw is one function** that hands each drawn screen to what the
  caller gives it, so a later check of every screen joins the same pass.
- **A screen that panics while it is drawn** is a warning with the
  panic's message and place, through `replay::caught`. It is only a
  warning because a listed screen may need state it wasn't given, and a
  sound game must not fail.
- A game whose tools list no screens gets a limit that says none was
  drawn.
- `docs/contract.md` says what this can't see: a key used only after
  some play, such as the name of a card not in the first hand; and a text
  filled with no `Ctx`, by the free functions `fill`, `fill_values` and
  `fill_styled`, or shown raw from `Ctx::text`.
- **Either order with 2351:** if 2351 is done, the engine's own keys
  count as present through its merged English; if not, nothing to do
  (2351 merges its English into the source text, which this reads).
- **A character no face draws:** while `check` draws each screen, it also
  reads the drawn text runs' missing characters and warns once per font
  and character, naming the screen and the run's text. A static check of
  every text against every font would be noisy, since a language whose
  text is drawn in cells would warn about each character.
- **From 4195 (done):** read `TextRun::missing` from the drawn frame, of
  `GlyphBuffer::texts` and of its backdrop's scene, as
  `Game::log_missing` (`crates/ui/src/game.rs`) does for the log of a debug
  build. A run of which nothing shows, such as one in a font that lacks `?`
  too, keeps no `TextRun`, so neither names it.

**Out (do not do):**
- Cut text on the listed screens, found by drawing them once more in the
  pseudo-language, and the walk that turns this ticket's collector on
  (2353 does both, and is blocked by this ticket).
- Playing the game to reach more screens: 2353 and 3479.
- Cut text, contrast and pictures: 2353, 3483 and 4003.
- Keys missing from a language pack: `lang-status`.
- A log line for an unfilled placeholder while a game is played.
- A `play.ron` scenario's last frame: this draws the listed screens only.

**Estimated size:** about 450 lines (code 190, tests 200, docs 60).

## Implementation steps

1. The collector in `Ctx`, off by default. `text` takes `&self`, so it
   sits behind a cell. `Message::args` (`crates/assets/src/message.rs`)
   lists a message's arguments with their kinds; a plain text's come from
   `split_tokens`.
2. The draw of each screen in `BasicTools`, behind a provided method of
   `GameTools` that other games may offer. `every_screen` makes them all
   on one `Ctx`, and a `Game` takes its `Ctx`, so each screen drawn needs
   a `Ctx` of its own.
3. The errors and warnings in `contract/check.rs`, the codes and their
   pages.
4. The docs.

## Acceptance criteria

- [x] A blank game with an options screen, one of its keys removed from
  `en.ron`: `check` fails and names the key and the screen.
- [x] Three keys removed, one drawn by `text`, one by `text_with` with a
  placeholder and one by a `Label::Key`: one `check` names all three as
  errors, with no warning of a panic.
- [x] A screen that passes `count` to a text with `{n}` fails `check`,
  which names the key, `n` and `count`.
- [x] A screen that passes `"1"` to a plural fails `check`; one that
  passes `1`, or a number past an `i64`, doesn't.
- [x] Guard: a test finds the message "text key not in the source text"
  once in `crates/ui/src`, its test files left out.
- [x] A listed screen that panics without its state gives a warning, and
  `check` still passes.
- [x] A screen that draws a character no font can draw gets one warning
  (`SH2017`) naming it and the screen; one whose characters all draw
  gets none.
- [x] Every template's new game and every example passes `check`.
- [x] Outside `check`, a missing key still panics in a debug build.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the collector on and off, each kind of fault, and the same text
  drawn either way.
- Integration: the criteria above, on a blank game and a toy with two
  screens.

## Completion notes

`Ctx::collect_text_faults` collects a missing key, a placeholder nothing
fills and a plural with no number; `check` draws each listed screen once
(`GameTools::draw_screens`, made of `draw_each_screen`) and lists them as
`SH2014`, `SH2015` and `SH2016`. A panic is a warning.

Deviations:

- The codes are `SH2014` to `SH2016`: the open ticket 2144 plans
  `SH2011` to `SH2013`.
- `Ctx` had a third `debug_assert!`, in `text_styled_with_spans`; all
  three call the one check now.
- The draw is a public function, `draw_each_screen`, so hello-grid, which
  has tools of its own, draws its screens with it; the grid template's
  tools pass `draw_screens` on.
- `BasicGame::game_at` makes the game at a listed screen.
- 4195 landed first, so `check` also warns of a character no font of a
  text run can draw (`SH2017`), once for each font and character.
- The engine's own `keys.*` are named too when a game's English lacks
  them: naming a key reads them, and a debug build panics there.

Size: 1,408 counted lines, under the 1,500 limit; the collector and the
draw test each other only together.

Follow-ups: none
Guard: `the_missing_key_message_is_written_once` in `shuyi-ui`
Skills: `shuyi-screen` says what `check` draws.
Book: `games-and-screens.md`'s missing key case is updated.
Behaviour: shuyi-cli: `check` draws the listed screens and fails on a missing text key, an unfilled placeholder or a plural with no number, and warns of a character no font can draw.

A game with a `GameTools` of its own keeps passing, with a `limits`
line, until it passes the draw on at its next update (the grid template,
the eval's reference and the book's project do already):

```rust
fn draw_screens(&self, each: &mut dyn FnMut(DrawnScreen<'_>)) -> Option<Result<(), String>> {
    self.basic().draw_screens(each)
}
```

A new grid game's own test expects no warning, so tools written over the
template's must give it.

No break. Nothing in the game must change for the API (new items and a
provided method); a screen of the game's with such a fault now fails
`check`, and a game with tools of its own gets a `limits` line until it
gives `draw_screens`.

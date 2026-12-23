---
id: "4617"
title: "A game on the short path turns on key caps and paints the focused row with one builder call each"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4617 — Key caps and the focused row on the short path

## Context

From the audit of 2026-12-22, read in the code. The book teaches three
looks as methods a game writes in its `GameData`:

- key caps, `fn key_caps(&self)` (`site/content/learn/book/actions.md:116`);
- `panel_look`, the engine's boxes (`frame-and-skins.md:90`);
- `focus_row`, the focused row of those boxes (`frame-and-skins.md:106`).

A game made by `shuyi new` can't write any of them. Its data is the
engine's `BasicData` (`crates/ui/src/basic.rs`), whose `impl GameData`
(lines 406 to 448) overrides none of the three, and Rust refuses a second
`impl GameData for BasicData<…>` in the game. `BasicGame`
(`crates/platform/src/basic.rs`) has builders for the scale, the console,
the controller and the background, and none for these. Neither page says
so, and neither does chapter 6's list of what outgrows the short path
(`games-and-screens.md:600`).

So an agent that follows the page meets a compile error. Its way on is a
`GameData`, `Ctx::new`, `Game::new`, an `AppConfig` and a `Start` of the
game's own, and the loss of `BasicReload` and `BasicTools`, for one key-cap
style. No example or template uses any of the three: only the engine's
test toy does.

**Two of the three are the gap.** 2235 lets a short-path game frame every
engine box by a file, and 4103 gives the engine's screens a frame, a cursor
and colours as data. Nothing planned gives key caps or the focused row.

## Nick input

None.

## Scope

**In:**
- `BasicGame::key_caps(KeyCapStyle)`: `GameData::key_caps` then answers it.
  Until said, `None`, as today.
- `BasicGame::focus_row(hook)`, a plain `fn` pointer like the type's other
  hooks: `fn(&Ctx<BasicData<A, T>>, &mut GlyphBuffer, &FocusRow)`, with a
  type alias beside `Screens` and `Modules`. Until said, nothing is painted
  over the bar.
- Both are kept in `BasicData`, set by a builder of its own as
  `BasicData::scale` is, so a game that builds its data by hand has them
  too. They outlive a reload, which changes the data in place.
- The two pages show the builder first, in a snippet of Moon Garden that is
  built and tested, and the `GameData` method second. `frame-and-skins.md`
  says that `panel_look` still needs a `GameData` of the game's own.
- The `shuyi-screen` and `shuyi-input` skills name the builder where they
  name the look, if they do.

**Out (do not do):**
- A builder for `panel_look`: 2235 and 4103 give frames and colours as
  files. If one is still missed after them, it is a new ticket.
- Settings, a font table and colour themes on the short path: 4162.
- Turning key caps on in the template: how a new game looks is another
  question.
- A list of every `GameData` method with a reason why it has no builder.

**API:** additive. No `Breaking:` line. The worker searches the game for
`BasicGame` first, and says what it finds.

## Implementation steps

1. `BasicData`: two private fields and their builders. `GameData::focus_row`
   is a function without `self`, so `BasicData`'s reads the pointer through
   `ctx.game`. Check that `derive(Debug)` still holds with the pointer, or
   write it by hand as `BasicReload` does.
2. `BasicGame`: the two fields, their builders, and `data()` passing them
   on beside `scale`.
3. Doc examples on both builders. `cargo xtask api` lists the new items.
4. The snippets, the pages and the skills. `actions.md` is capped at 2,850
   words and `frame-and-skins.md` at 4,650: replace text, don't add to it.

## Acceptance criteria

- [ ] In a `BasicGame` test, `.key_caps(KeyCapStyle::new())` makes the help
      line of a screen draw caps, and the same game without it draws the
      frame it draws today.
- [ ] In a `BasicGame` test, a `focus_row` hook that changes a cell's colour
      shows on the focused row of a `Menu` and of the Options screen.
- [ ] After `BasicData::reload` with a changed palette, both are still on.
- [ ] Every golden and snapshot of the template and the examples is
      unchanged.
- [ ] The two pages' code is a snippet that CI builds.
- [ ] The book's chapter is updated (2802): `actions.md` and
      `frame-and-skins.md`.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-ui`): `BasicData` with and without each, and after a reload.
- Integration (`shuyi-platform`): the two harness tests above.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line.)*

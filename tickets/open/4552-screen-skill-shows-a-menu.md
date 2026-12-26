---
id: "4552"
title: "The shuyi-screen skill shows a working menu in code, and docs and the glossary lead to it"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["skills/shuyi-screen/**", "site/data/how-do-i.toml", "site/content/learn/book/glossary.md"]
---

# 4552 — The shuyi-screen skill shows a working menu in code

## Context

Found by the audit of 2026-12-22. Nearly every game writes a menu, and the
skill's description opens with "Use when adding a menu, a title". Its body
only names `Menu` and its `MenuItem`s in a list of widgets
(`skills/shuyi-screen/SKILL.md:326`). It never names `MenuEvent`,
`Menu::ACTIONS`, `handle_with_sound` or `menu::glyph::paint`.

A search of `skills/`, `site/` and `templates/` for `Menu<`, `MenuItem` and
`Menu::new` finds no code that builds a `Menu`. The places an agent looks
lead elsewhere:

- The glossary's rows for `Menu` and *Widget*
  (`site/content/learn/book/glossary.md:106` and `:88`) link to step 6 of
  the box pusher, which teaches `LevelSelect`.
- `site/data/how-do-i.toml` has no row for a menu.
- The worked menus are Hello, Grid's
  (`examples/hello-grid/src/screens.rs:143-200`, `src/skin.rs:109`), and
  neither the skill nor the glossary names them.

In the one recorded smoke run, 5 of the logged reads of the engine's source
were for exactly this (`evals/smoke/91fefa9b.md`, the row of lines 81, 83,
86, 88 and 90): `Menu::new`, Hello, Grid's title and skin, and
`menu::glyph::paint`. It is one run, but the largest single cause in it.

## Nick input

None.

## Scope

**In:**
- **A menu screen in the skill's worked example**, `example/menu.rs`, with
  its test `example/menu_test.rs`. It has the shape of Hello, Grid's title:
  - a `Menu<Choice>` built from `MenuItem::keyed(..).with_value(..)`;
  - its actions declared from `Menu::<Choice>::ACTIONS`;
  - each action given to `handle_with_sound`, then the frame's pointer to
    `point_with_sound`;
  - a `match` on `MenuEvent::Chosen` and `MenuEvent::Cancelled`;
  - `menu.view()` in its view, painted with `menu::glyph::size` and
    `menu::glyph::paint`.

  One row opens the about screen that the example has already, and one goes
  back.
- **A section *A menu*** in the skill: about 25 lines cut from that file,
  and a link to it and to `examples/hello-grid/src/screens.rs`.
- **Room for it:** the widgets list keeps names and one clause each. The
  `SKILL.md` doesn't grow. **Either order with 4551:** if 4551 is done, the
  skill's cap follows the 5 % rule; if not, keep the file at or under
  today's 17,369 bytes.
- **Either order with 4197** (`Menu::update` takes a frame's pointer and
  keys in one call): if 4197 is done, the example and the section use
  `update` in place of the two calls; if not, nothing to do (4197 moves
  them).
- `how-do-i.toml`: a row `make a menu`, `main menu`, `menu screen`, going to
  `skill/shuyi-screen`.
- The glossary's `Menu` row links chapter 6 first, and says that step 6 is a
  list of levels.

**Out (do not do):**
- An engine title screen, and menus that work by the mouse in the template:
  4083. This example stays the way to write any other menu.
- The cookbook's `menu` recipe: 2786.
- `PopupMenu` in the skill: 3428.
- The other how-do-I rows, `title screen` and `pause menu` among them: 4071.
- Any change to `Menu`.

## Implementation steps

1. Read `crates/ui/src/widgets/menu.rs` (its module docs and `ACTIONS`,
   `handle_with_sound`, `point_with_sound`), Hello, Grid's `Title` and
   `centred_menu`, and the skill's `example.ron`.
2. **Extend `example.ron`; don't add a second script.** Each script makes a
   game of its own and builds it in CI. The title's Confirm opens the menu
   in place of the about screen, and the menu opens the about screen. Its
   `run` steps and `about_test.rs` follow.
3. The skill's section, the shorter widgets list, the version raised.
4. The how-do-I row and the glossary.
5. `cargo shuyi check-skills skills`, `cargo xtask skill-examples` on this
   skill, and `check-context --game`.

## Acceptance criteria

- [ ] The worked example's test chooses a row by the keys and another by
      `h.click_text`, and leaves by Cancel.
- [ ] The example passes `check --target all`, `check-text`, `lint`, fmt,
      clippy and its tests in CI's `skills` job.
- [ ] `shuyi docs make a menu` and `shuyi docs main menu` answer the how-do-I
      row.
- [ ] A reader of `SKILL.md` alone sees every call the example's menu makes.
- [ ] `skills/shuyi-screen/SKILL.md` is no larger than before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Integration: the skill's worked example, with the new test in it.
- Unit: the existing how-do-I test
  (`every_how_do_i_row_goes_to_a_chunk_of_the_corpus`) over the new row.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and a `Follow-ups:` line.)*

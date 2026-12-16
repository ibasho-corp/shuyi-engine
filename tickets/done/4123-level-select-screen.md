---
id: "4123"
title: "A ready-made level select"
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

# 4123 — A ready-made level select

## Context

The release smoke test's task asks for "a menu of the levels"
(`evals/tasks/box-pushing.ron`), and the outside review of 2026-12-16
found the result long for a Sokoban. In the reference
(`site/tutorial/10-ship`), the level menu and the progress it keeps are
140 of 975 code lines (2921's script, 2026-12-16):

- `levels.rs` (101): `LevelWon`, `Choice`, `LevelMenu` with its `menu`
  (one `MenuItem::keyed("levels.level")` a level, open up to the
  furthest reached, and Options), and its `Screen`. `update` drives the
  `Menu`, pushes the board or the options, and pops on Cancel.
  `uncovered` takes a `LevelWon`, moves the focus on and saves. `draw`
  centres a title, the menu and a help line.
- `progress.rs` (39): a `SaveFormat` `Progress { version, furthest }`
  under the storage key `progress`, with `saved`, `furthest` and
  `reached`.

Nothing in it is the box pusher's own. Every game with levels writes
the same screen: the smoke agent did (`crates/game/src/stages/boxes`),
and 3611's game shell plans one more as template code. The engine
already ships ready-made overlays the same way (`PauseMenu` and
`RunOver`, `crates/ui/src/screens/run.rs`, 3275), with text keys as
consts and a view a skin paints.

## Nick input

None.

## Open questions

- Q1 [technical] How does `LevelSelect` learn the number of levels? | default: a `fn(&Ctx<G>) -> usize`, since a short-path game holds its levels in `ctx.game.own` | settled by agent: `LevelCount<G>` in `crates/ui/src/screens/levels.rs`, as the default
- Q2 [technical] What does the book's chapter 07 (saves) teach once the engine keeps the progress? | default: what `LevelSelect` keeps and where (`saves-and-settings.md`), and a game's own `SaveFormat` shown in prose with a link to that page. Step 07 adds no `progress.rs` | settled by agent: moved to 4125 with chapter 07 (its Q1); `saves-and-settings.md`'s *How far the player got* says what `LevelSelect` keeps and where
- Q3 [technical] Does a failed write show the player anything? | default: no. As in the tutorial, it loses only the progress, and it is logged at warning level through `Ctx::log` | settled by agent: `LevelSelect::uncovered`, a `Warn` line in the `Storage` category, as the default

## Scope

**In:**
- `crates/ui/src/screens/levels.rs`, beside `run.rs`:
  - `LevelWon(pub usize)`, the result a level's screen pops with when
    it is won;
  - `LevelSelect<G>`:
    `LevelSelect::new(count: fn(&Ctx<G>) -> usize, open: fn(&mut Ctx<G>,
    usize) -> Box<dyn Screen<G>>)`, with
    `.with_options(fn(&Ctx<G>) -> Vec<OptionRow<G>>)` (an Options item
    that opens the `OptionsScreen`) and `.kept_as(&'static str)` (the
    storage key, `progress` by default). Levels past the furthest
    reached are listed but disabled. Confirm opens one, Cancel pops,
    and `uncovered` with a `LevelWon` opens the next and keeps it. It
    reads the progress the first time it is updated or drawn (`new`
    has no `Ctx`);
  - `LevelProgress`, the `SaveFormat` it keeps, with the tutorial's
    shape;
  - `LevelSelectView` (plain data) and its glyph painter, as
    `run/view.rs` and `run/glyph.rs` do;
  - text-key consts `LEVELS_TITLE`, `LEVELS_LEVEL` (argument `n`),
    `LEVELS_OPTIONS` and `LEVELS_HELP`. Their English goes in the
    game's `en.ron`, as the run screens' does, until 2351.
- The shuyi-screen skill's list of ready-made screens, the book's
  *Games and screens* and `saves-and-settings.md`.

**Out (do not do):**
- Level to level with checkpoints, and save slots: 3611 and 3276.
- Worlds, stars or a score per level.
- Built-in English for its keys: 2351.
- The book's steps 06 to 10 and chapters 06 and 07: split off to 4125.

**Estimated size:** about 1,300 lines (code 350, tests 350, the
tutorial 200, the book and docs 400).

**Split:** past 1,000 lines, split off steps 4 and 5 (the book's steps
06 to 10 and chapters 06 and 07) into a new ticket: done, 4125.

## Implementation steps

1. Read `crates/ui/src/screens/run.rs` and `run/` (a ready-made
   screen, its view and painter, its text keys), and the tutorial's
   `levels.rs` and `progress.rs`.
2. Write `levels.rs` with `LevelWon`, `LevelProgress`, `LevelSelect`
   and the view, generic over `G: GameData`, and its painter.
3. Test it with a toy game in `crates/ui/src/screens/levels/tests.rs`:
   the menu, the focus, a won level opening the next, progress kept
   across a new `LevelSelect` over the same storage, and a damaged save
   reading as no progress.
4. The docs and the skill.

## Acceptance criteria

- [ ] ~~`site/tutorial/10-ship` has no `levels.rs` and no `progress.rs`,
      and its code lines are at least 110 fewer than 975.~~ (not done: moved to 4125)
- [ ] ~~The smoke task's checks still pass on the reference
      (`cargo xtask eval-reference --all` in CI).~~ (not done: moved to 4125; this PR leaves the reference as it was)
- [x] Winning level 1 in a test opens level 2 in the select and keeps
      `furthest: 1`. A new `LevelSelect` over the same storage starts
      with level 2 in focus.
- [x] A save of another version, or one that doesn't parse, reads as no
      progress, never as a crash.
- [x] Cancel pops, and Options opens the `OptionsScreen` with the rows
      given.
- [ ] ~~`cargo xtask tutorial-steps --check` passes. If 3464 is done,
      box-pushing's row is lowered.~~ (not done: moved to 4125)
- [x] The new public types follow ADR-0039.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases in step 3, and the view's rows.
- Snapshot / integration: the select's glyph frame on a 40 × 24
  console and on a Playdate's 15 rows.

## Completion notes

What was done:

- `shuyi_ui::screens::levels`: `LevelWon(pub usize)`; `LevelProgress {
  version, furthest }` (`#[non_exhaustive]`, a `SaveFormat` of version
  1, `new`, and `read`, `furthest` and `reached` over a `&dyn Storage`
  and a key); `LevelSelect<G>` with `new(count, open)`, `with_options`,
  `kept_as`, `key`, `focus(ctx)`, `furthest(ctx)` and `view(ctx)`;
  `LevelSelectView` (kind 3 of ADR-0039); `glyph::paint`; the consts
  `LEVELS_TITLE`, `LEVELS_LEVEL`, `LEVELS_OPTIONS`, `LEVELS_HELP` and
  `PROGRESS_KEY`; the type aliases `LevelCount<G>` and `OpenLevel<G>`.
  `LevelWon` is listed `plain` and `LevelSelect` `private` in
  `tools/exhaustive.ron`.
- The menu reacts to the keys and the pointer, with the menu's sounds,
  as the run overlays do. A won level opens the next (the last stays
  the last), moves the focus there and keeps it only if it is further
  than what is kept; a write that fails is logged as a warning in the
  `Storage` category and the select goes on. A save past the last
  level opens the last.
- The painter clears the console, centres the title (row 3 on 24 rows
  or more, row 1 below that), the menu a blank row under it, and the
  help on the last row; a menu taller than the rows between scrolls
  around the focus (`window_for`), so a Playdate's 15 rows show twelve
  levels with a `▼`.
- Tests (`crates/ui/src/screens/levels/tests.rs`, 21): the rows and
  their state, Down skipping the levels not reached, Confirm, Cancel,
  Options and its rows, the criterion's win and new select, a later
  launch over a `FaultyStorage`, an earlier win, other results, four
  damaged or other-version saves, a save past the last level, a failed
  write's warning, a failed read not written over, `kept_as`, no levels,
  the name and actions, the `Debug`, the view's debug snapshot and two frames.
  `screens/tests.rs`' check that logic names no cells covers
  `levels.rs`.
- Docs: the book's *Games and screens* (the engine's own screens) and
  *Saves and settings* (*How far the player got*), and the
  `shuyi-screen` skill's list.

Deviations:

- Split at the ticket's **Split** point: the code and tests came to 817
  counted lines, and the tutorial's patches and two chapters would have
  taken it near 1,500. Steps 4 and 5 (the book's project, chapters 06
  and 07, the 10-ship and tutorial-steps criteria and Q2) moved to
  4125, unwritten; 3464's clause now waits on 4125.
- The tests are in `crates/ui/src/screens/levels/tests.rs`, beside the
  run overlays' `run/tests.rs`, rather than `screens/tests.rs`, which
  only gained `levels.rs` in its check.
- `docs/screens.md` doesn't exist: the skill's list and the book's
  *Games and screens* are the homes of the ready-made screens.
- `LevelSelect::new` takes no `Ctx`, as the ticket's signature says, so
  the select reads the progress when first updated or drawn, and
  `focus` and `furthest` take the `Ctx`. `LevelProgress`'s functions
  take the storage key, for `kept_as`.
- The snapshot on the default console is on a 40 × 24 one (the basic
  game's tests use 48 × 24; the toy's own is 40 × 20).

Breaking: none, the PR only adds to `shuyi-ui`'s API.

Book: the *Games and screens* and *Saves and settings* chapters name the
select, its keys and what it keeps; chapters 06 and 07 move to 4125.

Skills: `shuyi-screen` lists the select, its keys and `LevelWon`.

Guides: none, a ready-made screen adds no direction, module or move.

Found along the way: `main`'s ticket lint fails on `tools/flaky.ron`,
which lists the macOS Ogg slowdown cell twice (#1011 and #1013 merged
one after the other). This PR doesn't touch it; 4219 fixes it
(ibasho-corp/shuyi-engine#1018).

Follow-ups: 4125

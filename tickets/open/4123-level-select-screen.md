---
id: "4123"
title: "A ready-made level select"
type: feature
milestone: After MVP
tier: 2
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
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

- Q1 [technical] How does `LevelSelect` learn the number of levels? | default: a `fn(&Ctx<G>) -> usize`, since a short-path game holds its levels in `ctx.game.own` | open
- Q2 [technical] What does the book's chapter 07 (saves) teach once the engine keeps the progress? | default: what `LevelSelect` keeps and where (`saves-and-settings.md`), and a game's own `SaveFormat` shown in prose with a link to that page. Step 07 adds no `progress.rs` | open
- Q3 [technical] Does a failed write show the player anything? | default: no. As in the tutorial, it loses only the progress, and it is logged at warning level through `Ctx::log` | open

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
    and `uncovered` with a `LevelWon` opens the next and keeps it;
  - `LevelProgress`, the `SaveFormat` it keeps, with the tutorial's
    shape;
  - `LevelSelectView` (plain data) and its glyph painter, as
    `run/view.rs` and `run/glyph.rs` do;
  - text-key consts `LEVELS_TITLE`, `LEVELS_LEVEL` (argument `n`),
    `LEVELS_OPTIONS` and `LEVELS_HELP`. Their English goes in the
    game's `en.ron`, as the run screens' does, until 2351.
- The book's steps 06 to 10 use it: `levels.rs` and `progress.rs` go,
  and the board pops the engine's `LevelWon`. Chapters `06-levels.md`
  and `07-save.md` are rewritten.
- `docs/screens.md` or the `shuyi-screen` skill's list of ready-made
  screens, and `saves-and-settings.md`.

**Out (do not do):**
- Level to level with checkpoints, and save slots: 3611 and 3276.
- Worlds, stars or a score per level.
- Built-in English for its keys: 2351.

**Estimated size:** about 1,300 lines (code 350, tests 350, the
tutorial 200, the book and docs 400).

**Split:** past 1,000 lines, split off steps 4 and 5 (the book's steps
06 to 10 and chapters 06 and 07) into a new ticket.

## Implementation steps

1. Read `crates/ui/src/screens/run.rs` and `run/` (a ready-made
   screen, its view and painter, its text keys), and the tutorial's
   `levels.rs` and `progress.rs`.
2. Write `levels.rs` with `LevelWon`, `LevelProgress`, `LevelSelect`
   and the view, generic over `G: GameData`, and its painter.
3. Test it with a toy game in `crates/ui/src/screens/tests.rs`: the
   menu, the focus, a won level opening the next, progress kept across
   a new `LevelSelect` over the same storage, and a damaged save
   reading as no progress.
4. The tutorial: patch steps 06 and 07 so they use `LevelSelect`, and
   re-record 06 to 10 (`cargo xtask tutorial-steps --record 06` and so
   on). `stages.rs`' first screen and `title.rs` push it.
5. Rewrite chapters 06 and 07, keeping their anchors or moving them.
6. The docs and the skill.

## Acceptance criteria

- [ ] `site/tutorial/10-ship` has no `levels.rs` and no `progress.rs`,
      and its code lines are at least 110 fewer than 975.
- [ ] The smoke task's checks still pass on the reference
      (`cargo xtask eval-reference --all` in CI).
- [ ] Winning level 1 in a test opens level 2 in the select and keeps
      `furthest: 1`. A new `LevelSelect` over the same storage starts
      with level 2 in focus.
- [ ] A save of another version, or one that doesn't parse, reads as no
      progress, never as a crash.
- [ ] Cancel pops, and Options opens the `OptionsScreen` with the rows
      given.
- [ ] `cargo xtask tutorial-steps --check` passes. If 3464 is done,
      box-pushing's row is lowered.
- [ ] The new public types follow ADR-0039.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the cases in step 3, and the view's rows.
- Snapshot / integration: the select's glyph frame on the default
  console and on a Playdate's 15 rows. The tutorial's `tests/it`
  walk-through still passes.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

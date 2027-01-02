---
id: "4083"
title: "A new game's title is a menu that works by the mouse and the keys, with its pause, options, key bindings, credits and run-end screens wired, and so are the box pusher's, Snake's and Trails'"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: high
status: todo
blocked_by: ["4080", "3201"]
nick_input: none
completed:
---

# 4083 — A new game's title and menus work by mouse and keys

> **For 0.3.0** (Nick, 2027-01-02, `docs/decisions.md`, D-2027-01-02.1). A new game's title works by mouse, pad and keys, and holds one thing to do first. Nothing else changes.

## Context

Found by the audit of 2026-12-21. Two gaps in the same files:

- **The title ignores the mouse.**
  `templates/shuyi-default/base/crates/game/src/title.rs` reads only
  `input.actions`. So do the titles of Snake
  (`examples/snake/src/screens.rs`), Trails
  (`examples/trails/src/screens.rs`) and the book's box pusher
  (`site/tutorial/10-ship/crates/game/src/title.rs`). The word "pointer"
  is in none of their source. The engine has what they need:
  `Menu::point_with_sound` (`crates/ui/src/widgets/menu.rs:381`) and, for
  tests, `Harness::click_text` (`crates/platform/src/harness/pointer.rs`).
- **The ship bar asks for screens nothing opens.** The base `play.ron`'s
  `ship` part names the screens `pause`, `options`, `key_bindings` and
  `credits`. A new game has only a title, and the grid stage's Cancel pops
  straight to it. The engine already has `PauseMenu`, `RunOver`,
  `OptionsScreen` and `KeyBindingsScreen`. One person who wired them to
  pass the bar wrote 236 lines and copied 67 text keys.

The rest of the shell is 3611: Continue, save slots, level order,
checkpoints, loading and 4103's look. It builds on this ticket.

**The template has no room for this code.** `tools/line-budget.ron` caps
a new `blank` game at 220 lines of code, it has 220 today, and the number
only goes down. So the title menu is an engine screen, and the template's
`title.rs` gets shorter.

**Key bindings needs 4080 first.** A new game with no door plays on
`UiAction` (`crates/cli/src/template/stages.rs:216`), and
`KeyBindingsScreen::all` lists no row for it today. Wired before 4080, the
screen would open empty in every new game, and the ship bar's `settings`
would still pass, as it looks for the screen's name alone.

Amended 2026-12-22 (audit): 4080 and 3201 are blockers, so no plain credits screen is written; a test opens Key bindings and rebinds a move, the title takes 4103's look, and the split is made at the start.

## Nick input

None.

## Scope

**In:**
- **An engine title screen** in `shuyi_ui::screens`: a name, a subtitle
  and a `Menu` of rows. A game gives what Play opens and which of Options
  and Credits it has. Quit shows only where `ctx.platform.can_quit()`.
  Play is in focus first, so `act("Confirm")` still starts a game. Cancel
  still quits where the platform can. Keys and the pointer both choose a
  row. Its view is plain data with a glyph painter, like `PauseMenu`'s.
- **The template.** `title.rs` uses it, in `blank` too: with no stage,
  there is no Play row. Options opens `OptionsScreen`, which has a row to
  Key bindings, `KeyBindingsScreen::all(ctx)`. The labels of the six moves
  are 4080's.
- **The grid stage.** Cancel opens `PauseMenu`, and a run ends on
  `RunOver`. `play.ron`'s own steps still pass, and the menu paths are
  scenarios in it.
- **Credits.** The title's Credits row opens the engine's `CreditsScreen`
  (3201), given the template's `Credits`. A new game's list is empty, and
  the screen then says so.
- **The examples.** Snake and Trails use the engine's title. The box
  pusher's step 1 does too, and the later steps are made again from it
  (`cargo xtask tutorial-steps`, ADR-0168). The step 1 page of the book
  follows, since it explains `title.rs` line by line.
- **In the same files:** Trails uses the engine's `TerrainNames`
  (`crates/core/src/grid.rs`), and its own `terrain_named`
  (`examples/trails/src/rules.rs`) goes. Snake's README says 937 lines
  where the counter says 780, so both READMEs name the command that counts
  (`cargo xtask template-lines examples/snake`) and no number.
- **Either order with 2351:** if 2351 is done, the engine's English has
  the new keys and the template copies none. If not, put them in the
  template's `en.ron`, and 2351 moves them.
- **Either order with 2850:** if 2850 is done, step 1 is made from the
  template: change the template, run `cargo xtask tutorial-steps --write`,
  and `--record` a step whose patch stops applying. If not, change both by
  hand, and 2850 then makes step 1 from the template.
- **Either order with 4403:** if 4403 is done,
  `site/content/learn/book/quick-start.md` shows the answer of `cargo shuyi
  run --frames 30` on a new blank game, and CI's `templates` job compares
  the two: print it again from the new title, and check that the page's
  first change to `en.ron` still shows; if not, nothing to do (4403 prints
  the answer from the title it finds).
- **Either order with 4085:** if 4085 is done, the title's tests are in the
  template's `tests/title.rs`: change them there. If not, change them in
  `tests/it/main.rs`, and 4085 moves them.
- **Either order with 4081:** if 4081 is done, `play.ron`'s `ship:` gives
  the route to each screen wired here. If not, nothing to do: 4081 adds
  the routes.
- **Either order with 4159:** if 4159 is done, the grid stage's pause menu
  has its Options row. If not, 4159 adds it.
- **Either order with 4103:** if 4103 is done, the engine's title takes its
  look, as `PauseMenu` does. If not, 4103 gives it one.

**Out (do not do):**
- The look's format and the built-in looks: 4103.
- Continue, slots, levels, checkpoints and loading: 3611.
- A mark to leave an engine screen by the mouse: 4134 (done).
- A game with no Key bindings screen: 4051.

**Estimated size:** about 1,200 lines (code 450, tests 450, docs 300), the regenerated tutorial steps aside.

**Split:** past 1,000 lines, the examples and the box pusher (Snake, Trails, the tutorial steps, the step 1 page) go in a second ticket. The engine's screen and the template land first. The estimate is past that already, so split at the start: write the second ticket, blocked by this one, and take its parts out of this title.

## Implementation steps

0. Write the second ticket (*Split*), with step 3 and its criterion.
1. The engine's title screen, its view, painter, text keys and tests.
2. The template: `title.rs`, the screens list, the grid stage, `play.ron`.
   Its tests in `tests/it/main.rs` read rows and keys of today's title.
3. Snake, Trails and the box pusher.
4. `docs/templates.md`, and the `shuyi-screen` and `shuyi-new-game` skills.

## Acceptance criteria

- [ ] In a new grid game, a harness test with clicks alone starts the
      stage, and another opens Options and Credits.
- [ ] The same rows work with the keys alone.
- [ ] In a fresh `blank` game and a fresh grid game, a harness test goes
      from the title to Options to Key bindings, by keys and by clicks,
      finds at least six rows there and rebinds one.
- [ ] `title`, `menus`, `pause`, `settings`, `restart` and `credits` pass
      in `cargo shuyi verify --complete` on a fresh grid game with no code
      written.
- [ ] A fresh `blank` game's title shows no Play row, and its Quit row
      works by a click. On the web no Quit row shows.
- [ ] Snake, Trails and the box pusher (steps 1 to 10) each have a test
      that starts play with a click. These tests are the guard.
- [ ] `cargo xtask template-lines --check` passes, with `blank`'s number
      lowered if the count fell by 10 or more.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the engine's title by key and by pointer, with and without Play,
  and with `can_quit` true and false.
- Snapshot: its glyph look on the template's console.
- Integration: the template's tests by clicks and by keys, and one click
  test in each example and in the tutorial.

## Completion notes

*(Filled in by the session that completes the ticket: what was done, deviations, notes for Nick, and always a `Follow-ups:` line naming the tickets it leaves or saying `Follow-ups: none`. A `bug` adds a `Guard:` line: what now fails if the problem comes back, or `Guard: none, <why>`. A criterion that wasn't done stays unticked, `- [ ] ~~…~~ (not done: moved to NNNN)` or `(not done: dropped, <why>)`, and the title and the heading drop what it moved out.)*

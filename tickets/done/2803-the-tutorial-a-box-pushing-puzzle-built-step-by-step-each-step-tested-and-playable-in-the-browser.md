---
id: "2803"
title: "The tutorial: a box-pushing puzzle built step by step, each step a project CI builds and tests, each playable in the browser"
type: infra
milestone: "Engine: public"
model: sonnet-5 / gpt-6.1-terra
effort: high
status: done
blocked_by: ["2801", "2802", "2511"]
nick_input: none
completed: 2026-11-01
---

# 2803 — The tutorial

## Context

Nick, 2026-10-20 ([`docs/decisions.md`](../../docs/decisions.md)): "a robust
tutorial". The book (2802) explains each concept on its own. A tutorial
takes a reader from nothing to a finished small game, in order, and
each step must still work after every engine change. Bevy's Breakout
example and Godot's "Your first 2D game" are the model.

The game is a box-pushing puzzle on a grid: walk, push a box, put every
box on a target, undo, levels from files. It uses the engine's turn
games, grid, actions, assets, history, menus, saves, harness and web
build, and nothing of Visions of Shuyi (`AGENTS.md` rule 4). Call it "a
box-pushing puzzle", never by the trademarked name of the original game.

## Nick input

None.

## Scope

**In:**
- **`site/tutorial/`**, one folder per step, each a whole game project
  (`shuyi.ron`, `Cargo.toml`, `src/`, `assets/`) made with `shuyi new`
  from the `blank` template, on the short path (2511), with a path
  dependency on the engine's crates:
  1. `01-new`: `shuyi new`, run it, what each file is;
  2. `02-board`: a level as a text file, loaded through the registry,
     drawn by the grid skin; the level is `BasicData`'s own part
     (`BasicGame::with_own`);
  3. `03-walk`: actions for the four directions, a move command, walls;
  4. `04-push`: pushing a box, the win check, a test through the
     harness;
  5. `05-undo`: history and undo, as an action; undo is an action
     `UiAction` lacks, so the game's own `ActionSet` enum replaces it
     here;
  6. `06-levels`: a level list, a menu screen, a result when a level is
     won (ADR-0018);
  7. `07-save`: the furthest level reached, in storage;
  8. `08-polish`: a moves counter, the options screen with rebinding,
     and sound on push and win. Either order with 2225: if it is done,
     the sounds are `.sfx.ron` files made with `shuyi sfx`, which the
     short path plays from the step's files. If not, the short path has
     no sound yet (2511 leaves it to 2225), so the step has none, and
     2225's PR adds the two sounds and the page's part on them;
  9. `09-test`: a bot that solves level 1, a replay test, a frame
     snapshot. Either order with 2112: if 2112 is done,
     `shuyi_core::search::solve` finds level 1's line, and a test proves
     all five levels winnable. If not, the step plays a line kept in its
     files, and 2112's PR switches it to `solve`;
  10. `10-ship`: `shuyi check --target`, `shuyi web`, and putting it
      on Pages. Either order with 2528: if it is done, the page tries
      the build first with `cargo shuyi web --serve --open`, which
      builds, serves and opens it in one step. If not, nothing to do
      (2528 changes the page when it lands, as its clause says).
- **A page per step** in `site/content/learn/tutorial/`: what to do,
  and the diff from the step before shown as code that comes from the
  step's files (2802's snippet shortcode, pointed at the step's folder).
- **The Learn landing page** (2801, done before this one): 2801 ships
  it before the tutorial exists, naming the tutorial without a link and
  saying it is coming. Link that name to step 01's page, the
  tutorial's first.
- **From 2808 (done):** the pages get their Markdown twins with no
  change, but an argument or a shortcode added here for the step
  folders or the diffs needs its expansion in `cargo xtask llms`
  (`crates/xtask/src/llms.rs`) in this PR, or its run in `ci.yml`
  fails.
- **CI:** each step is built and tested (`cargo test` in each folder),
  in a matrix job of `ci.yml`. The steps aren't workspace members, so
  each has its own `Cargo.lock`; the job runs `cargo update -p
  shuyi-*` first, so the steps build against the engine's current code.
- **Playable:** `pages.yml` builds each step for the web into
  `/learn/tutorial/<step>/play/`, and each page links it.
- Levels are our own, written for the tutorial: five small ones.
- **The agent eval's reference.** Step 10 (`10-ship`) is the reference
  solution of 2524's box-pushing task. Every step is made with one
  `shuyi new blank --name <name>`, and step 01's page gives the name:
  2524's task and its line-count base reuse it. Its scene data (`cargo shuyi
  scene --json`, `result.scene.data`) has `moves` (the moves made on
  this level, from step 08) and `won` (true once every box is on a
  target, from step 04). Its actions keep `UiAction`'s six names, which
  the grid template uses too (`Up`, `Down`, `Left`, `Right`, `Confirm`,
  `Cancel`), plus its undo action. `BasicTools` has no scene, bot or
  replay, so by step 09 the game has its own `GameTools`, which calls
  `BasicTools` for the rest (2511's way on).
- **From 2778 (done):** the template's title already quits only where
  `ctx.platform.can_quit()`. Every step leaves (Cancel, and any Quit in
  step 06's menu) only there too, as the title does, so no step played in
  the browser freezes when the player leaves.
- **From 2019 (done):** add a run of `check.py boot` on each step's web
  build to CI's `web-render` job, as its step *Every example's web build
  boots* runs for the examples (`crates/cli/web/README.md`, *Checked in
  CI*).

**Out (do not do):**
- a second tutorial, for a tick game: tick games are 2137's,
  and the first tick example is snake (2739);
- an automatic browser check of each step's web build beyond the
  clause with 2019 above; here each step is also played by hand;
- hot reload of code: 2905's research tries its options on step 10's
  game. **Either order with 2905:** if 2905 is done, nothing to do (it
  tried them on Hello and Grid); if not, nothing to do (2905 uses the
  finished steps);
- video.

## Implementation steps

1. Build the finished game first (step 10), with its tests.
2. Cut it back into the earlier steps, each building and passing its own
   tests.
3. Write the pages.
4. Add the CI matrix and the Pages builds.
5. Run the gates.

## Acceptance criteria

- [x] Ten steps, each building and passing its tests in CI.
- [ ] ~~Each step plays in the browser from its page.~~ (not done:
      verified by hand only in part: only step 10 was played; CI boots all ten.
      The remaining per-step browser-play evidence is ticket 2817.)
- [x] Step 10's scene data has `moves` and `won`, and its actions keep
      the six names and undo (*The agent eval's reference*).
- [x] Every code block on a tutorial page comes from a step's files, but
      the commands to type (`bash`), which are no file's (see the notes).
- [x] A change to the engine's API that breaks a step fails CI.
- [x] Nothing names the original game's trademark, or anything of
      Visions of Shuyi.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Each step's own tests: the harness, and from step 9 the bot and replay.
- CI's matrix job over the steps.

## Completion notes

Ten steps in `site/tutorial/`, a page each in
`site/content/learn/tutorial/`, the Learn landing page's link, a `tutorial`
matrix job in `ci.yml`, a boot of each step in `web-render`, and each step
at `/learn/tutorial/<step>/play/` from `pages.yml`. The game is called Box
Pusher (`shuyi new box-pusher --template blank --name "Box Pusher"`). Its
five levels were solved by a breadth-first search while they were written,
and a test plays each one's line.

Each step was tested locally, built for the web, and step 10 was played in
a browser: a push, a win, the menu's result, the options, progress across a
reload, and Cancel leaving nothing on the web. CI's `check.py boot` covers
the others.

**Acceptance correction, 2026-11-01 audit:** the scope required playing
every step by hand, but the evidence above covers only step 10. The
browser-play criterion is recorded as incomplete rather than certified
by the boot check. Follow-up 2817 exercises all ten on the current
revision, with one evidence row per step; this note does not claim those
checks have run. The implementation and its merged completion date stay
as recorded.

**Evidence, 2026-11-07 (2817):** all ten steps were then played in a
browser from their pages, at `8afc8b76` and, for steps 08–10 after 2576
fixed their Key bindings help line, at `f6af4b51`. The rows are in
[2817's completion notes](2817-play-every-tutorial-step-in-the-browser-and-record-the-evidence.md#completion-notes).
The note above stays as written: at this ticket's merge, only step 10
had been played.

**Deviations:**

- **An engine fix this ticket needed.** A screen on the short path that
  played a widget's sound (the engine's options, and any `Menu` with
  `handle_with_sound`) panicked in a debug build, since `BasicData`'s
  manifest is empty. `Game::collect_audio` now lets the game's `AudioConfig`
  cues be missing: that is silence. Any other unknown cue still panics.
- **The layout** is what `shuyi new` writes today (`crates/game/src`,
  `crates/game/files`), not the ticket's older `src/` and `assets/`.
- **Left out of each step's folder:** what `shuyi new` writes for agents and
  CI (`AGENTS.md`, `CLAUDE.md`, `README.md`, `.claude/`, `.github/`,
  `.devcontainer/`, `scripts/`), and `rust-toolchain.toml`, `rustfmt.toml`,
  `clippy.toml` and `rust-version`. A step takes the root's pin and format,
  so `bump-rust`, `check-pins` and `check-docs` see no ten more copies.
- **The steps' web part** comes in step 01, not step 10, as every step plays
  on its page.
- **A diff from the step before** is the changed code, by anchor. No code
  block is written by hand, but the commands to type: `check-build.sh` fails
  any other fence in a tutorial page.
- **The `snippet` shortcode** gained `step`, and an `anchor` may be left out
  for a whole file, which `llms.rs` expands alike.
- **Step 10's page** tells how to publish `dist/web/` in words: a workflow
  file in a step would be one more to keep pinned.

**Either-order clauses taken:** 2225 isn't done, so no step has sound, and
2225 adds it. 2112 isn't done, so step 9 plays a line kept in its files, and
2112 moves it to `solve`. 2528 isn't done, so nothing here, and it changes
step 10's page. All three say so, and so do 2524, 2777 and 2905.

Book: the tutorial's pages under `site/content/learn/` are this change; no
public item changed.

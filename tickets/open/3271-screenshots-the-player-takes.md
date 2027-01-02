---
id: "3271"
title: "Screenshots the player takes: a Screenshot action offers the frame as a PNG, written to the game's exports folder or downloaded on the web"
type: feature
milestone: After MVP
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["4102"]
nick_input: none
completed:
---

# 3271 — Screenshots the player takes

## Context

2514 (done) notes that "a screenshot the player takes has no ticket":
frame-png and `shuyi attach --screenshot` serve developers. The Bevy
coverage audit of 2026-11-28 (`docs/ROADMAP.md`, *Bevy's game
coverage*) found players of most games expect one key that saves a
picture, and photo modes and shared puzzles build on it. Bevy has a
screenshot API and an easy-screenshot plugin
(`crates/bevy_render/src/view/window/screenshot.rs`,
`crates/bevy_dev_tools/src/easy_screenshot.rs`;
`examples/window/screenshot.rs`).

Shuyi can make the picture deterministically: the raster that
frame-png uses paints the current frame at a whole-number scale. What is
there, read in the code:

- **A way out for a file.** `Ctx::offer_file` (`crates/ui/src/ctx.rs`)
  writes a file in the `exports` folder of the game's storage on a
  desktop, never over another (`name (2)`, `name (3)`), and downloads it
  on the web. `SystemEvent::FileOffered` then says where it went or why
  it failed. But it takes text only, and `crates/cli/web/player-files.js`
  makes a `text/plain` blob. `Storage` can't do it: its values are text,
  and its keys take no dot.
- **A painter, not in a shipped game.** `shuyi-ui`'s `raster` and
  `shuyi-app`'s `image` (its PNG encoder) are off by default; only
  `link` and `capture` turn `image` on. `capture.rs`'s `painter()` makes
  the raster's painter by decoding the font and the pictures from
  `AppConfig`'s files, so no pixels are kept in memory: the cost is that
  decode, at the first screenshot.
- **`UiAction` grows without breaking a game:** a new one stays out of
  `UiAction::ALL` (ADR-0036), so no keymap file must name it. A game
  gets it from an action of its own set whose `ui()` it is.
- The toast is 4102's (done): `shuyi_ui::widgets::hud::Toasts`.

Amended 2026-12-22 (audit): the picture goes out through `offer_file`, given a form for bytes, and not through `Storage`; it is behind a cargo feature, its key is no longer F12, and it is blocked by 4102's toast.

## Nick input

None.

## Scope

**In:**
- **`UiAction::Screenshot`**, never hard-coded (rule 8; the
  `input-actions` skill). A game asks for it by having an action for it,
  so no project-file switch is needed. `shuyi::action_set!` can write
  that action, optional and rebindable, so the Key bindings screen lists
  it. The docs' keymap example binds it to a key browsers and Steam don't
  take: F12 opens a browser's developer tools and is Steam's own
  screenshot key.
- **A form of `offer_file` for bytes:** on `Ctx`, in `FileRequest`, on
  `Platform` (with a default, so no backend breaks), in the headless
  backend, and in `player_files` on both targets. `player-files.js` takes
  the bytes and their type, `image/png`, its `VERSION` and
  `PLUGIN_VERSION` raised together.
- **The picture:** on the action, `shuyi-app` paints the frame shown with
  the raster, at the window's whole-number scale (2333), and encodes a
  PNG. `painter()` moves from `capture.rs` to a module both use.
- **Its name:** `screenshot.png`, numbered by the exports folder
  (`screenshot (2).png`). Never the clock.
- **A cargo feature `screenshot`** (rule 13) on `shuyi-app`, passed on by
  `shuyi`, off by default. The ticket's notes give what it adds to a
  stripped release game on Windows and to the `.wasm`, measured, and the
  time of the first screenshot. Without it the action does nothing and
  logs why once.
- A toast (4102) says where it went, from `FileOffered`; a failure (disk
  full, a refused download) shows the reason and logs it.

**Out (do not do):**
- a photo mode (free camera, hiding the HUD): a game's own screen;
- capturing the real window's pixels (2018's capture mode serves CI);
- a folder of its own for screenshots, or numbers of its own;
- uploading or sharing anywhere.

## Implementation steps

1. Read the `input-actions` skill, `crates/platform/src/player_files.rs`,
   `crates/app/src/player_files/` and `capture.rs`, and the raster in
   `crates/ui/src/frame/`.
2. Add the bytes form of `offer_file` through every backend and the web
   plugin.
3. Add the feature, move `painter()`, then paint and encode the frame.
4. Add the action, its help text and the macro's way to write it.
5. Add the toast.
6. Measure the size and the first screenshot's time. Write the docs page.

## Acceptance criteria

- [ ] The offered bytes decode as a PNG whose pixels equal the raster's
  picture of the same frame at the same scale.
- [ ] Two screenshots leave `screenshot.png` and `screenshot (2).png`,
  the first unchanged.
- [ ] In the Harness, the action offers one file and the toast names it; a
  failed offer shows a toast and logs it, and the game goes on.
- [ ] A game whose action set has no such action, and a game without the
  feature, build and play as before.
- [ ] The feature's size on Windows and on the web is in its comment in
  `crates/app/Cargo.toml`, with the date.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the bytes form in each backend, a name that isn't a file's.
- Snapshot / integration: the PNG against the raster (in `shuyi-app`); the
  web build compiles the download call, and the plugin's test compares its
  functions and version.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

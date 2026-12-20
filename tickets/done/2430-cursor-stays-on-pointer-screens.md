---
id: "2430"
title: "The cursor stays shown on a screen the pointer plays, and turns to a hand over what can be clicked"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-20
---

# 2430 — The cursor stays shown on a screen the pointer plays, and turns to a hand over what can be clicked

## Context

1. **The request:** a request from the game Wurmvor Idle
   (https://github.com/ibasho-corp/wurmvor-idle), an idle game played
   with the pointer alone, on the desktop and the web. The request is
   this engine ticket.
2. **The job:** a player who stops moving the mouse to read a panel
   still sees the cursor, and sees that the thing under it can be
   clicked.
3. *(No friction review: a missing feature.)*
4. **The generic shape:** 3314 (done) hides the OS cursor after 2 s of
   rest and in fullscreen: `IdleCursor::see`
   (`crates/app/src/window.rs`, about lines 270–355) hides it when
   `idle && focused && !keep_shown`, and `CursorSeen::keep_shown` is
   passed `false` everywhere today. 1121 plans to set it while a screen
   declares an action bound to a mouse button, but 1121 waits on parked
   1119 and 1120, so no game gets it. A screen that recorded hits last
   frame is played with the pointer whatever its bindings: that is the
   rule here. The cursor's shape is never set: miniquad has
   `set_mouse_cursor` (its web half sets `canvas.style.cursor`, in
   `crates/cli/web/mq_js_bundle.js`'s `sapp_set_cursor`), and nothing
   calls it.
5. **An example from another genre:** a point-and-click adventure, where
   the player rests the mouse on a hotspot to read its description; a
   card game's hand.

## Nick input

None.

## Open questions

- Q1 [fact] Is 1121 done? | default: no, it is open | settled by doc: `tickets/open/1121-pointer-and-analog-input.md`
- Q2 [fact] Does miniquad's cursor enum have every shape? | default: not all; map to the nearest | settled by agent: Scope, *Settled by the cold read*
- Q3 [technical] How does the hit count reach `shuyi-app` within the layers? | default: the frame output `App` returns | settled by agent: Scope, *Settled by the cold read*
- Q4 [technical] Does a `Hit::AREA` hit count? | default: for `keep_shown` yes, for `Hand` no | settled by agent: Scope, *Settled by the cold read*
- Q5 [technical] What is the override's shape? | default: `Ctx::set_cursor`, cleared each frame | settled by agent: Scope, *Settled by the cold read*
- Q6 [fact] Are the frame's hits the top screen's alone? | default: yes | settled by doc: `crates/ui/src/screen.rs:539` (the stack's `draw` clears the hits before the top screen draws)
- Q7 [fact] Does miniquad 0.4.11 have a grabbing cursor, and is it a device crate with facts to write? | default: no grab; no facts | settled by doc: `tools/platform-facts.ron:201` (`"miniquad": Retiring("3333")`; its `CursorIcon` has `Move` and no grab)
- Q8 [technical] Where is the shape chosen, and in which frame is the hit looked up? | default: in `shuyi-ui`, in the frame just drawn | settled by agent: Scope, *Settled while working*

## Scope

**In:**
- `keep_shown` is `true` while the top screen recorded at least one
  `Hit` in the last frame. The ADR-free rule is written in
  `IdleCursor`'s doc. Fullscreen with no hits still hides it, as 3314
  does.
- A `CursorShape` (`Arrow`, `Hand`, `Text`, `Busy`, `Grab`;
  `#[non_exhaustive]`, ADR-0039), chosen each frame: `Hand` over any
  hit, `Arrow` elsewhere. A screen overrides it for one frame through
  `Ctx` (a text field asks for `Text`, a drag for `Grab`).
- Native: `shuyi-app` calls miniquad's `set_mouse_cursor` only when the
  shape changes. Web: the same call reaches `sapp_set_cursor`, which
  sets `canvas.style.cursor`.
- The Harness reads the chosen shape (`Harness::cursor_shape()`), so a
  test asks for it without a window.
- **Either order with 1121:** if 1121 is done, its rule (an action
  bound to a mouse button keeps the cursor shown) and this one are
  joined with an `or`, with a test for each; if not, nothing to do
  (1121 joins its rule to this one when it lands).

- **Settled by the cold read:**
  - 1121 is open (parked behind 1119 and 1120), so the hit rule is built alone; the *Either order with 1121* clause says the rest.
  - miniquad's `CursorIcon` names differ from `CursorShape`: map each to the nearest it has (`Grab` to `Move` if it has no grab, `Busy` to `Wait`), in one table in `shuyi-app`, read from the version `Cargo.lock` pins.
  - The top screen's hit count reaches `shuyi-app` through the frame output `App` already hands the backend, beside the frame's items.
  - A `Hit::AREA` hit (a whole-frame catcher, as 4133's pop-up records) counts for `keep_shown` but never makes the shape `Hand`.
  - The override is `Ctx::set_cursor(CursorShape)`, cleared at the start of every frame.

- **Settled while working:**
  - The shape is chosen in `shuyi-ui` (`Game::cursor`), from the pointer's place and the hit under it in the frame just drawn, which is what the player sees under the cursor; `shuyi-app` only maps it and sets it. So the Harness reads the same shape a window shows.
  - The hit count needs no field of its own: a game frame already hands the backend its `GlyphBuffer`, whose `hits()` are the top screen's alone. The shape is the one new field, `Frame::cursor` (and `FrameOutput::cursor`).
  - A held frame (the debug pause) keeps the last update's ask, as it keeps `typing`.

**Out (do not do):**
- Cursors drawn as sprites by the game.
- Grabbing or confining the cursor (3327, parked).
- Any change to when the cursor hides in fullscreen with no hits
  (3314's rule stays).

**Estimated size:** about 700 lines (code 300, tests 300, docs 100).

## Implementation steps

1. Read `IdleCursor`, `CursorSeen` and `Macroquad::after_frame` in
   `crates/app/src/window.rs`, 3314's tests, and how a screen records
   `Hit`s (`crates/ui/src/input/pointer.rs`).
2. Pass the top screen's hit count of the last frame into `CursorSeen`
   and set `keep_shown` from it.
3. Add `CursorShape`, the choice from the hit under the pointer, and
   the `Ctx` override.
4. Call `set_mouse_cursor` on a change, native and web.
5. Add `Harness::cursor_shape()`, the tests, and a paragraph in the
   book's input chapter.

## Acceptance criteria

- [x] On a screen with hits, a resting cursor in a window is never hidden (a unit test of `IdleCursor` over 10 s of frames).
- [x] Over a hit the shape is `Hand`; off every hit it is `Arrow` (a Harness test).
- [x] A screen's `Ctx` override wins for that frame only.
- [x] In fullscreen on a screen with no hits, the cursor still hides after 2 s (3314's tests pass unchanged).
- [x] A manual check on the web build: the hand shows over a button. Recorded in the completion notes.
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the `IdleCursor` rule with and without hits, windowed and
  fullscreen; the shape choice.
- Integration: a Harness test of `Hand` over a hit and of the override.
- Manual: the web build's cursor over a button.

## Completion notes

**Done.** The system's cursor now follows what the screen shows, with no
code in a game.

- `shuyi-ui`: `CursorShape` (`Arrow`, `Hand`, `Text`, `Busy`, `Grab`;
  `#[non_exhaustive]`) with `CursorShape::over`, `Ctx::set_cursor` and
  `Ctx::cursor_asked`, `Game::cursor`, `FrameOutput::cursor` and
  `Pointer::place`. The shape is the screen's ask of that frame's update,
  else a hand where the pointer is over a hit area a click chooses, else
  the arrow; a widget's whole box (`Hit::AREA`) keeps the arrow.
- `shuyi-platform`: `Frame::cursor`, `Presented::Game`'s `cursor`, and
  `Harness::cursor_shape()`.
- `shuyi-app`: `Pointed::of` reads a presented frame (played with the
  pointer when it has a hit area, and its shape), `after_frame` passes
  that as `keep_shown`, and `CursorLook` calls miniquad's
  `set_mouse_cursor` only on a change, through the one table
  `cursor_icon` (`Grab` is miniquad's `Move`, `Busy` its `Wait`).
  `IdleCursor`'s doc states the rule.
- Tests: `IdleCursor` over 10 s of frames with hits, windowed and
  fullscreen, and across a change of screen; `Pointed::of` on the toy's
  lobby and first screen through the headless backend; the table; the
  shape set only on a change; `CursorShape::over`; and three Harness
  tests (`crates/ui/tests/it/cursor.rs`). 3314's tests pass unchanged.

**Manual check, the web build** (`examples/hello-grid`, `cargo shuyi web
--release`, at the merge of `main`'s `bd7a03c6f`, commit `5d9572b8f`), in
the app's browser pane with real pointer events: over the title menu's
*Options* row the canvas's CSS cursor is `pointer` and the row takes the
focus; off the menu it is `default`; after 4 s of rest on the menu, over a
row and off it, it is still `pointer` and `default`, never `none`; after
a click on *Play*, on the stage (no hit area), 4 s of rest give `none`,
as 3314 has it. The native window's hand was not looked at by eye: the
same `set_mouse_cursor` call, whose Windows half loads `IDC_HAND`.

**Deviations.**

- The hit count has no field of its own in the frame: a game frame
  already carries its `GlyphBuffer`, whose hits are the top screen's
  alone, so `shuyi-app` reads `buffer.hits()`. The shape is the one new
  field.
- The shape is chosen in `shuyi-ui`, not in `shuyi-app`, so the Harness
  reads what a window shows (Q8).
- `docs/platform-backends.md` gained the rule and the table beside
  3314's, which the ticket didn't list.
- No fact in `tools/platform-facts.ron`: miniquad is `Retiring("3333")`
  there (Q7).

**For Nick.** Nothing to decide. In fullscreen on a screen with hits (a
menu) the cursor now stays shown, as in a window: the ticket's rule.

Behaviour: shuyi-app: on a screen whose last frame has a hit area (every engine menu), the system's cursor no longer hides after 2 s of rest or in fullscreen, and it is a hand over a hit area a click chooses; on a screen with none it hides as before

No break: every type that gained a field is `#[non_exhaustive]`
(`Frame`, `FrameOutput`, `Presented::Game`). Searched the game for what
it would have to change: `gh search code --repo
ibasho-corp/visions-of-shuyi 'set_mouse_cursor OR show_mouse OR
CursorIcon'` and `'Presented::Game'` give nothing.

Skills: `skills/shuyi-input/SKILL.md` says the cursor's rule and names `Ctx::set_cursor` and `Harness::cursor_shape`

Guides: none, this adds no direction, module or move

Coordinated: 2431 (both write `crates/ui/src/input/pointer.rs`, `crates/ui/src/game.rs`, the book's actions chapter and the input skill, in different lines; the second to land merges `main`)
Coordinated: 2429 (both write `crates/ui/src/ctx.rs`, `crates/ui/src/game.rs`, the book's actions chapter and the input skill, in different lines; the second to land merges `main`)
Coordinated: 4239 (no shared file; it said the platform facts' check moves to `check-platform-facts`, and this ticket adds no fact)

Follow-ups: none

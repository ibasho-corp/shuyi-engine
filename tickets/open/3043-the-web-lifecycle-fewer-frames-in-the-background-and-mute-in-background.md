---
id: "3043"
title: "A web tab that is hidden or closed suspends the game inside the browser's event, so its save lands"
type: bug
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: todo
blocked_by: ["3042", "3093", "2321", "2511"]
nick_input: none
completed:
---

# 3043 — A hidden or closed web tab suspends the game, so its save lands

## Context

Found by the 2026-10-20 comparison with Bevy 0.20, Godot 4.7, Unity 6
and Unreal 5.8, and Construct 3. A browser game must save when its tab
is hidden: the browser's own guidance says `visibilitychange` to
hidden is the last event a page can count on, since a phone's browser
may discard a hidden tab without another one, and `unload` and
`beforeunload` don't fire reliably
(<https://developer.chrome.com/docs/web-platform/page-lifecycle-api>).
Construct 3, a web-first engine, gives a game "On suspended" and "On
resumed" when its tab goes to the background and comes back.

What Shuyi has today (checked 2026-10-21, the code again 2026-12-22):

- **The web build never suspends.** `crates/cli/web/index.html` has no
  `visibilitychange`, `pagehide` or `pageshow` listener. The vendored
  `mq_js_bundle.js` has one listener on `visibilitychange`, `focus` and
  `blur`, which only calls `wasm_exports.focus` (false when the page is
  hidden or has no focus); since 3042 the backend turns that into
  `FocusLost` and `FocusGained` (`crates/app/src/focus.rs`). Nothing sends `Suspend` or `Resume`.
- **Closing the tab never reaches the game's hook.** ADR-0024 §5 says
  `Suspend` and `QuitRequested` are where a game saves.
  `Macroquad::new` calls `prevent_quit` only on native
  (`crates/app/src/backend.rs`), so on the web `QuitRequested` never
  comes, and neither does `Suspend`. A game that follows the engine's
  documented pattern loses what it hasn't saved when the player closes
  the tab.
- **A hidden tab runs no frames.** Browsers stop `requestAnimationFrame`
  in a hidden tab, and the bundle's loop (`animation()` in
  `mq_js_bundle.js`) runs on it. So an event queued for the next frame
  is read only when the tab is shown again, or never if it closes. The
  save has to run inside the browser's event. `wasm_exports.frame()`
  runs one macroquad frame on demand; 3003's manual check drove the web
  build in a hidden pane with it.
- **The game's hook saves inside `App::frame`.** `App::frame`
  (`crates/platform/src/app.rs`) reads the system's events first,
  and `on_system_event` calls the game's hook at once. The test
  `suspended_ten_minutes_the_game_steps_at_most_once_after_resuming`
  (`crates/platform/src/app/tests.rs`) has a hook that writes its save
  on `Suspend`.
- **Saves are synchronous.** `WebStorage::write`
  (`crates/app/src/storage/web.rs`) calls `shuyi_storage_set` in
  `crates/cli/web/storage.js` (3033, done), which is
  `localStorage.setItem` inside the call, so a write made inside the
  event has landed when the event returns.
- **The JS plugin pattern exists:** `crates/cli/web/gamepad.js` (ours)
  and `crates/app/src/pads/web.rs` (its `extern` block and version
  export, under `#[allow(unsafe_code)]`), with a version the loader checks and `shuyi-cli` tests that keep the
  two sides equal (`crates/cli/src/web.rs`,
  `gamepad_js_provides_exactly_the_functions_the_app_imports` and the
  two after it). `cargo shuyi web` writes the files listed in `SHELL`
  (`crates/cli/src/web.rs`).
- **The web skips early frames** (2321, done): when a frame comes before
  its due time, `run` skips `App::frame` (`Pacer::web_frame` in
  `crates/app/src/pacing.rs` gives `WebFrame::Skip`);
  `Macroquad::hold_input` keeps that frame's input and system events, and
  `App::present_again` shows the last frame. A frame run from inside the
  browser's event is usually early, so it would be skipped.

Why it matters:

- **The game first.** Visions of Shuyi has a web build on the same
  loader and shell (game ADR-0034). Closing its tab today can lose
  progress its hook would have saved on `Suspend`. It gains this at its
  next pin bump with no code change.
- **Other 2D games.** Every game `shuyi new` makes has a web build, and
  portals embed web games in tabs players close without quitting.
- **The end goal** (2026-10-19, `docs/decisions.md`): an agent's game
  comes "with a web ver", and it should keep the player's progress
  when the tab closes without the agent knowing about page lifecycles.

Two player features were planned here too: fewer frames in the background,
and a Mute in background setting. Neither needs the plugin, and they held
up the fix. *The second ticket* below keeps their plan.

Amended 2026-12-22 (audit): this ticket is now the lost save alone, a bug;
the background's frame cap and the Mute row go to a ticket of their own.

## Nick input

None.

## Scope

**In:**
- **`crates/cli/web/lifecycle.js`**, our own miniquad plugin
  `shuyi_lifecycle` with a `version`, in the style of `gamepad.js`:
  - it keeps a queue of codes (1 = suspend, 2 = resume) and whether it
    has suspended, and gives Rust `shuyi_lifecycle_poll()`, which takes
    the next code (0 when there is none);
  - `visibilitychange` to `hidden`, and `pagehide`: if not suspended, it
    queues a suspend and then runs one frame synchronously, so `App`
    reads `Suspend` and the game's hook saves inside the browser's
    event. Only after the game's wasm has started (`wasm_exports`
    defined). An exception from the frame is caught and logged with
    `console.error`, so the page's own handlers still run. While the
    game is still loading (its loop awaits files), the frame doesn't
    reach `App::frame`, and the code waits for the next frame that does;
  - `visibilitychange` to `visible`, and `pageshow` with `persisted`
    (back from the back-forward cache) while visible: if suspended, it
    queues a resume. The next frame of the bundle's loop reads it;
  - **the frame:** one `wasm_exports.frame()`. If running a frame from
    inside the event proves wrong (a WebGL error in the console, or
    macroquad's loop out of step after it), use this instead: on wasm,
    `run` keeps the `App` and the backend in a `thread_local!`
    `RefCell`, `App` gains a public method that reads and acts on the
    system's events without stepping, and `lifecycle/web.rs` exports a
    function the plugin calls in place of `frame()`. The Completion
    notes say which and why.
  - **Either order with 3331:** if 3331 is done (the winit web build's
    plugins on `wasm-bindgen`), write the listeners for that build too,
    with `web-sys`, running the frame from Rust inside the event; if
    not, nothing to do (3331 moves `lifecycle.js`).
- **`crates/app/src/lifecycle.rs`**: a pure queue that turns the codes
  into `SystemEvent::Suspend` and `Resume` (unknown codes are dropped),
  tested on native. The wasm part is `lifecycle/web.rs`: the `extern`
  block declaring `shuyi_lifecycle_poll`, a `PLUGIN_VERSION` and the
  exported `shuyi_lifecycle_crate_version`, under the same comment rules
  as `pads/web.rs`. `Macroquad::system_events` hands over what was
  drained, after 3042's focus events. Native has no codes.
- **The synchronous frame is never skipped.** 2321's web path skips
  `App::frame` when a frame comes before its due time, and a frame run
  from inside the browser's event is usually early. So `run` drains the
  plugin's queue into the backend before the skip check, and runs
  `App::frame` whenever a code is waiting, due or not. The `dt` handed
  on counts from the last frame that ran, as 2321's skip does.
  - **Either order with 4167:** if 4167 is done, `wasm_exports.frame()`
    always runs a game frame, so this bullet needs no drain before a skip
    check (4167's forced-frame test stands for the pacer's criterion
    below), and the background's frame cap, in *The second ticket*, goes
    through the pacer that `shuyi_frame_due` asks. If not, build the check
    as written, and 4167 removes it.
- **`unsafe` named where it is:** `crates/app/Cargo.toml`'s comment on
  `unsafe_code` and `lib.rs`'s crate docs, which list the JS plugins
  whose functions are imports, name `lifecycle/web.rs` and
  `lifecycle.js` beside the others.
- **`App` doesn't care about order:** a hidden tab gives `FocusLost`
  (the bundle's listener) and `Suspend` (ours) in either order, within
  one frame or across two. Showing it gives `Resume` and `FocusGained`
  in either order. `App` tests play each order.
- **`cargo shuyi web`:** `SHELL` gains `lifecycle.js`; `index.html`
  loads it after `mq_js_bundle.js` and before `load(...)`;
  `crates/cli/web/README.md` gets a section like `gamepad.js`'s: what
  the plugin sends, the synchronous frame and why, and that saves must
  stay synchronous. `shuyi-cli` tests, copied from the gamepad ones:
  the functions match `lifecycle/web.rs`, the versions match, and
  `index.html` loads it between the bundle and the game.
  `package_copies_wasm_and_writes_the_shell` lists the new file.
- **The check in a browser,** on hello-grid's debug web build (3042
  logs each system event the backend sends in debug builds):
  - in one script, log a marker, make `document.visibilityState` read
    `hidden` (`Object.defineProperty`) and dispatch `visibilitychange`,
    log a second marker. The console shows `Suspend` between the two
    markers. Then `visible` again: `Resume` follows on a later frame (if
    the page runs no frames, as in a hidden pane, call
    `wasm_exports.frame()` once). Then a `pagehide` event alone, the
    page still visible: `Suspend` between markers;
  - **from 2019 (done):** this is a `lifecycle` mode of its
    `tools/web-check/check.py`, run in its CI job, `web-render`.
- **From 2019's capture mode on the web (done):** a capture run reads
  no lifecycle events: `crates/app/src/capture.rs`'s `Capturing` takes
  no system event but quitting, and keeps so.
- **Either order with 4160:** if 4160 is done, the `Suspend` sent for a
  hidden tab calls every screen's stop method like any other, and a test
  shows its write is kept inside the browser's event. If not, 4160 needs
  nothing here.
- **From 3039 (done):** `lifecycle.js` goes in `SHELL_NOTICES`
  (`crates/cli/src/web.rs`), the table of the shell's files, as the
  engine's own, beside `gamepad.js` (its test fails until it does).
- **From 3052 (done):** `SHELL` holds `shell.js`; `lifecycle.js` loads
  between the bundle and `load(...)`, with the `?v=%BUILD%` query on its
  address. `shell.js` wraps `console.error`, and shows its `crash` panel
  for a `WebAssembly.RuntimeError` given to it.
- **From 3067 (done):** `run` reads the frame's time once,
  `pacing::seconds()` (the `start` it hands the pacer), and the
  synchronous frame for a lifecycle code hands `App::frame` that same
  reading, not a second clock.
- **From 3033 (done):** the lifecycle plugin sits beside its
  `storage.js`, and nothing else changes; its writes are synchronous.
- **Either order with 2408** (parked, rumble): if 2408 is done, its
  rule stops the motors on the `Suspend` a hidden tab now sends, and
  this ticket adds nothing for it; if not, nothing to do (2408 needs
  nothing more from this ticket).
- **Either order with 2601's web backend** (parked; the second
  follow-up ticket 2601 writes): if it is done, the `Cargo.toml`
  comment names its `http/web.rs` block too, and `lib.rs`'s docs its
  `http.js`; if not, nothing to do (that ticket names
  `lifecycle/web.rs` and `lifecycle.js`).
- **`docs/platform-backends.md`:** the `Suspend` and `Resume` rows say
  the web build sends them for a hidden and a shown tab and a page
  being left, inside the browser's event.
- **What changes for the game:** its web build gets `lifecycle.js`
  from `cargo shuyi web`, and its hook hears `Suspend` and `Resume`
  there. No API changes, but for `App`'s new method if the fallback above
  is taken. The game's PR that moves the pin follows this one.
- **From 3346 (done):** `lifecycle.js` gets a row
  in `crates/app/WORKAROUNDS.md`'s plugin table (`cargo xtask
  check-pins` fails without one), and it passes strings and bytes at a
  pointer and a length, never as `sapp_jsutils` objects.

- **Either order with 3386:** if 3386 is done, check that a hidden tab now gives one `Away` with cause `Suspended` and no `LateFrame` (3386's fallback for a hidden tab), with a test; if not, nothing to do (3386 reads this ticket's `Suspend`/`Resume` pair when it lands).
- **Either order with 3387:** if 3387 is done, move its IndexedDB store's flush (which listens to `pagehide` and `visibilitychange` itself) into this ticket's hide and close event; if not, nothing to do (3387 flushes inside this event when it lands).

**Out (do not do):**
- fewer frames in the background, and the player's Mute in background (*The
  second ticket*, below);
- a "Leave site?" prompt (`beforeunload`): it blocks the back-forward
  cache and phones ignore it;
- the Page Lifecycle API's `freeze` and `resume` events: a frozen page
  was hidden first, so `visibilitychange` covers it;
- holding the sound on `Suspend` (2394), and the browser's
  `AudioContext.suspend()` (3031 did it: `Output::suspend`, which `Audio::suspend`
  reaches through the backend's `hold_output`);
- `Suspend` for a minimized desktop window (3327, on the winit
  backend; 3042 says why);
- a lower frame rate on an idle screen that has the focus (3013 writes
  that ticket if the Deck's idle draw needs it);
- phones' browsers as a target (2407, parked);
- the page's loading bar and error panel (3052), and its notices
  (3039);
- saves bigger than `localStorage` holds, or IndexedDB (3033's Out).

**Either order with 3452:** if 3452 is done, the new plugin's
provides, version and load-order tests are one row in `web.rs`'s plugin
table. If not, write them as the existing plugins' are, and 3452 turns
them into a row.

**Estimated size:** about 500 lines (code 200, tests 220, docs 80).

### The second ticket

Its plan, kept here so that nothing is lost. If no ticket has taken it when
this one starts, write it first (the `write-ticket` skill: After MVP, a
feature, `blocked_by: []`, since neither half needs `lifecycle.js`), and
delete this section. The clauses of 2110, 2351 and 3358 that name
3043, and 3345's lines on the background's rate, then name it instead.

- **Fewer frames in the background**, on 2321's pacer
  (`shuyi_app`'s private `pacing::Pacer`, handed the cap in `run`'s
  `pace`). On the web a hidden tab runs no frames, but a visible page
  without the focus runs at the full rate; so does a desktop window.
  - `Background` (`crates/ui/src/settings.rs`, 3093, `#[non_exhaustive]`)
    gains `frame_cap: Option<FrameCap>` and a const
    `with_frame_cap(self, cap)`. `None`, the default, is today's
    behaviour.
  - While `App::is_focused()` is false, the pacer applies the lower of the
    player's cap and the game's background cap (`Off` counts as no limit),
    on the web through its skip of early frames. The request's serial
    doesn't move; `Pacing` reports the cap applied and gains
    `background: bool`.
  - The engine's `impl GameSettings for ()` sets a cap of 30, so every
    game on the short path gets it and the blank template gains no line.
    A template with settings of its own sets the same. Visions of Shuyi
    has its own `GameSettings`, so for it both halves are opt-in.
  - Tests with the pacer's fake clock (`Machine`): unfocused with a
    background cap of 30 and a player's cap of 60, frames come about
    33.3 ms apart; focused again, the next is due at once; with the
    player's cap at 15, 15 holds; with it `Off`, 30 holds; with no
    background cap, nothing changes.
- **The player's Mute in background:**
  - `Settings::mute_in_background: bool`, whose default is the game's
    `GameSettings::BACKGROUND.audio == BackgroundAudio::Mute`, so Restore
    defaults returns to it. `App` mutes while unfocused when it is true,
    in place of reading the game's policy (`is_muted()`).
  - `OptionRow::mute_in_background()`, a toggle through
    `preview_settings` like `OptionRow::fullscreen()`, with the text key
    `options.row.mute_in_background` ("Mute in background").
  - The toy (`crates/ui/src/toy.rs`) shows the row after the sound volume.
    Its saved form and the `()` settings' save the field with
    `serde(default)`, so an older record loads the default. A game whose
    form doesn't save it keeps the game's default each launch.
- **Its clauses with other tickets:**
  - 2110: if done, the `()` form raises its `VERSION` for the field and
    adds a fixture; if not, the field is in 2110's version 1.
  - 2351: if done, the row's English goes in the engine's built-in text;
    if not, in the toy's `en.ron`, and 2351 moves it.
  - 3358: if done, a game paused and muted while unfocused holds its audio
    with `Audio::suspend`, so the player's field decides that too, and
    3358's tests keep holding; if not, 3358 checks the row.
  - From 4161 (done): the setting is one field of `Settings` and one of
    the engine's saved record (`crates/ui/src/settings/saved.rs`). No game
    writes it.
  - 3345 lowers the same pacer's rate for a game at rest: the lowest of the
    three caps wins. Neither says so yet; write the clause in both.

## Implementation steps

0. Write the second ticket, if nobody has.
1. Read 3042's ADR and code, 2321's pacer and its web skip,
   `gamepad.js`, `pads/web.rs`,
   `crates/cli/src/web.rs` and its tests, `index.html`, the web README,
   and `crates/app/src/lib.rs`'s `run`. Check whether 3052, 3386, 3387,
   3452 and 4160 are done.
2. Write `lifecycle.js`, `lifecycle.rs` and `lifecycle/web.rs`, wire
   `system_events`, and make `run` drain the queue before the web skip.
3. The `shuyi-cli` changes and tests; `index.html`; the README.
4. The `App` tests for both orders and the hook's write, in
   `crates/platform/src/app/tests.rs`.
5. The browser check (the `lifecycle` mode of 2019's `check.py`).
6. `docs/platform-backends.md`, the `Cargo.toml` and `lib.rs` comments,
   then the gates.

## Acceptance criteria

- [ ] `shuyi-cli` tests: `lifecycle.js` provides exactly the functions
      `lifecycle/web.rs` imports; the versions match; `index.html` loads
      it after the bundle and before `load(...)`; the package has it.
- [ ] `lifecycle.rs` tests: codes 1 and 2 give `Suspend` and `Resume`
      in the order queued; 0 and unknown codes give nothing.
- [ ] Pacer on the web path: a frame with a lifecycle code waiting runs
      before its due time, and the `dt` handed on after it counts from
      it.
- [ ] In a browser, hello-grid's debug web build logs `Suspend` between
      the markers around a dispatched `visibilitychange` to hidden, and
      around a dispatched `pagehide`; `Resume` after visible again. The
      console has no error.
- [ ] `App` tests: `FocusLost` then `Suspend`, and `Suspend` then
      `FocusLost`, each in one frame and across two, leave the game
      suspended and unfocused; showing it again in either order resumes
      it with no catch-up steps.
- [ ] `App` test: a system hook that writes a key on `Suspend` has
      written it to the storage when the one `App::frame` that read the
      event returns.
- [ ] The background's frame cap and the Mute row have an open ticket, and
      the clauses that named 3043 for them name it.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cli plugin tests; the lifecycle queue; the web path's forced
  frame.
- Integration: `App` order tests and the hook's write through
  `HeadlessPlatform`.
- Browser: the lifecycle check (2019's job, as above).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

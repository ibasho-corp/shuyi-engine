---
id: "3043"
title: "A web tab that is hidden or closed suspends the game inside the browser's event, so its save lands"
type: bug
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: in-progress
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

Two player features were planned here too: fewer frames in the background
(4627 now), and a Mute in background setting. Neither needs the plugin, and
they held up the fix: the setting is 4645.

Amended 2026-12-22 (audit): this ticket is now the lost save alone, a bug;
the background's frame cap and the Mute row go to tickets of their own.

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
  - **From 4167 (done):** the web's skip is gone, and `wasm_exports.frame()`
    always runs a game frame. So this bullet and step 2 need no drain before
    a skip check, and 4167's forced-frame test (`crates/app/src/pacing/web.rs`)
    stands for the pacer's criterion below.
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
- 2601's web backend (parked) isn't there: that ticket names
  `lifecycle/web.rs` beside its own block when it is.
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
- fewer frames in the background (4627), and the player's Mute in
  background (4645);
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

## Implementation steps

0. Write the Mute in background ticket (4645).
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
- [x] `lifecycle.rs` tests: codes 1 and 2 give `Suspend` and `Resume`
      in the order queued; 0 and unknown codes give nothing.
- [ ] Pacer on the web path: a frame with a lifecycle code waiting runs
      before its due time, and the `dt` handed on after it counts from
      it.
- [x] In a browser, hello-grid's debug web build logs `Suspend` between
      the markers around a dispatched `visibilitychange` to hidden, and
      around a dispatched `pagehide`; `Resume` after visible again. The
      console has no error.
- [x] `App` tests: `FocusLost` then `Suspend`, and `Suspend` then
      `FocusLost`, each in one frame and across two, leave the game
      suspended and unfocused; showing it again in either order resumes
      it with no catch-up steps.
- [x] `App` test: a system hook that writes a key on `Suspend` has
      written it to the storage when the one `App::frame` that read the
      event returns.
- [x] The Mute row has an open ticket, and the clauses that named 3043 for
      it name that one.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Unit: the cli plugin tests; the lifecycle queue; the web path's forced
  frame.
- Integration: `App` order tests and the hook's write through
  `HeadlessPlatform`.
- Browser: the lifecycle check (2019's job, as above).

## Progress

The first worker's chat was compacted here (E4053); a fresh one goes on.
No pull request is open and nothing is pushed.

- **Done:** steps 0 to 6. Ticket 4645 is written and the clauses naming
  3043 are moved. The plugin, its Rust side, the shell, the tests, the CI
  step, the docs and the book's paragraph are written. The Completion
  notes below are a full draft.
- **Passed here:** the two `lifecycle` tests of `shuyi-app`; `app::tests`
  of `shuyi-platform`; `check.py js-tests` before its lifecycle cases moved
  ahead of the `mouse` ones; `check.py lifecycle` on hello-grid's debug
  build, and its copy without the frame line failed as it should.
  That page was built before `lifecycle.js` moved ahead of `storage.js`:
  build it again and run both checks again.
- **Passed before the last book edit:** `check-context`, `check-links`,
  `check-imports`, `check-pins`, `docs-rules`, `pr-size`, `lint-copy`.
- **Not run:** any `shuyi-cli` test (the load order test is new), the
  forced-frame test in `crates/app/src/pacing/web.rs`, clippy of any
  crate (`shuyi-app` for wasm32 too), `gates --fast`, `api`, `api-text
  --check`, rustdoc with `-D warnings`.
- **Look at first:** `check-book`: `saves-and-settings.md` was 3 words
  over its cap of 2850, and 3 or more are cut since, not checked again.
  `ticket-lint` passed with this ticket in `done/`.
- **Next:** those checks; tick the three open criteria; delete this
  section; `status: done`, `completed:`; `git mv` to `tickets/done/`;
  report, land, open the pull request, CI.
- **Finished branches that share files** (read on `origin`): 3387
  (`index.html`, `README.md`, js-tests), 4627, 4632, 3345. A trial merge
  with each is clean. 2110's conflicts in this ticket's text alone: it
  renames 2110 to 4344 in the *second ticket* section, which is now 4645,
  so whichever lands second changes 4645's 2110 clause to 4344.
- 3387's version of this ticket asks `lifecycle.js` to call its flush.
  The load order does that instead (Deviations). No test here runs the two
  together: check it once 3387 is on `main`.
- 2578 also writes one line of `ci.yml`, in the template job. Told of this
  work: 2245, 2287, 2371 and 2578.
- `check.py` wants a Chromium this machine lacks. The shared scratchpad's
  `3043-run.py`, run with `3043-venv`, uses the installed one.

## Completion notes

Done as planned, with `wasm_exports.frame()` run inside the browser's event:
the fallback (`App` in a thread-local, with a method of its own) wasn't
needed. The browser check showed no WebGL error, and the bundle's loop went
on after it. `check.py lifecycle` passed on Hello, Grid's debug build in
headless Chromium 159, and failed, as it should, on a copy whose plugin
runs no frame. CI's `web-render` job runs both.

Deviations:

- **A game that stopped on an error runs no frame.** A panic on the web
  leaves the wasm where it was, and a frame after it could run the game's
  hook on a broken game and save it. On native the hook isn't called then
  either. The plugin reads `shell.js`'s `data-shuyi="error"`.
- **`lifecycle.js` loads before `storage.js`**, not among the last: the
  page's listeners run in the order they were added, so the flush 3387 adds
  to `storage.js` on the same two events runs after the game's save and
  takes it along. A `shuyi-cli` test holds the order. 3387's own note in
  this ticket asked `lifecycle.js` to call the flush: the order does the
  same with no call between the two files.
- The plugin has cases in `tools/web-check/js-tests`, and the codes, not
  only the version, are compared between the two sides.
- The order tests of `App` play each case under a background policy that
  pauses too.
- 3386, 3387, 3452 and 4160 weren't done on `main`; their clauses now say
  what holds. 4167's forced-frame test
  (`a_forced_frame_moves_the_deadline_as_a_due_one_does`) stands for the
  pacer's criterion, as the Scope says.
- The Context says the game gains the save with no code change. It doesn't
  yet: its hook saves nothing on `Suspend`, which its own ticket 0092 asks
  Nick about.

Follow-ups: 4645
Guard: CI's `web-render` step *A hidden page suspends the game inside the event*, `lifecycle.js`'s cases in `tools/web-check/js-tests`, and `a_save_on_suspend_is_kept_by_the_frame_that_read_it`
Behaviour: shuyi-app: a web game's system hook hears `SystemEvent::Suspend` when its tab is hidden or its page is left, inside the browser's event, and `SystemEvent::Resume` when it is shown again. As on any suspend, its sound is held meanwhile, what was held down is let go, and the time away makes no steps.
Behaviour: shuyi-cli: `cargo shuyi web` writes one more file beside the page, `lifecycle.js`.
Game: nothing to adopt, its page gets `lifecycle.js` from `cargo shuyi web` with the pin. The game was searched (`gh search code`) for `SystemEvent::Suspend`, `on_system`, `visibilitychange` and `pagehide`: its hook (`save_files::hear`) ignores `Suspend`, and its ticket game#0092 decides what it saves there.
Skills: none, no schema, template, format or problem code changed.
Coordinated: 2578 (one line of `ci.yml` in another job; either order)

---
id: "3391"
title: "After a panic on the web nothing calls into the dead program again: the crash report kept is the game's own, and the music stops"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/crash.rs", "crates/cli/web/**", "crates/cli/src/web.rs", "tools/web-check/js-tests/index.html", "docs/crash-reports.md"]
---

# 3391 — After a panic on the web nothing calls into the dead program

## Context

Found by the audit of 2026-12-22. Read in the engine's code and in
miniquad 0.4.11's and macroquad 0.4.16's, **not yet reproduced in a
browser**: step 1 does that.

On the web a panic aborts, without unwinding. The page doesn't know:

1. The game runs inside miniquad's `frame()`, which holds
   `EVENT_HANDLER.borrow_mut()` (its `src/native/wasm.rs:28-38`). The
   abort leaves that borrow in place for good.
2. The bundle's handlers stay on the canvas. The next mouse move, key,
   resize or change of focus calls `wasm_exports.mouse_move` and so on,
   which panics with "already borrowed".
3. The engine's hook (`crates/app/src/crash.rs:205`) runs again: nothing
   in it says the program has ended. `report` writes a second
   `crash-<when>`, marked fatal.
4. The web keeps one report (`CrashReports::new`, `crash.rs:81`), so
   `keep_newest` deletes the first: the game's own panic.

**What the player and the maker see.** The next start's
`Setup::last_crash`, and the report itself, are a `BorrowMutError` inside
miniquad. Moving the mouse after the crash is enough. Each further event
writes and deletes another report in `localStorage`. The browser's console
still has the first panic, but only while the page is open.

**The music goes on.** `sound.js` keeps calling
`wasm_exports.shuyi_sound_fill` (`crates/cli/web/sound.js:158`). It has a
borrow of its own, so it still answers, over a dead canvas.

A trap that is no panic (a stack overflow, an access out of bounds) never
runs the hook. Its first report is the "already borrowed" one, which says
nothing of the cause.

3046 (done) wrote the hook. ADR-0079 says that a panic on the web aborts,
and nothing about what the page calls after it. No earlier fix of this was
found in `tickets/done`.

- **Either order with 3052:** if 3052 is done, its `shell.js` already
  wraps `WebAssembly.instantiate` and `instantiateStreaming`: put this
  ticket's wrapped exports there, and show its `crash` panel at the same
  moment; if not, this ticket adds the wrapper in a file of its own, and
  3052 moves it into `shell.js`.

## Nick input

None.

## Scope

**In:**
- **The hook ends once (the core of the ticket).** On wasm32, a
  `static ENDED: AtomicBool`. The hook sets it first. If it was set
  already, the hook returns before `log_panic`, `report` and the hook that
  was there before. The decision is a plain function,
  `first_end(&AtomicBool) -> bool`, so a test on the host covers it.
  Native keeps today's hook: a thread's panic there doesn't end the game.
- **The page stops calling.** A small engine script (its own file in
  `crates/cli/web/`, loaded before the bundle) wraps the two
  `instantiate` functions from outside and hands back an instance whose
  exported functions are thin wrappers. The first exception that leaves
  one sets `dead`; the exception goes on to the console as today. From
  then on each wrapper returns 0 and calls nothing.
  - What isn't a function passes through: the bundle reads
    `exports.memory`.
  - `instantiate` answers an `Instance` for a compiled module and
    `{ module, instance }` for bytes. Handle both.
  - `mq_js_bundle.js` stays byte for byte upstream's.
- **The sound stops.** At `dead`, every audio context the page made is
  closed. Suspending isn't enough: `index.html:55-62` resumes each
  suspended context on the next key, click or touch. `next_block` in
  `sound.js` already reads 0 as "no output".
- **A trap that is no panic** writes no report, as
  `docs/crash-reports.md` (*What makes no report*) says of native, and no
  false one either.
- The file's rows in `SHELL`, `SHELL_NOTICES` and
  `crates/cli/web/README.md`; `docs/crash-reports.md`; a `Behaviour:`
  line.

**Out (do not do):**
- The panel the player sees (3052).
- The game's record of its play in a web report: a panic still aborts.
- A report for a trap that is no panic. Write a ticket if one is wanted.
- The web build over winit (3330, parked), which drops the bundle.

## Implementation steps

1. Reproduce it. Make a game panic at frame 60 in a scratch copy, build
   its web release, open it, wait for the panic, move the mouse, and read
   the `crash-*` key in `localStorage`. Write what it says in the notes.
   If the first report is still there, stop: only the sound's part and the
   repeated calls are left, so narrow the ticket.
2. Add `first_end` and the check in the hook. Repeat step 1.
3. Write the script and load it before `mq_js_bundle.js`.
4. Measure a frame's cost with the wrappers and without, in the same
   browser. They add one JS call per exported call, a handful a frame: it
   should not show.
5. Tests, docs and the lines above.

## Acceptance criteria

- [ ] **Guard:** a host test calls the hook's decision twice: the first
      ends, the second doesn't report.
- [ ] **Guard:** a case of `tools/web-check/js-tests` instantiates a tiny
      module, written as bytes in the test, with one export that traps and
      one that counts its calls. After the trap, calling any export
      returns 0 and the counter stands still; `memory` is still the
      module's own. It runs for both forms of `instantiate`.
- [ ] After the trap, a `keydown` leaves no audio context `running` (the
      same test page).
- [ ] By hand, on a game that panics at frame 60: after moving the mouse
      and pressing a key, `localStorage` holds one `crash-*` report, its
      message is the game's, and there is no sound. The next start's
      `last_crash` is that report.
- [ ] `git diff` on `crates/cli/web/mq_js_bundle.js` is empty.
- [ ] The web build's `boot` and `capture` checks pass as before.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit (`shuyi-app`): `first_end`. Unit (`shuyi-cli`, `web.rs`): the
  script is in the shell, before the bundle, with its notice.
- Browser: the two cases above in CI's JS tests; the panicking game by
  hand.

## Completion notes

*(Filled in by the session that completes the ticket.)*

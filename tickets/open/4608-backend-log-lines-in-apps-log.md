---
id: "4608"
title: "An agent attached to a running build reads the backend's own warnings: missing images and glyphs, sound, controllers, hot reload and other threads' panics"
type: bug
milestone: After MVP
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["crates/app/src/log_sink.rs", "crates/app/src/lib.rs", "crates/platform/src/app.rs"]
---

# 4608 — The backend's lines reach App's log

## Context

Found by the audit of 2026-12-22, by reading the code.

The live link answers the log from `App::log`
(`crates/platform/src/link.rs`, `Request::Log`). That ring holds what the
game logs through `Ctx::log` and what `App` logs itself. What `shuyi-app`
logs with `log::warn!` and `log::error!` goes to the `log` crate's sink
(`crates/app/src/log_sink.rs`): the file, stderr or the browser's console,
and never to the ring.

So an attached agent's `step` answers `new_problems: 0` while the window
draws a missing image, because `image hero.png: <why>`
(`crates/app/src/render.rs`) went to stderr. The same holds for a glyph that
isn't in the font atlas (`render.rs`), a refused hot reload (`watch.rs`,
`pictures.rs`), a sound that failed (`audio/in_house.rs`), controllers that
didn't start (`pads/native.rs`) and a panic on another thread
(`log_sink::log_panic`). These are what only the real window shows, which is
what `docs/contract.md` says attaching is for.

[ADR-0030](../../docs/adr/0030-the-log-plain-lines-kept-per-app-output-only-and-handed-to-the-backends-sinks.md)
left it open: a line logged outside a game's `Ctx` "doesn't reach `App`'s
ring", and it left the joining to 3041. 3041 (done) wrote the sinks and
didn't join the two.

## Nick input

None.

## Scope

**In:**
- **`App::add_backend_log(&mut self, lines: impl IntoIterator<Item =
  LogLine>)`** in `shuyi-platform`: pushes the lines into the ring as they
  are, already filtered and stamped, and moves the mark of `take_new_log`
  past them, so the backend's sink is never handed them back. Its doc says
  it is called right after `take_new_log`.
- **The sink keeps its own lines for `App`** in builds with debug tools: a
  queue of at most `LOG_LINES`, oldest dropped, behind the sink's existing
  kind of mutex. A line that came from `App` through `print_line` isn't
  queued (a thread-local mark around `log::log!`, as `IN_SINK` is). A line
  keeps the frame the sink knows.
- **A target becomes a category:** one that `LogCategory::from_name` knows
  is that category. Any other (`panic`, `net`, a library's path) is
  `Platform`, with the text `<target>: <text>`.
- **The loop** (`crates/app/src/lib.rs`), after the frame: print `App`'s new
  lines, then give `App` the sink's, then answer the link. Today it answers
  the link first. So a warning of a frame is in that frame's answer.
- The link, its wire, `new_problems` and the web page's link need no change:
  they read `App`'s log.
- An ADR amending ADR-0030 (§2 and the consequence above), and
  `docs/contract.md` (*The log*, *Attaching to a running build*).
- **Either order with 4606** (a game's line reaches the sink as it is
  logged, through a tap): if 4606 is done, the loop prints no `take_new_log`
  and the thread-local mark stands around the tap's `log::log!`; if not,
  nothing to do (4606 moves the mark to its tap).

**Out (do not do):**
- Release builds without debug tools: nothing reads the ring there.
- Drawing the log on screen (2375 does it; it then has these lines too).
- Merging the contract's log entry types (2569 does it).
- The headless tools, whose backend is `HeadlessPlatform` and not the sink.

## Implementation steps

1. Add `App::add_backend_log` and its unit tests: the lines are in
   `App::log`, numbered on from the ring's, and `take_new_log` doesn't give
   them.
2. Add the queue, the mark and `take_kept()` to `log_sink.rs`. The queue
   takes the line after the filter let it pass. A panic inside the sink must
   not wait on its own lock (`Inside` guards it today).
3. Reorder the loop.
4. Check that nothing decides anything by the log: the frame's hash and the
   session record don't read it (`end_session_frame`), and a crash report
   takes its lines from the sink (`crash::note_log`). A test records a run
   with a backend line and plays it back.
5. The ADR and the docs.

## Acceptance criteria

- [ ] In a test over the toy game with the real `Listener`, a
      `log::warn!(target: "assets", …)` made outside `App` during a frame is
      in that step's log with its category and frame, once, and
      `new_problems` is 1. The next `new` answer doesn't have it.
- [ ] A line of `App`'s own is in the log once, and printed once.
- [ ] A `log::error!` from another thread, and a panic there, are in the log
      by the next frame.
- [ ] 2,000 lines in one frame leave the last 500 and don't grow the queue.
- [ ] Attached to Hello, Grid's debug build with one sprite's file made
      unreadable, `step` names the image in its limits (the answer is in the
      notes).
- [ ] `cargo xtask api` finds additions only; a `Behaviour:` line says what
      an attached session now answers.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- **Guard:** the listener test above. It goes through the sink, not through
  a call to `add_backend_log`, so it fails if the loop or the sink stops
  handing lines on. The sink is one per process: put the test in a test
  binary of its own, or lock it as the sink's tests do.
- Unit: the target's mapping, for each `LogCategory` and for `panic`.

## Completion notes

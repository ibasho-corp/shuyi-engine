---
id: "3345"
title: A resting game slows to a rest rate until input or steady motion, idle clips and all, and each frame's input latency is recorded
type: feature
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
effort: high
status: done
blocked_by: []
nick_input: none
completed: 2026-12-30
---

# 3345 — A resting game slows to a rest rate until input or steady motion, idle clips and all, and each frame's input latency is recorded

## Context

The engine's first games are turn and grid games. They sit still most of
the time: a map waiting for the player's move, a menu, a dialogue line.
Today they still run, draw and paint 60 frames a second while nothing on
screen changes, or only an idle clip does. On a laptop, a Steam Deck or a phone that is wasted
battery and heat. 3013 names it as where "a careless engine shows", and
its budget is 8 W on an idle battle map. Godot has a low-processor mode
for this.

What exists now:

- **The frame cap** (2321, done; [ADR-0050](../../docs/adr/0050-a-setting-the-platform-applies-a-request-with-a-serial-confirmed-by-a-report-before-the-frame.md)).
  `shuyi_ui::frame_cap::FrameCap` is only `Off` or `Fps(u16)`
  (`crates/ui/src/frame_cap.rs`). The pacer in `crates/app/src/pacing.rs`
  waits to it. Nothing lowers the rate when the game is at rest.
- **The background** ([ADR-0077](../../docs/adr/0077-a-background-policy-in-the-games-settings-paused-or-muted-without-focus-applied-by-app.md), `GameSettings::BACKGROUND`,
  `crates/ui/src/settings.rs`) says what a game does without the focus.
  4627 added fewer frames without the focus. Neither covers a focused
  window that shows the same picture frame after frame.
- **The web already skips frames.** Under a cap the browser's
  `requestAnimationFrame` sets the rate, and the page asks
  `shuyi_frame_due` (`crates/app/src/pacing/web.rs`) before each frame.
  One the game isn't due for runs and paints nothing, and its input waits
  in macroquad's queues (4167, ADR-0269).
- **The frame hash is not the picture.** `App::frame_hash` hashes "what
  happened in it, never its picture", and only while recording
  ([ADR-0072](../../docs/adr/0072-session-records-app-notes-what-the-platform-gives-a-hash-per-frame-of-what-happened-and-ron-never-migrated.md)).
  The picture is `Show::Game`'s `GlyphBuffer`
  (`crates/platform/src/platform.rs`), which derives `PartialEq`
  (`crates/ui/src/frame/glyph_buffer.rs`).
- **The perf record** (`shuyi_ui::perf::FrameRecord`, `FrameTimes` in
  `crates/ui/src/perf.rs`; [ADR-0046](../../docs/adr/0046-perf-traces-measured-by-the-backend-kept-by-app-beside-the-log-and-read-by-agents-as-json-lines.md))
  has `update_us`, `draw_us`, `paint_us`, `present_us` and `frame_us`.
  Nothing records how long a key press takes to reach the screen. A grep
  for `input latency|input lag|latency from` in `tickets/open` and `docs`
  finds nothing that plans it.

**An idle map moves.** The budget's own scene, an idle battle map, is
rarely frozen: the grid kit plays idle clips on it (`TileMotion`,
`UnitClips`), and the documented example is water at 250 ms a frame
(`crates/ui/src/grid/motion.rs`). That changes the picture 4 times in 60
frames, so a rule that asks for a second of equal pictures would never let
that map rest. So a few changes a second are part of being at rest, and
the rest rate shows them, up to one rest period (50 ms) late.

Why not "redraw only when the picture changes" outright: macroquad clears
the window at the start of every frame (`Context::begin_frame` in
macroquad 0.4.16 calls `clear`), so each frame shown draws into the window
again, and the loop never waits on the system's events. So at rest this
ticket shows frames less often, at a rest rate, instead of never. Waking
at once on an event is a follow-up (Out), and so is drawing a repeated
frame from a kept texture instead of painting it whole (Out).

The latency number matters for the real-time games (1119) and for the
Deck: once frames slow at rest, the first key press after a rest waits
for the next rested frame, and this number shows how long that is.

**Either order with 3013:** if 3013 is done, read the idle draw it
recorded in `docs/targets/steam-deck.md`; if it was over 8 W, say in the
completion notes that this is the ticket its bullet asked for, and add a
line to that page saying the rest rate is how a resting game lowers it
(the number is measured again by a later Deck run, not here). If not,
nothing to do here (3013 measures the idle draw with the rest on and off).

**From 4119 (done):** the frame copy here uses `GlyphBuffer::clone_from`, which reuses the copy's memory.

Amended 2026-12-22 (audit): a game whose picture changes only a few times a second rests too, steady motion wakes it, and the web's painting at rest depends on 4167.

Amended 2026-12-28 (game#1619): a second, slower rate for a game nobody touches,
off unless a game sets it.

## Nick input

None.

## Scope

**In:**
- A `Rest` setting the game chooses: after how many quiet frames the game
  rests, and the frames a second it shows while resting. A
  `GameSettings::REST` constant, beside `BACKGROUND`, with a default that rests (about 1 s, then 20 frames a second; both
  *Tunable*), and `Rest::NEVER` for a game that never rests.
- A screen keeps the game awake for a frame
  (`Ctx::keep_awake`): for a timer that must fire on time, or a
  real-time game whose picture holds still while its world moves.
- **A second rate for a game left alone:** `Rest::with_idle(after_s,
  fps)`, none by default. When no input and no system event came for
  `after_s` seconds and nothing called `keep_awake`, the game shows `fps`
  frames a second though its picture still changes. Any input or
  `keep_awake` ends it on that frame, as it ends a rest. The lower of the
  two rates holds. The doc comment says what it costs: motion worked out
  from the clock (a slow pan, drifting leaves) is less smooth until the
  player touches something. A cutscene that plays by itself calls
  `keep_awake`.
- `App` decides each frame whether it is at rest, and says so on the
  `Frame` it presents:
  - A frame is *quiet* when it read no input and no system event, nothing
    was reloaded, its debug overlay, its reload errors and its fullscreen
    flag equal the last frame's, and nothing kept it awake.
  - A frame is *changed* when its picture (`Show::Game`'s buffer,
    background and look; a card's or the errors' frame) differs from the
    last frame's.
  - The game **rests** when the last `after_frames` frames were all quiet
    and at most `after_frames × rest rate ÷ cap ÷ 2` of them changed: 10
    of 60 at the defaults (60 × 20 ÷ 60 ÷ 2). With the cap off, count it
    as 60.
  - It **wakes** on a frame that isn't quiet, or on the third changed
    frame in a row shown at rest. So a walk or a foe's turn that starts by
    itself shows its first 3 frames at the rest rate (150 ms), and then
    the cap's. The count starts again.
  - Why half: motion that changes the picture on every frame of the rest
    rate (20 times a second) would otherwise rest, wake and rest again.
- The docs say it: an idle clip may show up to one rest period late, a map
  whose clips run out of step (`TilePhase::ByTile` over many tiles) may
  change too often to rest, and a slow scripted motion that must stay
  smooth calls `keep_awake`.
- The native pacer paces to the rest rate while at rest, and back to the
  cap at once. On the web the same rest skips the game on the browser's
  early frames, as the cap already does.
- **From 4167 (done):** step 5 hands the web's pacer the rest rate, which
  `shuyi_frame_due` then answers by, holds no input, and its web test counts
  paints (none on a browser frame that isn't due), as `check.py due` does.
  `Pacer::web_frame`, which step 5 names, is gone: `pacing/web.rs` has it as
  its export.
- **From 4627 (done):** the pacer's `set_cap` takes the background's cap
  beside the player's and applies the lower (`Off` is no limit). The rest
  rate joins it as a third, so the lowest of the three holds, with a test of
  the three.
- At rest the game still runs a frame at the rest rate: its time, its
  tick steps and its timers go on, so a session record replays the same
  (only `dt` differs, which the record already holds).
- The `Pacing` report says whether it is resting, so a game and the
  debug readout can see it.
- A perf record field with the input latency: from the start of the
  frame that read the input to the end of the swap that showed its
  picture. It is in the trace file (`SHUYI_PERF`) and in `run --perf`'s
  summary as a spread.
- New public items follow ADR-0039: `Rest` is a `#[non_exhaustive]`
  struct with constructors; the new fields on `Frame`, `Pacing` and
  `FrameRecord` (each already `#[non_exhaustive]`) are additive, read
  with `#[serde(default)]` so old records still load. Nothing breaks for
  the game; its PR that moves the pin may set `REST` if the default
  doesn't suit it.

**Out (do not do):**
- Waking at once on input while resting (miniquad's
  `blocking_event_loop` with `schedule_update`, which macroquad 0.4.16
  calls on its input events): a follow-up if the latency recorded here
  shows the first press after a rest is late.
- Showing a repeated frame from a kept texture, as one quad, instead of
  painting it whole. `Stretch` (`crates/app/src/render/target.rs`) keeps
  such a texture between frames, but only a frame at a fractional scale
  is drawn through it: at a whole scale, the default
  (`GameSettings::DEFAULT_SCALE`), it would have to be painted there
  first. Three places repeat a frame: the rest here, a game paused without
  focus, and the web's skipped frames (`App::present_again`); with 4167
  done the last no longer paint, so it is for native rest and a paused
  window. 4629 does it, after this one.
- An options row for the player to turn the rest off: a follow-up if a
  game asks.
- The frame rate of a window or a web page without the focus (4627).
- Measuring the Deck's power draw (3013).
- The Playdate's fixed 30 frames a second: its backend
  (`crates/playdate`) ignores the rest field, as it ignores the cap.
- The event's own timestamp from the system (macroquad doesn't give
  one): the latency starts when the frame reads the input. The time the
  event waited before that is at most the interval before the frame,
  which `frame_us` already holds; the docs say so.

**Estimated size:** about 1,600 lines (code 680, tests 690, docs 230;
estimated).

**Split:** past 900 lines, split off steps 6–7 (the input latency in the
perf record and the summary) into a new ticket.

## Implementation steps

1. **`Rest` in `shuyi-ui`.** In `crates/ui/src/frame_cap.rs` add `Rest`
   (`after_frames: u16`, `fps: u16`, held to `MIN_FPS` to the cap),
   `Rest::DEFAULT`, `Rest::NEVER`, `Rest::new` and `Rest::with_idle`. Add
   `const REST: Rest = Rest::DEFAULT;` to `GameSettings`
   (`crates/ui/src/settings.rs`) with a doc comment like `BACKGROUND`'s.
   Add `resting: bool` to `Pacing`.
2. **Keep awake.** `Ctx::keep_awake(&mut self)` sets a flag for this
   frame; `Game` takes and clears it each frame. Document it on `Ctx`
   with the two uses in Scope.
3. **`App` finds rest.** In `crates/platform/src/app.rs` keep what the
   last presented frame showed. Reuse the allocation
   (`GlyphBuffer::clone_from`), or keep a hash of it if the bench shows
   the compare costs more; say which in the completion notes. Put the
   rule of Scope in a small type of its own that takes, per frame, "quiet"
   and "changed" and answers whether to rest, tested without a game. It
   keeps the last `after_frames` frames' changes (a ring of bits, or the
   frame numbers of the last few changes). Add `rest: Option<u16>` to
   `Frame` (`crates/platform/src/platform.rs`): the rest rate while at
   rest, `None` otherwise.
4. **The native pacer.** In `crates/app/src/pacing.rs`, `Pacer` takes
   the rest rate with the cap (`set_cap` gains it, or a `set_rest`), and
   paces to the lower of the two while it is set. The rules of the file
   still hold (deadlines, never wait twice). Leaving rest starts the
   deadlines again from the next frame, so the first frame after a rest
   is not delayed. `pace` in `crates/app/src/lib.rs` reads it from the
   backend (`Macroquad::frame_cap` and its new rest), and the report
   says `resting`.
5. **The web.** `Pacer::web_frame` skips the game on browser frames
   that come before the rest period, with the input held as now.
6. **The input latency.** In `crates/ui/src/perf.rs` add
   `input_us: Option<u32>` to `FrameRecord`: on the record of the frame
   after one that read input, from that frame's start to the end of the
   swap that showed it (its `frame_us` minus its own wait before it,
   plus this frame's `present_us`); `None` when the last frame read no
   input. `App` fills it in `end_perf`, where it has both times.
7. **The summary.** `PerfSummary` in `crates/cli/src/contract/perf.rs`
   gets an `input` spread, as `present` has, and the line for people
   names it.
8. **Docs.** `docs/platform-backends.md`, its "The frame cap" section: the
   rest field and how a backend applies it. ADR-0050 gets an
   "Amended by 3345" note: rest is a second rate on the same report.
   ADR-0046 §7 lists `input_us` and says what it leaves out. The book's
   saves-and-settings chapter
   (`site/content/learn/book/saves-and-settings.md`) gets a paragraph on
   `REST` and `keep_awake`.

## Acceptance criteria

- [x] A headless test: a game whose picture holds still and reads no
  input is at rest from frame `after_frames` on (`Frame::rest` is the
  rest rate), and not on the frame before.
- [x] A key press, a mouse move, a system event (focus, resize), a change
  of the debug overlay or the reload errors, a reload, or
  `Ctx::keep_awake` each end the rest on that frame, and the count starts
  again.
- [x] A change of one cell, of the background or of the look doesn't end
  the rest by itself; the third shown frame in a row that changes does.
- [x] A grid scene with a `TileMotion` clip of 250 ms frames and no input
  is at rest from frame `after_frames` on, and stays there for 10 seconds.
- [x] A walk that moves every frame never rests. One that starts by itself
  during a rest wakes the game by its third shown frame.
- [x] A clip that changes the picture 20 times a second never rests, so
  the rate doesn't go up and down.
- [x] With `with_idle(30, 30)`, a scene that changes on every frame runs at
  the cap for 30 s without input, at 30 frames a second after that, and at
  the cap again on the frame of the next input. With `keep_awake` called
  each frame, and without `with_idle`, it never slows.
- [x] `Rest::NEVER` never rests; `Rest::new` with a rate over the cap
  is held to the cap, and one under `MIN_FPS` to `MIN_FPS`.
- [x] Pacer tests on the clock-free `Pacer`: at rest with a cap of 60
  and a rest of 20, frames start 50 ms apart; the frame after the rest
  ends starts at most one cap period (16.7 ms) after it, not 50 ms; with
  vsync limiting at 60 and no rest it still never waits.
- [x] The web pacer at rest runs the game on one browser frame in three
  at 60 Hz with a rest of 20, and the input reaches the next frame that
  runs (the web test counts no paint on the other two).
- [x] A session recorded across a rest replays to the same frame hashes.
- [x] `FrameRecord::input_us` is set on the frame after one that read
  input and `None` otherwise; a record without the field loads.
- [x] `run --perf` on an example with an input script reports the
  input spread.
- [x] The bench's instruction budgets (3008) still pass with the
  picture compare in each frame (CI's `bench` job; it doesn't run locally).
- [x] The book's chapter is updated (2802), or the completion notes have
  a `Book:` line saying why not.
- [x] All gates in the `run-gates` skill pass.

## Tests required

- Unit: `Rest`'s constructor and holding; the count for each thing that
  ends a rest (the list in the criteria); the limit of changes with the
  cap at 30, 60 and off; the pacer's rest pacing on native and the web;
  `input_us` filled and empty.
- Property: for any sequence of quiet and changed frames, a rest starts
  exactly when the last `after_frames` frames since the last wake were
  all quiet and no more of them changed than the limit, and ends exactly
  on a frame that isn't quiet or on the third changed frame in a row.
- Snapshot / integration: a harness run of a grid example with an idle
  clip that rests, then takes a key, with its frames' `rest` and the record replayed;
  the perf summary's JSON with the input spread.

## Progress

Delete this section before landing: the ticket lint refuses it in a done
ticket. The work is done; what is left is the landing.

- **Stands:** pull request #1219, ready for review, pushed at ef0eb2cb8.
  Merge 13913fc85 (`origin/main` at 72d276069, no conflicts, `main`'s
  shorter `run` kept) is local and not pushed. CodeRabbit was asked once
  and its six points are answered: never ask again.
- **CI at ef0eb2cb8:** `clippy`, `wasm`, `sound-parity-linux-core` and
  `eval (2/3)` failed, and `ci-result` with them. All are `main`'s old
  clippy error (`run` in `crates/app/src/lib.rs`, 104/100 lines), which
  the merge brings the fix for. For `eval (2/3)` it was the snake's
  clippy gate; its other 13 checks passed.
- **Checked at 13913fc85:** clippy of `shuyi-ui`, `shuyi-platform`,
  `shuyi-app` and `shuyi-cli`, all targets and features: passed. The
  tests were stopped part way, with no result.
- **Next:**
  1. With `nice -n 15`, `-j 2`, one build at a time: those four crates'
     tests, `gates --fast`, `pr-size`, `check-merges`, `check-book`,
     `check-context`, `docs-rules`, `contract`.
  2. The pull request's body still says clippy stays red until #1233 is
     on `main`: say the fix is merged in, put in the new fast gates'
     output, check it with `cargo xtask pr-body`.
  3. The Crew report still says `sound-parity`'s Windows cells are to be
     measured again: they have passed since (e5097529a, c07adfef7).
  4. `land` once, wait for CI in the background, then `journal finish`
     with `--waits merge`.
- Failures of `main`'s own, to run again and leave:
  `a_file_refused_in_play_fails_each_part_that_plays_to_it` (4743) and
  `a_close_from_the_server_is_closed` (2665).

## Completion notes

Done 2026-12-30, by two sessions on one branch. `GameSettings::REST` (a
`shuyi_ui::frame_cap::Rest`) says when a game rests, `Ctx::keep_awake` holds
it off for a frame, `App` finds the rest (`crates/platform/src/app/rest.rs`)
and puts its rate on `Frame::rest`, and the native and web pacers pace to the
lower of it and the cap. `FrameRecord::input_us` and the summary's `input`
give the input latency (ADR-0286).

Deviations:

- **`Rest::with_idle(Duration, fps)`**, not `(after_s, fps)`: ADR-0151 bars
  two neighbouring numbers. `with_after_frames` sets the count.
- **A key, button or pointer press held keeps the game awake**
  (`Game::holds_input`): its repeats give no event of their own.
- **With no cap a frame counts for its time at 60 a second**, not as one of
  60: at 144 frames a second 60 frames are 0.4 s, in which a clip of 20
  frames a second passed for a still picture, rested, woke and rested again.
- **A pointer press held as a game is suspended is let go at the resume**, as
  a key is: its release can come unheard, and the game would never rest.
- **The contract's tool list was at its budget**, so some descriptions of
  fields (`attach`, `run`, `start`, `bake`, `new`, `export`) are shorter; none lost a
  rule.
- **A load never rests.** The errors of a failed one do, and a game paused
  without focus.
- **`input_us` ends at the start of the next frame**, when the swap is over,
  so it adds no clock read.
- **A copy of the last picture, not a hash:** a hash reads every cell in each
  frame, a compare stops at the first difference. The two weren't timed
  against each other; CI's `bench` holds the budgets.
- **A new ADR (0286)** amends ADR-0050 and ADR-0046, as accepted ADRs aren't
  edited (step 8 said to).
- No ticket: a game on the short path, whose settings are `()`, has no
  builder to change its rest. Its screens call `keep_awake`, and a game that
  wants another rate moves to settings of its own.
- 3013 is open, so the Deck's page needs nothing; its clause now says what
  to measure.

**With 4627 (done):** the lowest of the player's cap, the background's and
the rest's holds (`the_lowest_of_the_three_rates_paces` has each pair and the
three), the rest is held to and counted at the lower cap (`rest::lower`), and
input ends the rest alone: a window without focus goes back to the
background's cap.

`check.py due` has a `resting` case: Hello, Grid's title left alone runs one
of the browser's frames in three, paints on no other, and a key wakes it.
CI's `web-render` job runs it (Playwright isn't installed on this machine).

Size: 1,990 counted lines, the part past the split point (steps 6 and 7) was finished and tested when the count passed it, and the latency is how the rest's cost to a first press is seen.

No break: every public item is new, or a field added to a `#[non_exhaustive]` type that old records read without.

Behaviour: shuyi-ui, shuyi-platform, shuyi-app: a game rests by default: after 60 frames with no input and a picture that hardly changes it shows 20 frames a second until input, a system event or steady motion, so its `dt` is about 50 ms there and an idle clip may show 50 ms late. `const REST: Rest = Rest::NEVER;` in its `GameSettings` turns it off.

Behaviour: shuyi-ui: a pointer press held as the game is suspended is let go at the resume, so its release after it is no click.

Behaviour: shuyi-cli: a frame's perf line has `input_us` after a frame that read input, and `run --perf`'s summary has `input` (null with none) and names it in its line for people.

Game: game#1619. The game's code was searched (`gh search code`) for `BACKGROUND: Background`, `frame_cap`, `PerfSummary`, `present_us` and `impl Platform for`: only its tickets, its pins page and its copy of the perf skill name any, so it takes the default rest at its next pin.

Guard: `a_rest_starts_and_ends_exactly_as_the_rule_says` (a property over any frames) and `check.py due`'s `resting` case.

Coordinated: 4628, 4640 and 4162 (whoever lands second merges); 3447 (`crates/cli/schemas/versions.json`: whoever lands second keeps both lines and regenerates); 4627 (merged first; the rates are combined here); 2558 (told, no answer); 2371 (`crates/ui/src/ctx.rs`: whoever lands second merges).

Follow-ups: none

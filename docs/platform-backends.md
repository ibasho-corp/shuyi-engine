# Writing a platform backend

A **backend** puts a game on a device: a window and a sound card on a
computer, the SDK on a Playdate, a console's own libraries. Everything
else (the screens, the input rules, the frame, the simulation) is the
engine's and is the same everywhere. This page says what a backend must
do. The decisions behind it are
[ADR-0008](adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§2 and
[ADR-0024](adr/0024-the-platform-boundary-app-runs-a-frame-time-in-milliseconds-storage-handed-over-and-the-harness-on-the-headless-backend.md).

| Backend | Crate | Where |
| ------- | ----- | ----- |
| macroquad: Windows, Linux, macOS, the web, the Steam Deck; keys, pads, the mouse and touches | `shuyi-app` | here, `crates/app` |
| headless: tests, tools, benchmarks | `shuyi_platform::headless` | here, `crates/platform` |
| Playdate | `shuyi-playdate` | here, `crates/playdate` ([`targets/playdate.md`](targets/playdate.md)) |
| a server: a game's rooms over WebSocket, with no window | `shuyi-server` | here, `crates/server` ([`README.md`](../crates/server/README.md)) |
| a closed console | its own crate | **a private repository**, never here |

The server is a backend of its own kind (ADR-0155 §5): it runs no `App`
and implements no `Platform`. Its sockets and its clock drive
`shuyi-net`'s director, a step at the game's rate, and the rules below
about frames, input, storage and sound don't apply to it.

## The rules

- **The backend owns the loop.** macroquad's async loop, the Playdate
  SDK's update callback, a console's main loop: whichever it is, it calls
  [`App::frame`](../crates/platform/src/app.rs) once per frame with the
  time on its clock. The engine never loops and has no clock of its
  own: in debug builds `App` measures frames with the one the backend
  hands it (`clock`, below).
- **Only a backend touches a device** (`AGENTS.md` rule 5): windows,
  files, audio devices, controllers, the clock. `shuyi-platform` itself
  touches none, and `cargo xtask check-layers` (CI's `checks` job) keeps
  macroquad, gilrs and audio crates out of it.
- **Nothing of a game in a backend** (`AGENTS.md` rule 4). What a game
  wants of its backend (a card, a voice folder) it says through `Start`
  and the backend's config.
- **Console backends stay private.** The SDKs of Nintendo, Sony and
  Microsoft, and the code written against them, are under non-disclosure
  agreements: a console backend lives in a private repository under that
  console's agreement, depends on the engine's crates like any game, and
  is never merged here, not even behind a feature. The engine's part is
  to keep `Platform` small, stable and documented.
- **`Platform` stays small** (ADR-0040 §7). A backend implements the
  eight methods below without a default, and may give the rest (`clock`,
  `wall_time`, `time_slept`, `work_slice`, `memory` and the heap's), which have defaults. Every method added to
  `Platform` later has a default, and a device service a backend may lack
  returns an `Option`, as `text_input` does, so a backend written today (a
  private console's) keeps building. The one exception is `facts`
  (ADR-0060): a backend always says which target it is, so a default
  would hand a console the desktop's facts. `crates/platform/tests/it/bare.rs`
  implements only the eight and fails to compile if one without a
  default is added.
- **Read against the system, not only the library** ([ADR-0202](adr/0202-a-backend-is-read-against-the-systems-documentation-of-what-its-library-calls.md)).
  A backend built on a library (CPAL, wgpu, winit, gilrs) is read against
  the system's own documentation of what the library calls there. Where the
  library's documentation leaves a behavior open, the system's decides, and
  a vendor's own test of it (Microsoft's: play on the speakers, plug
  headphones in, unplug them) is a CI cell or a sign-off.
  `tools/platform-facts.ron` holds each device crate's facts, its vendor's
  pages and each fact's guard, read at the version locked; `cargo xtask
  check-platform-facts` fails a crate that moved from it, a fact with no
  page, and a guard that isn't there. The Windows sound output was built from CPAL's
  documentation alone and went silent at a replug (3365).
- **Licenses.** A public backend's dependencies follow ADR-0002 §8, like
  the rest of the engine.
- **Small devices are `no_std`.** `shuyi-platform`, `shuyi-ui`,
  `shuyi-core` and `shuyi-assets` build without `std` (their default
  `std` feature off; ticket 3005 gates it), so a backend for a device
  without a standard library can use them.

## The loop

```rust
let mut platform = MyPlatform::new(/* the device's handles */);
let mut app = shuyi_platform::App::new(start); // the game's `Start`
loop {
    let now = Millis(device_clock_ms());
    let outcome = app.frame(&mut platform, now);
    for line in app.take_new_log() {
        device_log(line.level, line.category.name(), &line.text);
    }
    if outcome == FrameOutcome::Quit {
        break; // or keep calling `frame`, which shows the last frame
    }
    wait_for_next_frame();
}
```

`app.take_new_log()` gives each line of the game's log once, after the
frame it was logged in: a `shuyi_ui::log::LogLine` with its frame, its
level (`Error`, `Warn`, `Info`, `Debug`), its category and its English
text. Hand each to the device's own log ([Logs](#logs)). `App` keeps the
last 500 itself (`app.log()`), for tests and tools, and
`app.set_log_filter` says which levels it keeps (`Info` and more serious
by default).

`App::frame` is synchronous. Anything the device can only do
asynchronously, or only once the game's data exists (decoding its sounds,
reading its stick thresholds), the backend does **between** frames, once
`app.game()` is `Some` (`shuyi-app`'s `run` and `Macroquad::start` do), and
a share of it after each frame where it is long, as `shuyi-app` loads the
sounds ([`audio`](#audiomut-self---mut-dyn-audio)). A backend that must wait
through frames instead, on a device that clears the picture in each, shows
the last one again with `app.present_again`, or the player sees black.

A backend whose system says how long the last frame took, rather than
what time it is, calls `App::frame_after(&mut platform, seconds)`
instead. A backend uses one or the other.

## The frame cap

Every frame presented carries the player's frame cap and its serial
(`frame.frame_cap`, a `shuyi_ui::frame_cap::FrameCap`, 60 frames a
second unless the game or the player says; `frame.frame_cap_serial`).
A backend whose loop runs as fast as it can paces it: after a frame,
it waits until the next is due, and reports what it applied with
`app.set_pacing(report)` before the next `App::frame`, which hands it to
the game before the update
([ADR-0050](adr/0050-a-setting-the-platform-applies-a-request-with-a-serial-confirmed-by-a-report-before-the-frame.md)).
The report is a `shuyi_ui::frame_cap::Pacing`: `Pacing::new(cap,
serial)` with the cap applied and the latest serial it was handed, then
`vsync` and `fps` (the frames a second it measured) assigned. Until a
report has that serial, the game's request for the cap is pending.

**At rest** (nobody touches the game and its picture hardly changes),
`frame.rest` is the frames a second to show until it is `None` again
([ADR-0286](adr/0286-a-resting-game-shows-fewer-frames.md)). `App` finds
it, by the game's `GameSettings::REST`; the backend paces the next frames
to the lowest of it, the cap and the background's (below), sets the report's `resting`, and shows the
frame after the rest without waiting out the rest's period.

`shuyi-app`'s pacer (`crates/app/src/pacing.rs`) is the one to read:

- it keeps deadlines (the next frame is due a period after the last was
  due, and after a late frame they start again from it, with no burst to
  catch up);
- it never waits on top of vsync: when the frames without its waits
  already come a period apart (vsync, the display, a slow machine), it
  waits nothing;
- it sleeps until half a millisecond before the due time and yields
  until it;
- on the web, where a page can't sleep and the browser sets the rate, the
  page asks before each of the browser's animation frames whether the
  game's is due (`shuyi_frame_due`, in `pacing/web.rs`), and runs nothing
  when it isn't: the canvas keeps its last picture, and the input and
  system events wait in macroquad's queues for the next frame that runs,
  as they do through a slow frame elsewhere
  ([ADR-0269](adr/0269-a-web-frame-not-due-runs-nothing.md)). A frame that
  runs is never refused: one the page forces (the canvas was resized, and
  so cleared) runs the game early and moves the deadline.

While the window has no focus, a game's frame also carries the game's cap
for that (`frame.background_cap`, `None` with the focus). A backend that
paces takes the lower of the two (`Off` is no limit), keeps the player's
serial, sets `Pacing::background` where the background's is the cap
applied, and makes the next frame due at once when the field is `None`
again
([ADR-0285](adr/0285-a-background-frame-cap-beside-the-players.md)).

A device that runs at a fixed rate (the Playdate's 30) reports that rate
as the cap applied, with the latest serial, so a request there is
confirmed, and ignores `frame.rest`. A backend that never reports leaves every request pending.

**The graphics chip's time.** While the player has the frame rate line on
(`Settings::show_frame_rate`), a game's frame has `frame.time_gpu`. A
backend that can then times how long the chip takes to draw, and assigns
`Pacing::gpu_us` the mean of the last second's frames in microseconds,
changed once a second; the line adds it (`60 fps  gpu 2.3 ms`). It is the
drawing's time alone, without the wait for the display: near a frame's
16.7 ms at 60 frames a second, the chip holds the game back. While the
field is `false` it asks the chip for nothing. One that can't leaves `None`, and the
line is `60 fps`.

`shuyi-app` times it on a desktop in any build (`crates/app/src/gpu_time.rs`),
with OpenGL's `GL_TIME_ELAPSED`, where the context is OpenGL 3.3 or has
`GL_ARB_timer_query`. The query runs from the start of `present` to its
end, so macroquad's clear before the frame is left out. Four queries take
turns, each read when its answer is there and never waited for; with none
free, a frame isn't timed. The web has no time: browsers round it or
refuse it. To see it under a load:
`cargo run --release -p shuyi-app --example gpu_time -- 400`.

## What one frame does

`App` calls the platform in this order:

1. `wall_time`, but in a frame that goes on with a load, `time_slept`, then
   `system_events`: a `Suspend` calls `audio().suspend()`, and a
   `Resume` calls `audio().resume()` and restarts the clock before it is
   read (in a frame it measures, `App` first reads the time on `clock`'s
   clock: the frame's start); after the game has quit, neither does
   anything;
2. the clock: the time since the last frame, and the fixed steps due
   (60 a second, at most 4 a frame). Read the frame's time from a clock
   that never goes back, since the system's time jumps, and give `clock`
   that same one;
3. while suspended, `poll_input` (dropped) and nothing else: no update,
   nothing presented;
   while paused without focus (`App::is_paused`), `poll_input`
   (dropped), `audio().play` with nothing and every gain at 0
   (`Gains::muted`) if the game is muted too, and `present` of the last frame: no update, no steps;
4. `work_slice`, for the game's context, then `changed_files`, with debug tools on or while `watches_files`: the
   paths go to the game's modules before its update (in a build that
   ships, only for a folder the game named to be watched);
5. `poll_input`;
6. `text_input`: whether there is a system keyboard, and its answer if a
   screen's ask waits for one;
7. `audio().music_playing(now)`, for the screens that keep time with the
   music, then `audio().voice_playing(now)`, for the screens that wait
   for a voice to end and for the manifest's ducking rules (ADR-0099);
8. the game's update (`shuyi_ui::Game::frame`);
9. `audio().play(&frame, now)` with that frame's audio, every frame (its
   gains at 0 while the game is muted without focus);
10. `text_input().open(&ask)` if a screen asked for the system keyboard;
11. `audio().stop_all()` if the game quit in that update;
12. `present(&frame)` (timed, in a frame `App` measures, and the
    frame's end read after it);
13. `offer_file`, `ask_for_file` and `open_folder`, for each request
    about the player's files the game made in its update, in order.

The game's first frames are different: frame 1 presents the loading card;
frame 2 calls `display`, `storage` and `facts` for the game's `Setup`, runs the
game's load (seconds, on a slow device) and presents the game's first
frame; frames after run the game. A load in steps (`Start::in_steps`) asks
`load_slice` in each loading frame and runs as many steps as fit, so it may
take several frames, each presenting the card again until the last
presents the game
([ADR-0097](adr/0097-a-load-in-steps-a-slice-a-frame-from-the-platform-and-the-one-shot-load-kept-beside-it.md)).
A step that waits for the platform (`Progress::Wait`, a file not arrived)
ends its frame's steps whatever the slice, and the next frame calls it
again; between those frames is where a backend hands the load what arrived.
`Arrivals` is that wait for files, a count for the card with it; a game on
the short path (`BasicGame`) uses it for its whole pack
([ADR-0128](adr/0128-asset-memory-bytes-handed-out-a-pack-read-file-by-file-folders-as-groups.md)
§4).
A failed load presents its errors until the player quits.

## Each method

### `display(&self) -> DisplayInfo`

The display as it is now, in device pixels, and whether it shows colour
(`Color::Rgba8`) or black and white (`OneBit`): the same
`shuyi_assets::target::Color` a target profile's display names (ADR-0008
§1). `App` hands it to the game's load (`Setup::display`), where a game
may pick its console to fit.

### `present(&mut self, frame: &Frame)`

Show the frame as soon as possible and keep it on the screen until the
next. `frame.show` is one of:

- `Show::Card(&Card)`: the loading card, while the game's data loads.
  Paint it with what the backend has of its own, since the game's font
  isn't loaded: `Card::Text` is a line centred in the backend's font, in
  `ink` on `background`; `Card::Picture` is an image from the game's
  files by path, centred at the largest whole scale that fits. When
  `frame.loading` is `Some((done, of))`, the last count a step of the load
  gave (`Progress::Of`), draw a bar under the line or picture in
  `card.ink()`, `done ÷ of` of its full length: `shuyi-app` makes it half
  the window's width, and the Playdate's display half the screen's,
  redrawn only when its filled part moves. The headless backend keeps the
  count for tests (`HeadlessPlatform::card_count`).
- `Show::Errors(&str)`: why the game couldn't start. Show the text (the
  backend's font, wrapped). `App` logs it once, at `Error`, so the
  backend needn't.
- `Show::Game { buffer, background, look, .. }`: the game's console, a
  `GlyphBuffer` of glyph cells and sprite items in full colour, on
  `background` (also the letterbox's). `look` holds the game's font atlas
  and image table: make the font's texture the first time, and an
  image's the first frame a sprite draws it, from the game's files then
  (ADR-0128 §5; on the web a picture may arrive after the first frame).
  An image whose files give nothing yet draws as missing and is read
  again the next frame that draws it; one that doesn't decode is logged
  once and draws as missing for the run. Keep every texture made. If the
  font's can't be made, show why instead, as for `Errors`.
  A painted item (`Item::Painted`, ADR-0078) shows a picture of the
  buffer's own table (`buffer.pictures()`), also for an item of a
  backdrop's scene: keep a texture per `PaintedId`, upload it again only
  when its `revision()` moved, drop it when a frame no longer draws it,
  and sample it at the nearest pixel (`Painted::rgba_into` gives any kind
  as RGBA). A sprite's `paint` and `blend`, and a rectangle's `opacity`
  and `blend`, are drawn as `shuyi_ui::frame::blend` says (ticket 2337):
  `Paint::Tinted` multiplies each texel by its colour (draw it as the
  colour a texture is multiplied by, never from a recoloured copy),
  `Blend::Add` adds the colour and `Blend::Multiply` multiplies what is
  under it, within a step a channel of the module's integer rules. A
  sprite's `masking` (ticket 4127) is drawn as the raster draws it: a buffer's
  four masks, each made by the sprites that mark it, hold what a later
  sprite inside one or on its edge may draw, in the surface's own pixels
  (`shuyi-app` keeps them in textures read by its materials, at
  `gl_FragCoord`). A one-bit display draws with `look.one_bit` instead (a
  `OneBitLook`, ADR-0062): the pattern map, the font's one-bit rows and
  the pictures, which the game's load makes from its pack;
  `shuyi_ui::frame::onebit::render_changed` draws them. The picture to match, pixel for pixel at
  whole scales, is the raster's (`shuyi_ui::frame::raster::Painter`,
  feature `raster`): compare a backend's pixels with it through
  `raster::compare`, within a `Tolerance`.

`frame.repeats` says a game's frame is equal to the last one presented:
the same buffer, background and look. A backend may show its last picture
again, if its own side is the same too (the window, its textures), or
ignore it. On native `shuyi-app` paints the first repeat into a texture as
big as the window and shows each further one as that one quad; what it
draws over the frame (the reload errors) it draws again each time. The
texture takes 4 bytes a pixel (about 8 MB for a 1080p window, 33 MB at 4K)
from the first repeat until the window's size changes. A frame stretched to
a fraction is in a texture already, and takes no other
([ADR-0326](adr/0326-a-repeated-frame-is-shown-from-a-texture.md)).

`frame.fullscreen` is the player's Fullscreen setting: a windowed backend
switches when a game frame's changes, and a card's or the errors' frames
leave the window as it is (they carry `Frame::new`'s windowed); a device
that is always full screen ignores it. *The window and the cursor (desktop)*, below,
says how a desktop window opens and leaves fullscreen.
`frame.scale` is how the frame fills a window (ADR-0140): the player's
setting (`Settings::scale`, the options' Picture row), or the game's
`GameData::default_scale` until they pick, which a card's frame has: a
windowed backend places the
frame, and a card's picture, with `shuyi_ui::frame::console::place`, draws
a whole-scale placement straight in and a fraction at the placement's
`draw_scale` into a texture stretched with linear filtering ("sharp
bilinear"), and maps the pointer back with `Placement::frame_px`; a
backend that shows its display 1:1 ignores it. The texture is drawn into
the window opaque, not blended: a half-transparent item drawn into it
blended its colour there but left its alpha under 1, which a blended
draw would show darker (ticket 3291; `shuyi-app`'s every render target
goes through `render/target.rs`).
`frame.typing` says whether a text box takes typed text on a game's
frame (`Ctx::takes_text`, which the engine's name box calls): a backend
with an input method (the IME a Japanese or Chinese player types with)
turns it on only while it holds, and off otherwise, from its first frame,
so the game's letter keys reach the game in play. While typing it places
the IME's window just under the frame's text caret
(`GlyphBuffer::text_caret`, a cell, set by the box's skin), placed as the
frame is. `shuyi-app` does this on Windows (`miniquad::window::set_ime_enabled`
and `set_ime_position`, from a pure function, `ime.rs`); on macOS, Linux
and the web miniquad 0.4.11 does nothing with these calls (3329 does them
on winit). The headless backend keeps it (`Presented::Game`'s `typing`),
and `Harness::typing()` reads it.
`frame.frame_cap` and `frame.frame_cap_serial` are the frame cap the
backend paces the next frames to, and `frame.rest` the lower rate of a
game at rest (*The frame cap*, above), and `frame.time_gpu` whether to time
the graphics chip (there too).
`Show`, `Frame` and `DisplayInfo` are `#[non_exhaustive]`: match with a
`_` arm, since later tickets add to them (more than one screen, 3023).
So are the input types a backend reads or builds (`RawInputEvent`,
`Key`, `Button`, `PadKind`, `PadState`; ticket 2083): a backend's match
on one has a `_` arm, and it builds a `PadState` with `PadState::new`.

### `poll_input(&mut self, out: &mut Vec<RawInputEvent>)`

Add the input since the last call, in the order it happened:

- keys as `Down(Chord)` and `Up(Key)` (the engine's `Key` names, with
  Shift in the chord), and typed characters as `Text(char)` after the
  key's `Down`;
- controller buttons by position: read every pad's state, with the
  platform's own number for the pad (`PadId`, stable while it is plugged
  in; 0 on a device with one pad; a pad that comes back may have its old
  number or a new one, and `shuyi-app`'s gilrs gives either, as
  `tools/platform-facts.ron` says), as a `PadState::new(buttons)` with
  `with_left_stick` and `with_right_stick`, and give it to
  `shuyi_ui::input::Pads`, then `RawInputEvent::from_pads`. It holds the
  rules (sticks as directions, the Switch-style swap) and gives each
  pad's own events with its id: every pad's releases, then
  `PadRemoved` for each pad left out, then every pad's presses. `Game`
  merges them, so several pads drive the game as one;
- a crank through `RawInputEvent::from_crank`, or, where the device gives
  a float, `from_crank_steps` with whole steps (256 to the turn) made at
  the backend's boundary, each with the pad the crank is on;
- a pointer, if the device has one (ADR-0134): its place as
  `PointerMoved { x, y }` in console pixels of the frame last shown
  (the inverse of where `present` placed it, rounded down), only when
  that pixel changes, and `PointerLeft` once as it goes into the
  letterbox; the primary button (the left mouse button, or a touch) as
  `PointerDown` and `PointerUp`, a press outside the frame dropped and
  every press sent given its release; and the wheel as `Wheel(notches)`,
  whole notches positive away from the player, the remainder of a finer
  delta kept for the next poll. In one poll: the place, the press, the
  release, then the wheel. A finger has no hover: after a touch's
  release, send `PointerLeft`, last. A device without a pointer sends
  none, and loses nothing: no action needs it. `shuyi-app` does this in
  `crates/app/src/pointer.rs`, from macroquad's mouse, which a touch
  drives too, and with a wheel notch in each platform's own unit.

Translate only: which action a key means is the player's keymap's, never
the backend's (`AGENTS.md` rule 8). Keys the system owns (a console's home
button, the Steam button, the Playdate's Menu) never reach the game.

### `system_events(&mut self, out: &mut Vec<SystemEvent>)`

Add what the system said since the last call:

| Event | When | What `App` does |
| ----- | ---- | --------------- |
| `Suspend` | the device sleeps or locks, the home menu opens, the app goes to the background; on the web, the tab is hidden or the page is left, in a frame run inside the browser's event | `audio().suspend()` holds the audio; every screen saves (`Screen::stopping`, ADR-0295), then the game's hook; no update and nothing presented until `Resume` |
| `Resume` | the game runs again; on the web, the tab is shown or the page is come back to | `audio().resume()` brings the audio back; the time away is forgotten: the next frame counts none, so no catch-up steps; that frame lets go of every key and button held before the suspend, since one may have come up unheard |
| `FocusLost`, `FocusGained` | the window loses the keyboard's focus to an overlay or another window, and gets it back | on `FocusLost` every key and button held is let go at once, since a window without focus hears no release; until `FocusGained`, `App` applies the game's `GameSettings::BACKGROUND` (ADR-0077), or the policy its `Start::background` puts in its place: paused, no update and the last frame presented again, and the time away forgotten on `FocusGained`; muted, the audio at volume 0; on `FocusLost` over the screen its `Start::pause_on_focus_lost` names, `App` opens the engine's pause menu over it (`shuyi_ui::screens::run::PauseMenu`); the game's hook hears both after `App`'s part |
| `QuitRequested` | the player closes the game (a window's close button), or the system ends it: a sign-out, a shutdown, `SIGTERM`, `SIGHUP` (ADR-0324) | every screen saves, then the game's hook, then `FrameOutcome::Quit`; a quit a screen asks for has the screens save too, and no hook |
| `LowBattery` | the battery is nearly empty | every screen saves, then the game's hook |
| `ToggleFullscreen` | the window's own fullscreen shortcut (F11, Alt+Enter) | the Fullscreen setting flips |
| `CrankDocked`, `CrankUndocked` | the device's crank is folded away, or out; said once the game has loaded, then on each change | `Ctx::crank_docked`: a screen whose required action is only on the crank gets a hint to unfold it (the text key `crank.unfold`) |
| `FilesDropped(files)` | the player dropped files on the window or the canvas: each a `DroppedFile` made with `DroppedFile::new(path, bytes)`, which keeps the name alone; only where `PlatformFacts::can_drop_files()` | refuses a drop of more than 16 files whole, and a file of more than 256 MB alone (`shuyi_platform::dropped::accept`), logging each as a `platform` warning and noting only what is left in a session record; then the game's hook hears the rest |
| `FileOffered(offered)`, `FileChosen(chosen)` | the answer to a screen's request about the player's files (*Files the player keeps*, below): `App` adds the answers a backend gave at once, first in the next frame; a backend adds an answer that comes later (the web's picker) itself | nothing but note it in a session record: the game's hook hears it |

A window that loses focus sends `FocusLost`, not `Suspend`: `Suspend`
means the game can't be seen or can't run (ADR-0076). The macroquad
backend reads focus from miniquad's minimize and restore
(`crates/app/src/focus.rs`), which every desktop and the web send on a
focus change: a second minimize in a row is dropped (Windows sends two),
and a key or mouse press while unfocused means focus is back (macOS says
minimized when the window moves, with no restore). On the web it sends
`Suspend` and `Resume` too, right after the focus events, which may come
in the same frame or in another (`crates/app/src/lifecycle.rs`,
`crates/cli/web/lifecycle.js`): the frame of a `Suspend` runs inside the
browser's event, so a save a screen or the game's hook makes is kept when the tab
closes. It hands focus events over before the fullscreen shortcut and the close button, and while
unfocused hands `poll_input` no pad presses, only the releases of what
pads held; a button held across the change counts once pressed again.
In debug builds it logs each system event it sends (a dropped file by
its name and size, never its bytes). It reads drops from macroquad's
`get_dropped_files` in every frame, the web's that don't run the game too
(`crates/app/src/drops.rs`), leaving out a file the system gave no path
or no bytes for. On Windows it answers `WM_DROPFILES` itself, through a
subclass of miniquad's window, and leaves out a folder or a file it
can't read: miniquad 0.4.11 panics on one there, and never hands a drop
on to macroquad ([ADR-0104](adr/0104-drops-on-windows-read-by-the-backend-itself-through-a-subclass-of-miniquads-window.md)).
The same subclass (`crates/app/src/subclass.rs`) hears `WM_ENDSESSION`:
Windows may end the process once it is answered, so the game's last frames
run before the answer, until 3 s have passed, which is looked at between
frames: one that blocks isn't cut off. On Linux and macOS the first
`SIGTERM` or `SIGHUP` is the event, and a second of the same kind ends the
program at once (`crates/app/src/session_end.rs`,
[ADR-0324](adr/0324-the-systems-end-of-a-session-is-a-quit.md)).

A device that freezes the process without a word (the Steam Deck asleep)
sends `Resume` itself when it sees a long gap between frames (ticket
3012).

### `storage(&mut self) -> Box<dyn Storage>`

Hand over the game's storage: its saves, settings and key bindings, by
key (`^[a-z0-9_-]{1,64}$`, which a backend may turn straight into a file
name). `App` calls it once, as the game loads, and the game's context
keeps it. It must pass `shuyi_ui::storage::conformance_suite` (the
`storage-conformance` feature), in the backend's tests and, where there is
a debug build on the device, on the device's real files.

A save must survive the power going at any moment (ticket 3045):

- a write over an old value reads the old value or the new one, never
  nothing, a mix of the two or an error;
- a first write reads nothing or the new value, and a delete the old
  value or nothing;
- a write or delete that returned `Ok` reads its result after the power
  comes back;
- the other keys read as they did, `list()` names exactly the keys that
  read a value, and with the power on the next write works.

A backend proves this with `shuyi_ui::storage::power_cut_suite` (the same
feature) over a fake of its medium: a `PowerCutRig` that loses the power
after any number of operations (a file written, renamed or removed, a
folder synced; a flash sector erased) and keeps only what the medium had
made durable. `shuyi-app`'s `FileStorage` does it by writing a `.tmp`
file and flushing it, keeping the old value as `<key>.ron.bak`, renaming
the `.tmp` onto `<key>.ron` and flushing the folder; a read of a damaged
`.ron` falls back to the `.bak`. Its doc comment says what that promises
on each OS.

A backend that keeps its saves as files writes none of these rules
itself: `shuyi_ui::storage::KeyFiles` holds them (the paths, the backup,
the sweep of `.tmp` files, `list`), over the backend's `FileOps`, an
adapter of a few file calls by name (read, a flushed write, rename,
remove, the folder's names, make and sync the folder, a warning hook).
`FileStorage` and the Playdate's `SdkStorage` are such adapters (ticket
3259). Its `RenameFallback` says what a failed rename does:
`RemoveThenRename` only for files that won't move a file onto another
(the Playdate's SDK), never on a desktop, where it is `Never`.

A text can be whole for the storage and still no save (cut short by hand,
or by another program): only the game can tell. So a storage that keeps
the value before the last write gives it with `Storage::read_previous`,
and puts it back with `Storage::restore_previous`, which a game's
`KeptSave` calls (ticket 4316). `KeyFiles` does both, and a storage that
wraps another forwards both, or the copy is hidden without a word: the
engine's wrappers hold it with clippy's `missing_trait_methods`. Without
them a storage keeps no copy, as the web's.

The key `window` beside the game's own keys is the backend's, not the
game's: a desktop keeps the window's record there (*The window
and the cursor (desktop)*, below), so a game must not use it for its own data.

### `audio(&mut self) -> &mut dyn Audio`

The sound device:

- `music_playing(now)`: the music cue sounding and the seconds since it
  really started (once its file loaded, and once the output took it), or
  `None`; of two tracks sounding (a crossfade), the newest;
- `voice_playing(now)`: the file of the voice clip sounding, or asked for
  and still loading, or `None` once it has ended or was stopped,
  replaced, failed or given up on as late; a clip held by `suspend`
  still sounds. `None` by default; `PlayerDevice` answers it. While it
  names a clip, the groups the audio manifest's `ducks` lower go down
  (ADR-0099): a backend that answers `None` never ducks, and the gains of
  the next `play` carry the ducking, with nothing more to do;
- `play(&frame, now)`: one frame's audio. Take the frame's `gains` first
  (ADR-0091): every sound, track and voice clip plays at its own volume
  times its cue's gain (`gains.sound(cue)`, `gains.music(cue)`,
  `gains.voice()`, each a `Gain` in units of 1/4096), and a change reaches what
  is already playing. The sound groups behind them are worked out before
  the backend; it never sees the tree. Then play the `SoundRequest`s in
  order (a sound cue's file `variant`, an index into its `files`, at
  `volume` times `cue_volume` percent times its gain; a sound
  started with a handle the same way, looped if its cue says so, kept by its id as
  one playback that its `Volume` and `Stop` change alone, ADR-0055; a
  voice clip by its file in the game's voice folder; stop the voice; the
  clips coming, to load ahead; the clips kept, loaded whichever is asked
  for; `PauseSounds` pauses every sound started
  with a handle playing now, and `ResumeSounds` resumes them, ADR-0056),
  then apply the `MusicCommand`s (load, start at a gain, fade, stop), and
  check on what is still loading. Every track started and not stopped
  plays, so two sound at once in a crossfade, each at its own gain
  (ADR-0054). It is called every frame, with nothing to play
  too;
- the voices' folder is the backend's to find. A game may name the
  language it wants its voices in (`GameData::voice_lang`, from its settings
  and the language its text is in), and may change its mind while it runs.
  Between frames, once the game has loaded, compare `ctx.voice_lang()` with
  the last answer (`None` at first: the one folder the game gave, whose
  manifest its `Setup` had). When it differs, read that language's folder, or
  a wider language's (`pt` for `pt-BR`), never the source language's unless
  it is the one named; hand its manifest over with
  `App::set_voice_manifest`, `None` when there is no folder or it isn't
  read yet, and say nothing about a missing one. The shared player plays from
  the folder after `Player::set_voice_dir`, which stops the voice and frees
  its clips. `shuyi-app`'s is `crates/app/src/voice_folder.rs`;
- `stop_all()`: the game quit: stop the music, the voice and the sounds
  started with a handle;
- `suspend()` and `resume()`: the system suspended the game, and gave it
  back. `suspend` holds everything sounding (the sounds started with a
  handle, the voice, the music; a sound cue played once finishes), and
  `resume` brings it back, leaving a `PauseSounds` pause in place. Both
  are required, and a second call does nothing.

**Holding a sound** (ADR-0056): a backend that can pause pauses; one that
can't mutes it (volume 0) and lets it run on silently. A held sound
keeps the volume it is given and sounds at it when it is released, and
`music_playing` says where the track really is: a paused track's clock
holds, a muted one's runs. `shuyi-app` pauses, and the headless `Speaker` mutes.

**Which sound `shuyi-app` plays through** (ADR-0066, ADR-0252): the engine's
own mixer and output, `shuyi-sound` on `shuyi-sound-out`, in every build. The
feature `in-house-sound` of `shuyi-app` and `shuyi` chose it while quad-snd was
there too; it does nothing now, and its name stays (ADR-0252 §2).

**Play what you are told.** Which file of a cue plays, at what volume, and
which plays are dropped are the cue rules', which `App` applies before the
device (`shuyi_platform::audio::cues`, ADR-0139), so every backend plays the
same: a `SoundRequest::Sound` or `Start` already names its file (`variant`)
and its volume (`cue_volume`), and a backend never picks. A sound the game
added (`SoundRequest::Add`) plays at its own volume, full.

**Stop one copy alone.** The cue rules count each play of a sound as a copy
until its file's length has passed (ADR-0139 §4, ticket 2378), within a
cue's `max_copies` and the manifest's `max_voices`, so a backend's own
voice maximum never drops or steals a sound by a rule of its own. A
`SoundRequest::Sound` names its copy (`copy`, a `CopyId`; `CopyId::NONE`
for one no rules counted), and the rules cut one to make room with
`SoundRequest::StopCopy { copy }`, just before the play that takes its
place: stop that playback alone, and leave the other copies of its file
playing. A copy that has ended already is no error. The shared `Player`
does it for a backend that writes `Backend` (it keeps each copy's
`Playing` until `StopCopy` names it or its length has passed, and calls
`stop_playing`); a backend of a game's own does the same.

**Don't write the rules of playing yourself.** A cue's files, handled
sounds, fades and the music clock are
`shuyi_platform::audio::player::Player`'s (ADR-0063). It keeps a slot for
each file of a cue's `files`, so `variant` names the same file when one
failed to load, which then plays nothing. A backend writes its
`Backend` trait and returns a `PlayerDevice` from `audio()`:

- **required:** `load_sound`, `load_music`, `poll_music`, `length`, `play`,
  `set_volume`, `stop`, `set_playing_volume`, `stop_playing`;
- **provided, for what a device may lack**, each `Err(Unsupported)` by default:
  `pause` and `resume` (else the player mutes), `set_rate` (else the sound plays
  as recorded), and `set_loop_region` (ticket 2397, else a track loops whole).
  The first `Unsupported` of each is one warning, and of `set_loop_region` only
  for a cue that names a region;
- **a loop region**: once a looped track has loaded, the player calls
  `set_loop_region(track, region)` with the cue's `LoopRegion`, or `None` for a
  cue without one, and the backend says the `Looping` it will play: the cue's,
  else the region the file's tags name (an Ogg file's `LOOPSTART` and
  `LOOPLENGTH`), else the whole track, or `Unread` with why the file's tags
  don't read, which the player warns of naming the file. The way round is the
  backend's to make exact (a worker's decoder, a device's own loop range), never
  a seek at the moment it is heard. `music_playing` then says where in the track
  it is: past the region's end, back by its length each time round, so
  `MusicClock` reads what is heard. The headless `Speaker` loops whole tracks, and
  `shuyi-app` plays regions;
- **provided, for sounds a game makes at run time** (`SoundRequest::Add`, ADR-0087):
  `add_sound`, which readies the samples as a sound, says the backend can't by
  default, and the cue then plays nothing, with a warning; `remove_sound` stops
  one and drops it by default, and a device that frees it says so there. Every
  backend of the engine's has both;
- **provided, for an output that starts late** (ticket 3369): `reached(playing)`,
  whether the output has taken a play yet. A device that wakes from a power save
  calls back seconds after its stream opened (a Windows laptop's S/PDIF output, at
  1.5 s), and plays what was asked meanwhile from its first frame then. While it
  says `Some(false)`, the player holds the clocks it keeps from that play, a
  track's seconds and the end of a voice clip or of a counted copy, at each frame,
  and starts them at the frame that sees it taken, so `music_playing` never counts
  a second nobody heard. It asks as it plays, so a clock read before the next frame
  holds too. `None` by default: the
  backend can't say, and each clock runs from the play, as on the
  headless `Speaker`. `shuyi-app` says it from the mixer's queue
  (`Remote::reached`);
- **provided, for files that load while the game runs** (tickets 4174 and 4634):
  `still_arriving(file, files)`, whether a sound file that can't be loaded now
  may be later. The player asks it of a file that failed to load: on `true` the
  file waits, with no warning. The backend then calls
  `PlayerDevice::load_waiting(files, most)` once a frame until it answers 0: it
  loads at most `most` of the files no longer on their way, and one that fails
  then gets its warning. While a file waits, a sound played once plays nothing,
  then or later, and one started with a handle starts when its file is ready,
  unless it was stopped. `false` by default: every file is there from the start.
  A backend that wants no wait before the game's second frame makes its player
  with `Player::unloaded`, whose every file waits, and readies them in
  `load_ahead(wanted, files)`, which `load_waiting` calls first: a frame's share
  of the work, on a thread or for a bounded time, with `still_arriving` `true`
  for what isn't ready. `wanted` starts with what a screen asked for, then
  `Player::load_first`'s cues. `shuyi-app` does so
  ([ADR-0303](adr/0303-the-sound-bank-loads-while-the-game-runs.md)): one thread
  decodes, or on the web about 4 ms of each frame;
- **provided, with a default that works:** `load_sound_file`, for a device that
  loads a sound from its own path, `hold_output`, for a device whose whole output
  can stop while the system suspends the game, and `warn`, which says the player's
  problems in the backend's log.

A feature some backends lack is always added as a provided method, so that no
backend breaks. `shuyi_platform::Silent` plays nothing, for a backend with no
sound yet.

### `text_input(&mut self) -> Option<&mut dyn TextInput>`

The system's own keyboard for text (a console's, Steam's on-screen one),
if the device has one; `None` where the player types on keys, which come
through `poll_input`. `open(&ask)` shows it with the ask's prompt, text
and length, or is `false` if it can't now; `poll()` gives the answer
(`Typed(text)` or `Cancelled`) once the player closes it.

### `facts(&self) -> PlatformFacts`

Where the game runs (`shuyi_ui::PlatformFacts`, ADR-0060): the target's
id, whether the game may quit (`quit`: `System` where the player leaves
through the system, and a game shows no Quit), whether it is in a
window that goes full screen and back (`windowed`), and the keyboard,
pointer and touch screen the device has, and whether a file dropped on
the window reaches the game (`file_drops`: the backend's to say with
`with_file_drops`, since a profile doesn't; `shuyi-app` says `Heard` on
`desktop` and `web`), where the game's storage is (`storage_place`, with
`with_storage_place`: its folder, or the browser's site storage under its
prefix), how many bytes the storage held at the start and may hold
(`storage_used` and `storage_quota`, with `with_storage_usage`: `shuyi-app`
says them on the web, from `navigator.storage.estimate()`) and whether a file picker opens (`file_picker`, with
`with_file_picker`: `Opens` on the web alone), and how much motion it shows
(`graphics`, the profile's `GraphicsTier`; `shuyi-app` shows another in a
debug build when `SHUYI_GRAPHICS` names one, with `with_graphics`), and the
system's preferred languages, most preferred first (`languages`, with
`with_languages`, as the system writes them: each read as a tag, what
doesn't read dropped; a profile has none), and whether the window opened
filling the screen (`window_mode`, with `with_window_mode`: the Fullscreen
setting where none is saved; `Windowed` otherwise). A game picks its first language
from them (`FirstLanguage::System`), so a backend that can ask the system
says them: `shuyi-app` reads `sys-locale` on a desktop (its
`system-languages` feature, on by default) and `navigator.languages` on the
web (`languages.js`), and `shuyi-playdate` the device's `getLanguage`
(`en` or `ja`). One that can't leaves them empty, and the game starts in
its source language. Read them from the target's
profile with `PlatformFacts::from_profile` (`targets/<id>.ron`,
embedded: `shuyi-app` embeds its targets' with `include_str!`), or from
what the backend reads of the system. They are constant for a run: `App`
asks once, for the game's `Setup`, and the game's context keeps them
(`Ctx::platform`). There is no default: a backend always says which
target it is. A device with one pad says so with `with_device`
(`PlatformFacts::device`): the game starts on it, so help text names its
buttons from the first frame.

### `clock(&self) -> Option<PerfClock>` (has a default)

A clock to measure frames with, in debug builds
([ADR-0046](adr/0046-perf-traces-measured-by-the-backend-kept-by-app-beside-the-log-and-read-by-agents-as-json-lines.md)):
`PerfClock::Real(now_us)`, where `now_us` gives whole microseconds from
any fixed start and never goes back (`shuyi-app`'s reads the same clock as
its frame's time). `App` asks for it once, on its first frame, and only in a
build with debug tools (`shuyi_ui::DEBUG_TOOLS`): it times the game's
load, moves the clock into the game's context, and keeps a
`shuyi_ui::perf::FrameRecord` of each frame while the game's
`debug_tools` is on (`app.perf()`, `app.take_new_perf()`). A release
build never reads it. A backend without a clock leaves the default,
`None`, and nothing is measured. Never reset the device's timer in the
loop: a record's times are differences of its reads.

### `wall_time(&mut self) -> Option<WallTime>` (has a default)

The system's time now, in whole milliseconds since 1970
([ADR-0275](adr/0275-the-time-away-from-a-wall-time-the-save-holds.md)): a
game keeps it in its save, and works out at the next load how long the
player was away. It isn't the frame's time, and may jump. `App` asks at
each frame's start, counts on by the frame clock, and starts anew only
from an answer more than a second from its count, so answer it plainly
every time: `shuyi-app` gives the system's time (`Date.now()` on the
web), `shuyi-playdate` the SDK's `getSecondsSinceEpoch`. The default,
`None`, is for a device with no time of day: a game there was away for 0
seconds.

### `time_slept(&mut self) -> Duration` (has a default)

How long the device slept since the last call, if the clock `App::frame` is
given stops meanwhile
([ADR-0308](adr/0308-the-time-a-running-game-missed.md)). `App` tells the
game that time as missed, beside what it measures itself: a suspend, a pause
without focus and a late frame. The default, zero, is for a clock that goes
on, or a backend that sends `Suspend` and `Resume` around a sleep: answering
too would count the sleep twice. `shuyi-app` gives what the system's time
gained on the frame clock, over 2 seconds, on a desktop.

### `load_slice(&self) -> Option<LoadSlice>` (has a default)

How long one frame may run a game's load in steps for, and the clock that
times it
([ADR-0097](adr/0097-a-load-in-steps-a-slice-a-frame-from-the-platform-and-the-one-shot-load-kept-beside-it.md)):
`LoadSlice::new(length_us, PerfClock::Real(now_us))`. A backend whose
system ends a game whose frame runs too long gives one, from its target
profile's `budgets.load_slice_ms`; `shuyi-playdate` gives a second of the
SDK's timer, a tenth of the system's 10 seconds. `App` asks in every frame
that runs steps, in every build, and runs steps until the slice is used,
and at least one, or until a step waits (`Progress::Wait`). A run being
recorded or hashed takes no slice; a wait ends its frame all the same,
and the record counts the frames the load waited in as one with the frame
after, so it plays back where nothing waits. The
default, `None`, runs all the steps in one frame: right where a long frame
only shows the card longer (a PC, the web).

### `work_slice(&self) -> Option<WorkSlice>` (has a default)

How long one frame of the running game may spend on work the game cut in
slices, such as the hours a player was away, and the clock that times it
([ADR-0290](adr/0290-a-turn-games-time-and-the-work-time-of-a-frame.md)):
`WorkSlice::new(length_us, PerfClock::Real(now_us))`. `App` asks in each
frame that updates the game, in every build, and hands it to the game's
context (`Ctx::work_time`); a run being recorded or hashed gets none, so it
plays back the same. Give well under a frame: `shuyi-app` gives 8 ms. The
default, `None`, does one slice a frame.

### `memory(&mut self) -> Option<MemoryReading>` (has a default)

The device's memory now, in debug builds (ADR-0046):
`MemoryReading::new(HeapCounts::new(live_bytes).with_peak_bytes(peak_bytes)
.with_allocs(allocs))`, the heap's live bytes, their peak, and the
allocations and reallocations since the last call, in bytes asked for (never the allocator's own
overhead). `App` asks once a frame, at the end of a frame it keeps a
record of (so only with a clock, and only while `debug_tools` is on),
and puts the heap's counts in the record's `heap`. Count with
`shuyi_alloc_count::CountingAlloc` around the device's allocator, in a
debug build only: `shuyi-app` reads the global counter of
`shuyi_alloc_count`'s `global` feature (`global::reading()`), which
counts the whole process, every thread's allocations. A backend that
doesn't count leaves the default, `None`, and the records have no heap.

### `memory_scopes(&self) -> Option<MemoryScopes>` (has a default)

The heap counter's memory tags, in debug builds (ADR-0046 §6), so the
heap is counted by what it is for: `MemoryScopes::new(tag, enter,
leave)`, three plain functions over the counter's tags. `App` asks for
them with the clock, once, on its first frame and only with debug tools
on, and moves them into the game's context when it runs. Then the game's
frame tags what it allocates `update` and `draw`, each span its own
name, and `App` tags `load`, `paint`, `perf` and `app`. A counter with
tags is `shuyi_alloc_count::CountingAlloc::with_tags` (a header in front
of each block), and its functions are `shuyi_alloc_count::tags`'s `tag`,
`enter` and `leave`: `shuyi-app` gives them when `global::COUNTING`. A
backend whose counter has no tags leaves the default, `None`.

A backend with tags also tags each asset decode with its kind, so the
bytes a game keeps of each kind of asset count under it. When it starts,
before the game's load, it sets the registry's one decode watch,
`shuyi_assets::format::watch_decodes(DecodeWatch::new(before, after))`:
`before(kind)` enters the tag of the kind (`TagClass::Asset`) and gives
back the tag before as its token, and `after(token, decoded)` leaves it.
`crates/app/src/backend.rs` has the two functions to copy.

### `heap_snapshot(&mut self) -> Option<HeapSnapshot>` (has a default)

What holds the heap now, by memory tag, in debug builds (ADR-0046 §6):
the heap's live bytes and peak, and each tag's row (its class and name,
live bytes and blocks, bytes ever allocated, peak), its `frame` left 0.
`App::heap_snapshot` stamps the frame, only while debug tools are on,
and only when a tool or the trace file asks (every 600 frames), never
every frame: taking one allocates the rows. A counter with tags reads
its rows (`CountingAlloc::rows`) and hands them, with its counts and
`tags::overflowed()`, to `shuyi_platform::heap::snapshot(counts, &rows,
overflowed)` (the platform's `heap` feature), which `shuyi-app` and the
tool program share. A backend whose counter has no tags leaves the
default, `None`, and no snapshot is taken.

### `changed_files(&mut self, out: &mut Vec<String>)` (has a default)

The files that changed on disk since the last call, in debug builds
(ADR-0071): their paths in the bundle, each with its new bytes already in its
layer (`Layer::replace`). `App` asks once a frame the game runs, while debug
tools are on or while `watches_files` (below) says so, so a build that ships asks only for a folder the game named. A backend with files to watch
looks at them only every so often: `shuyi-app` compares the modification times
and sizes of the folders `read_folder` read, once a second, with no clock read
and no folder scanned when it has none; a file of a folder `read_folder_keeping`
read whose path its filter refuses is never read or reported. Keep what a frame shows of
`frame.reload_errors` too: a backend with a debug overlay draws them at the top
of the frame until they clear; one without ignores them. A backend that made
something from a file keeps it current itself: `shuyi-app` remakes the textures
of the changed paths, shows a picture's decode error beside those, and reads
`AppConfig::files` through the folder `watched_layer` read. A device with no
files to watch leaves the default, which adds nothing.

### `watches_files(&self) -> bool` (has a default)

Whether the game asked for a folder to be watched in every build, not only
one with debug tools (ADR-0095): a writer's preview program, built
optimized, that plays the files they save. `App` then asks for
`changed_files` with debug tools off too. `shuyi-app` answers whether a
folder was read with `read_watched_folder`, and in a build without debug
tools its poller looks at those folders only. The headless backend answers
what `HeadlessPlatform::set_watches_files` set. A device with no files to
watch leaves the default, `false`.

## The window and the cursor (desktop)

A desktop window opens as the player left it on that computer. The
backend, not the game, keeps a record of it, never in a profile: `shuyi-app`
writes the key `window` in the folder of the game's storage (beside the
computer's `profiles`), one RON value,
`(version: 1, width: 1024, height: 768, fullscreen: false)`:

- `width` and `height` are the last windowed size, never the fullscreen
  one, in the units the window system opens a window at (device pixels
  on Windows and Linux, points on macOS). A size under 320 × 200 (a
  minimized window) is never recorded.
- It is written once the windowed size and the mode have held for a
  second and differ from what was last written, and again as the game
  quits. A crash loses at most the last second's change.
- At the next launch the window opens at the record's size, clamped to
  320 × 200 and 16384 a side, and in its mode, with no windowed frame
  before fullscreen: the backend starts in that mode, and the loading
  card's and the errors' frames don't change it. A record that doesn't
  parse, or of another version, is ignored with one warning and counts as
  none.
- Without a record it opens at the game's `Window` size, windowed, or
  filling the screen where the game asks (`Window::with_fullscreen`, off by
  default). The player's Fullscreen setting, where none is saved, starts at
  the mode the window opened in (`PlatformFacts::window_mode`), so the
  options screen tells the truth; leaving fullscreen then gives the game's
  size, centred. Linux keeps a window and logs one line at the debug level,
  since under X11 miniquad can't leave fullscreen again. The web, a capture
  run and `open_window` ignore the wish.
- Leaving fullscreen puts the window back at its windowed size and where
  it was (on Windows; centred in the screen if it opened fullscreen).
- The web keeps no record (the page sizes the canvas), and neither does a
  capture run (ADR-0052).

On Windows, a window that fills the screen stays in the desktop's
composition (ticket 4647). A driver may take an OpenGL window whose client
area is exactly the screen out of it. Measured on Windows 11 with an Intel
chip: the display changed mode as such a window opened and each time an
overlay closed (60 to 90 ms with no new frame), while the desktop held a
black or an old picture of the game, which the overlay then showed. A style
other than a popup, or non-client rows past the screen, changed nothing. So
`shuyi-app` makes the window two columns wider than the screen, from its
creation on, and cuts them off with a window region
(`crates/app/src/window/win32.rs`). The game never sees them: the
display's size, the camera, the read-back and the pointer take the screen's
size from `window/view.rs`. Not measured: how a DX12 or Vulkan window
presents. 3326 tries that, and its window does without both measures here.

Whatever the window's mode, the game's own frames never go back on Windows.
The ways an older picture could show, each measured with a frame number read
back from the screen:

| What happens | What the screen would show | What the backend does |
|---|---|---|
| Windows goes from showing the window's buffer itself to composing it, or back, as it may at any time, with or without an overlay | on NVIDIA, one or two frames older than the last (4 to 8 ms), in full screen and in a window; on Intel none was seen | the window is layered (`WS_EX_LAYERED`) and fully opaque, so it is always composed (`win32.rs`) |
| the driver takes a window of exactly the screen | a black or an old picture | two columns more, as above |
| the snipping tool opens (Win+Shift+S, Print Screen) | the tool's own screenshot, taken about 0.1 s before it shows, over any program's window | nothing: the picture is the tool's, not the game's |
| the tool closes; the focus goes and comes back; another window covers the game and goes; F11 | the newest frame | nothing: the game draws every frame whole, covered or without the focus |
| the window is minimized and restored | Windows' own animation, from the picture it had | nothing |
| a frame is late, or the game rests | the last picture, longer | nothing: a buffer is swapped only after it is drawn whole |

A new desktop backend (the winit one, 3326) keeps the same record under
the same key, so a player's window survives the move.

The system's cursor hides over the picture when the mouse isn't in use,
as keyboard-and-pad games expect, with no code in the game (ticket 3314).
`shuyi-app` keeps the rule in `IdleCursor` (`crates/app/src/window.rs`),
fed after each frame with the clock, the mouse's position in whole pixels,
whether a mouse button was pressed, the window's mode and its focus:

- It starts shown, as the system's. It hides once the mouse has neither
  moved nor clicked for 2 seconds, and at once when the window enters
  fullscreen, or on the first frame of a fullscreen start.
- A move or a press of any mouse button shows it again.
- For 200 ms after the mode changes, a change of the mouse's position is
  the window moving under it (Windows sends one as the window enters or
  leaves fullscreen): it becomes the mouse's resting place and shows
  nothing. Leaving fullscreen alone doesn't show the cursor.
- It shows while the window lacks focus, so it is never hidden over
  another program.
- It never hides on a screen played with the pointer, windowed or
  fullscreen (ticket 2430): one whose last frame recorded at least one hit
  area (`GlyphBuffer::hits`), a widget's whole box (`Hit::AREA`) included,
  whatever its key bindings. `Pointed::of` reads it from the frame
  presented, and a card's or the errors' frame has none. A screen with no
  hit area hides the cursor as above.
- The backend tells the system only when the answer changes. Reading the
  mouse for this is not input: nothing of it reaches the game.

The cursor's shape is the frame's (`Frame::cursor`, a `CursorShape`):
`Game::cursor` chooses a hand where the pointer is over a hit area that
can be clicked, an arrow elsewhere and over a widget's whole box, or the
shape a screen asked for in that frame's update (`Ctx::set_cursor`, cleared
before each update). `shuyi-app` sets it when it changes
(`CursorLook`), as the nearest cursor miniquad 0.4.11 has, in one table
(`cursor_icon`): `Hand` is its `Pointer`, `Text` its `Text`, `Busy` its
`Wait`, and `Grab` its `Move`, as it has no grabbing hand. A backend with
no cursor ignores the field, and the Harness reads it
(`Harness::cursor_shape`).

The web does the same, through the canvas's CSS `cursor` (`none` while
hidden, else the shape's: `pointer`, `text`, `wait`, `move`). A capture run
never reaches it. Both times are *tunable* (`CURSOR_IDLE`, `MODE_SETTLE`).
A new desktop backend (the winit one, 3327) keeps the same rules.

## Files handed in at run time (optional)

A backend may read files from outside the game into a bundle layer
(`Layer::owned`, ADR-0004 §1) that the game lays over its own: the game
says where they come from and asks; the backend only reads. `shuyi-app`
reads a folder on disk on desktop (`read_folder`), and on the web the text
files the page holds (`shuyi_app::page::page_layer`), sending the page the
game's problems with them (`page::report`). The web has no API of its own
for either without `wasm-bindgen`, so it reaches the browser through a
miniquad JS plugin of the engine's, beside the page: `page-files.js` here,
as `gamepad.js` reaches the Gamepad API and `player-files.js` offers a file
([`crates/cli/web/README.md`](../crates/cli/web/README.md) lists them and
what each needs). Off the web, `page_layer` is always `None`. A game on
the short path gets the page's files with no code of its own:
`run_game` lays them over the game's when its data loads with them, and
reports either way. A device with nothing to hand in offers neither.

## Files the player keeps (optional)

A screen hands the player a file (`Ctx::offer_file(name, text)`), asks
them for one (`Ctx::ask_for_file(accept)`) or opens a folder of the game's
(`Ctx::open_storage_folder`). `App` carries the requests out after the
frame, in order, through three methods with defaults, and a name that
isn't one file's (a folder in it, empty, `..`) fails before a backend
sees it (`player_files::check_offered_name`):

- `offer_file(name, text) -> Option<Offered>`: a download
  (`Offered::Downloaded`), a file written at a path (`Written(path)`), or
  why not (`Failed`). A file of the name already there is never written
  over: `player_files::numbered_name` gives `farm (2).ron`. The default
  fails: no files a player reaches.
- `ask_for_file(accept) -> Option<ChosenFile>`: `None` while the player
  chooses, the backend adding `SystemEvent::FileChosen` to a later frame's
  events itself; or an answer now. A backend makes it from the file's name
  and bytes with `ChosenFile::from_bytes`, which refuses a file that isn't
  UTF-8 or is over 256 MB (`MAX_CHOSEN_BYTES`). The default refuses: no
  picker.
- `open_folder(folder) -> Result<(), String>`: the storage folder or its
  `exports` folder in the system's file manager; `App` logs an error as a
  `platform` warning. The default has no folder.

`App` hands the answers given at once to the game as the next frame's
first system events, so a session record holds them and a replay reads the
same text; a backend playing a record answers `None` (the headless one does,
while `push_frame` plays). `shuyi-app` writes an offered file into
`<data folder>/exports/` and opens folders with `explorer`, `open` or
`xdg-open` on a desktop, which has no picker (the player drops the file on
the window); on the web it downloads, and opens the browser's picker,
through its `player-files.js` plugin. Say where the storage is and whether
a picker opens in the facts (`facts`, above).

## The live link (optional)

A backend may offer the live link
([ADR-0047](adr/0047-the-live-link-json-lines-over-loopback-tcp-to-a-running-debug-build-read-only-but-a-players-input.md)),
so `shuyi attach` reaches a debug build running on it. The wire and its
server are `shuyi_platform::link` (the `link` feature); the backend
carries the lines and takes the picture and the heap snapshot.
`shuyi-app`'s listener
(`crates/app/src/link.rs`, its own `link` feature) is the one to read.

- **Only behind a cargo feature, and only with debug tools**
  (`shuyi_ui::DEBUG_TOOLS`) and the variable `SHUYI_LINK` set; otherwise
  log why and don't listen. Bind `127.0.0.1`, make a token (128 random
  bits, or `SHUYI_LINK_TOKEN`), and log `shuyi link: listening on
  <address>, token <token>`.
- **One `link::Server` per connection**, one connection at a time; tell
  a second one `Answer::Busy`, half-close it, and read it until it hangs
  up.
- **Before `App::frame`:** read what has come (non-blocking, never
  waiting), hand each line to `Server::handle` and send what it answers
  now, then put what `Server::input` gives in a list your `poll_input`
  adds **after the devices' own events**, so it goes where a player's
  input goes.
- **After `App::frame`:** send what `Server::after_frame` gives. If
  `Server::wants_screenshot`, read the frame just presented, before the
  device shows the next, and send `Server::screenshot(png, width,
  height)`: the window's pixels, upright, as a PNG. If
  `Server::wants_snapshot`, take a heap snapshot now with
  `App::heap_snapshot(&mut platform)` and send `Server::snapshot(&app,
  snapshot)`: the frames' records a `perf` request asked for, with it.
- On `Handled::Close`, send its line if it has one, then close and read
  nothing more. Drop a client that leaves more than `link::MAX_UNSENT`
  bytes unread, or sends a line longer than `link::MAX_LINE`.

## Session records

`App` can record everything a backend gives a game
([ADR-0072](adr/0072-session-records-app-notes-what-the-platform-gives-a-hash-per-frame-of-what-happened-and-ron-never-migrated.md)):
`app.record()` before the first frame, then `app.take_session()` for the
`shuyi_platform::session::SessionRecord`, whose `to_ron` is its text (a file
named `*.session.ron`). A backend writes no capture code: `App` notes each value
where it reads it (the frame's time, `wall_time`, `time_slept`, `system_events`, `poll_input`, `text_input`,
`music_playing`, and `display`, `storage` and `facts` at the load).

`shuyi-app` records with debug tools on, and never without
([ADR-0074](adr/0074-session-records-from-real-builds-whole-sessions-kept-beside-the-saves-and-a-screens-own-state-hash.md)):
on a desktop it writes `<unix ms of its start>.session.ron` to `sessions/` under
the game's data folder at quit and when the debug menu asks, the newest ten kept;
on the web that ask offers a download. A backend takes the ask with
`App::take_session_save` after each frame.

Two things hold for a backend that records:

- **A new value that reaches the game from the platform gets a field in the
  record and its playback in the same PR.** That is what keeps a record whole.
- **A backend hands the game nothing around the trait while recording**
  (`App::game_mut`), since that isn't in the record. The one exception is what it
  puts into `Setup` with `Start::before_load` (the voice manifest), which it also
  gives the record: `app.session_mut()` and its `voice_manifest`. A manifest
  of another language, later, goes through `App::set_voice_manifest`, which notes
  it in its frame (`FrameRecord::voice_manifest`).

Recording stops at `session::MAX_SESSION_FRAMES` (an hour at 60 frames a second)
and on `App::frame_after`, whose time isn't whole milliseconds, and the record's
`truncated` says so. A record holds a player's input and saves, so a build that
ships doesn't take one.

To play one: `session::prepare(start, &record, Stamps::Check)` checks the build's
stamp (`Start::made`) and gives what the playback can't promise; then `App::new`
on that start, `HeadlessPlatform::from_session(&record)`, and
`session::Playback::new(&record)`, whose `next` runs each frame at its recorded
time and says the first frame whose hash differs.

A game's tests do both on the test Harness (`Harness::start_recording`,
`from_session`, `play_to`): the book's
[*Recording a session*](../site/content/learn/book/testing.md#recording-a-session)
and the [`shuyi-test` skill](../skills/shuyi-test/SKILL.md).

## Logs

`App` hands its lines over once each (`app.take_new_log()`, [The
loop](#the-loop)); the backend's own lines, and those of the libraries it
uses, are its own. A backend sends both where a player or a developer can
read them: a device's backend (the Playdate's) to the device's own log, a
desktop's to a file.

`shuyi-app` sends every line through the `log` crate to one logger,
`shuyi_app::log_sink` ([ADR-0030](adr/0030-the-log-plain-lines-kept-per-app-output-only-and-handed-to-the-backends-sinks.md)),
which `run_app` installs first, inside the window. App's lines take
their category's name as the target (`storage`, `audio`, …), and so do
the backend's; a library's lines keep their module path (`gilrs::…`,
`macroquad::…`; `shuyi-app` turns on macroquad's `log-rs` feature, so
macroquad's own lines are `log` lines too). Each line reads

```text
    3.214 f182 WARN  storage: settings.ron couldn't be read (…); using the defaults
```

the seconds since the start, the frame about to run (0 before the first),
the level, the target and the text. It goes to:

- **a file on a desktop**, `latest.log` in the `logs` folder of the
  game's storage folder (`shuyi_app::storage::log_dir`). Each start moves
  the last three runs' files to `previous-1.log` to `previous-3.log`
  (oldest last). The first line names the engine's version, the system,
  debug or release, the storage's name and the game's version. A run
  writes 2 MiB at most, then a line saying the log was cut, then errors
  alone, 256 KiB more. Each line is written whole as it comes, so a crash
  loses nothing before it. Without a folder, or one it can't write, a
  game runs with no file;
- **stderr on a desktop**, in a debug build, or in a release build when
  `SHUYI_LOG` is set (a developer at a terminal): a Windows release build
  has no console;
- **the browser's console on the web**, by level: `console.error`,
  `console.warn`, `console.info` and `console.debug`;
- **a crash report's last lines** ([Panics](#panics)).

A run of `run_app` ends its file with a line of its own, written past the
filter and the caps (a capture run writes none):

```text
   83.400 f4980 INFO  platform: the run ended: the window was asked to close
```

Its seconds and frame are how long the run was. The reason is `the game
quit` (`App::quit_cause`), `the window was asked to close`, `the system ended
it (a sign-out, a shutdown or a signal)` or `a panic`.
Its first line ends with `, says how it ends`, and the next start, finding
such a file without the last line, logs one warning: that run was killed,
lost its power or stopped in a way the engine can't see, or is still open in
another window.

A frame that starts more than 2 s after the one before it, while the game
runs with focus and hasn't just resumed or loaded, logs a warning with the
time (`App::frame`, at most one a minute). On the web, with no file and no
last line, the console still gets it.

The files are where the saves are:

| System | `latest.log` |
| --- | --- |
| Windows | `%APPDATA%\<storage name>\logs\`, or `<Documents>\My Games\<folder>\logs\` for `DesktopFolder::MyGames` |
| macOS | `~/Library/Application Support/<storage name>/logs/` |
| Linux | `$XDG_DATA_HOME/<storage name>/logs/`, or `~/.local/share/<storage name>/logs/` |

Which lines pass is the `SHUYI_LOG` variable's filter on a desktop
(`shuyi_ui::log::LogFilter::parse`; nothing reads one on the web), and
`run_app` gives `App` the same (`app.set_log_filter`), so its 500 lines
are the ones the sinks got. Its items are split by commas, each one of:

- a level, `error`, `warn`, `info` or `debug`: the engine's categories
  at that level and more serious;
- a category's name (`assets`, `audio`, `input`, `screens`, `storage`,
  `platform`, `game`), `=` and a level: that category;
- any other name, `=` and a level: every other target that starts with
  it (`gilrs` covers `gilrs_core::…` too); of two such names, the longer
  wins.

A later item wins over an earlier one. The rest is the default: `info`
and more serious for the engine's categories, `warn` and more serious
for any other target (`LogFilter::allows_target`). For example:

```text
SHUYI_LOG=warn,audio=debug,macroquad=info
```

keeps warnings and errors, the audio's lines down to `debug`, and
macroquad's down to `info`. A value that isn't a filter (`loud`,
`audio=loud`, `=debug`) is ignored: the default is used, and one `WARN`
line of the target `platform` says why. Whatever the filter says, a
build without debug tools passes warnings and errors alone (ADR-0094).

Two kinds of line never reach these sinks: miniquad's own messages, plain
`eprintln!` and `println!` calls that stay on stderr (until macroquad
goes, ticket 3333); and a game's lines if the game installed a `log`
logger of its own before `run_app`, which keeps it (a line on stderr says
so).

A log holds file paths, and a path may hold the player's account name. A
game asks the player before it sends a log anywhere; the engine sends
nothing.

## Panics

A backend installs one panic hook that writes a crash report through the
storage it hands the game
([ADR-0079](adr/0079-crash-reports-one-panic-hook-per-backend-writing-through-the-games-storage-offered-once-and-the-games-record-added-on-native.md)):
`shuyi_platform::crash::CrashReport` at `crash_key(when)`, its text from
`to_text`, the newest few kept with `keep_newest`. Its frame is the one about to
run (`App::frame_number() + 1`), its top screen `Game::top_screen`, and its log
the last lines `App::take_new_log` gave. Its `fatal` is whether the panic ended
the game: `true` on the thread that runs the game, `false` on one the game
survives (a sound library's), which is kept and never offered
([ADR-0083](adr/0083-a-crash-report-says-whether-the-panic-ended-the-game-and-only-those-are-offered.md)).
A backend that can catch the game's frame adds the game's record
(`App::crash_record`) and ends the process without calling the game's system
hook. It adds the record, and honours a panic asked for on purpose, only in a
build with debug tools (`shuyi_ui::DEBUG_TOOLS`) or one whose game asked for
its record in release; and without debug tools its log's lines in a report are
warnings and errors only
([ADR-0094](adr/0094-release-exports-ship-no-symbols-no-debug-features-and-no-state-on-demand.md)). `App::load` offers the newest fatal report to the
game once (`Setup::last_crash`): a backend does nothing for that.

`shuyi-app`'s hook is `shuyi_app::crash`, set once a process over the hook
before it, which it then calls. It first logs the panic as an `Error` line of
the target `panic` ([Logs](#logs)): its message, `file:line` and thread, so the
log file has it too, and a panic the engine catches on purpose (a music file
that won't decode) is logged though it makes no report. What a game's
developer reads of it is [`crash-reports.md`](crash-reports.md).

`shuyi-app` runs on the headless backend below when `SHUYI_START_CHECK` names
a report: a shipped desktop game started with no window, for a release's
check ([desktop.md](targets/desktop.md#a-start-without-a-window)). Its log
goes to stderr with the default filter, and no file or crash report is
written.

## The headless backend, as a reference

`shuyi_platform::headless::HeadlessPlatform` is the smallest complete
backend: it plays input and system events queued by a test, keeps the
last frame presented, the rate it rests at (`rest`) and the frame cap it asked for (`frame_cap`; it
doesn't pace, and reports nothing), hands over a memory storage, and
stands in for the music player (`Speaker`). A test hands it a clock
(`with_clock(PerfClock::fake())`, `set_clock`), whose fake reads give
the same records on every run, and a heap: a fake one that moves by
fixed amounts with the frames presented (`with_fake_memory`), or a real
counter's reading (`set_memory`); `memory_calls` counts `App`'s asks. It
gives memory tags only when a test hands it some (`with_scopes`,
`set_scopes`): fakes that note what is entered. A test changes a file with
`change_file(layer, path, bytes)`: the next ask replaces it and tells its path
(`changed_asks` counts the asks), and `reload_errors` keeps what the last frame
asked to show. It keeps the files a game offers (`offered`), answers its
asks for a file from a queue (`answer_next_ask`; cancelled when it is
empty), notes the folders it opens (`opened_folders`), and says its
storage is a folder called `<memory>`. It plays a session record too (`from_session`, `push_frame`:
*Session records*, above). The test Harness (`shuyi_platform::harness`, the
`harness` feature) runs every game's tests on it, through the same
`App::frame` a device runs. Read it before writing a backend, and test a
new backend's translation the same way: a fake of the device's SDK on
one side, the engine's types on the other.

## Checklist for a new backend

- [ ] A crate of its own, depending on `shuyi-platform` (and `shuyi-ui`,
      `shuyi-assets`), with the device's SDK behind it.
- [ ] Each device crate it is built on in `tools/platform-facts.ron`: what
      it calls on each system, read in the vendor's documentation, and a
      guard for each behavior the backend relies on (a device that goes,
      comes back or moves among them).
- [ ] Each method above, and the loop calling `App::frame`.
- [ ] `facts` from its target's profile: the profile's id, read with
      `PlatformFacts::from_profile`, never the desktop's default; and the
      system's languages with `with_languages`, where the device says
      them.
- [ ] The frame cap applied and reported (`App::set_pacing`), or the
      device's fixed rate reported as the cap applied.
- [ ] Its storage passes the conformance suite.
- [ ] Its storage passes the power-cut suite over a fake of the device's
      medium.
- [ ] Its input tests: the device's buttons to `RawInputEvent`s, releases
      before presses.
- [ ] Its pixels match the raster (ADR-0052): a capture mode like
      `shuyi-app`'s (`crates/app/src/capture.rs`), the render card
      (`shuyi_ui::frame::raster::card`, drawn and compared as `shuyi-app`'s
      `render_card` example does) and a game's plans, within the plan's
      tolerance, in CI where the device can run there.
- [ ] With a pointer, its tests: the window's pixels to console pixels
      inside the frame and in the letterbox, a press and a release in one
      poll, the wheel's notches from the device's deltas, and a touch's
      release followed by `PointerLeft`.
- [ ] A panic writes a `CrashReport` through the backend's storage, or the
      backend's docs say why it can't.
- [ ] A target profile (`targets/<id>.ron`, ADR-0008 §1) naming it, and
      the target's device ticket for the numbers (ADR-0008 §6).
- [ ] For a closed console: a private repository, and nothing of it here.

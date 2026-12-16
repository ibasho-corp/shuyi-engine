---
id: "3221"
title: "A steady frame allocates no more than its tests pin: Hello, Grid with key caps, the toy's sprite map with corners and props, the text fills and the log sink"
type: infra
milestone: After MVP
model: opus-5.5 / gpt-6.2-sol
effort: high
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3221 — A steady frame allocates no more than its tests pin

## Context

The retro of PRs #379–#484 (T23) found that the sound mixer has a test
that its render allocates nothing (`crates/sound/tests/mix_alloc.rs`,
over `shuyi-alloc-count`'s global counter), and the frame has none.
Nothing measures what a frame of a game allocates once it is steady,
so a change that adds an allocation to every frame goes unseen until a
game's bench catches it, as 3218's text fill did (3219). Key caps
(3215, ADR-0124) are the newest per-frame drawing, and the game turns
them on in every hint next (game#0254,
`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/0254-key-caps-in-every-hint.md`).
A search of the game for `key_caps` and `KeyCapStyle` (game pinned at
engine `e738ffc2`) finds only that ticket, its `docs/engine/pins.md`
and its `shuyi-input` skill: the game draws no caps yet, so nothing in
it changes here.

The retro's hot spots, checked against the code of `main` at `5a1b6e29`:

- **`GlyphBuffer::clear_styles`** (`crates/ui/src/frame/glyph_buffer.rs`,
  about line 642) runs `BTreeMap::retain` over the whole `styles` map
  once for each row of the rect. `print_from` calls it once for each
  character it prints (about line 1103), and `fill_rect` (about line
  1137) and `blit` (about line 1243) once each. Once a key cap is on the
  buffer, every character printed after it visits every styled cell: a
  frame costs characters × styled cells. No allocation, but time.
  **Confirmed.**
- **The styles map itself** allocates each frame. Each frame starts
  with `fill_rect` over the whole buffer (`Game::redraw`,
  `crates/ui/src/game.rs` about line 743), which empties the map and so
  frees its nodes; the caps drawn after it insert their cells again
  (`set_glyph_style`), which allocates the nodes again. **Found while
  checking.**
- **`print_cap`** (`crates/ui/src/frame/glyph_buffer/caps.rs`, about
  line 42) makes a `String` of spaces (`" ".repeat(layout.extra)`) for
  each cap, each frame; `print_arrows` (about line 71) does the same for
  the arrows' picture. **Confirmed.**
- **`add_cap_box`** (same file, about line 97) builds a
  `Vec::with_capacity(5)` of the box's rectangles for each cap, each
  frame. **Found while checking.**
- **`KeyCaps::shown`** (`crates/ui/src/frame/key_cap.rs`, about line
  208) returns `Cow::Owned(u.to_string())` for a one-letter key name
  with `capitals` on (the default): one `String` for each such cap, each
  frame. **Found while checking.**
- **`Ctx::key_caps()`** (`crates/ui/src/ctx.rs`, about line 503) builds
  a `KeyCaps` every frame, with two palette lookups by name, and
  **`Game::frame_widths`** (`crates/ui/src/game.rs`, about line 724)
  clones `CellWidths` every frame. **Checked: neither allocates.**
  `CellWidths` and `KeyCaps` hold only `Rc`s, numbers and colours, so a
  clone counts references, and `Palette::lookup` takes a `&str`. Each
  costs a few map lookups and comparisons a frame. They stay as they
  are (*Out*).
- **On Windows, `after_frame`** (`crates/app/src/backend.rs`, about
  line 232) calls `window_size()`, which calls `win32::client_size()`,
  which calls `drops::miniquad_window()`. That runs `EnumThreadWindows`
  and, for each window of the thread, `GetClassNameW` and
  `String::from_utf16_lossy` (`crates/app/src/drops/windows.rs`, lines
  71–97), every frame, for a window that never changes. **Confirmed**,
  but it is the backend's, Windows only, and a test of `Game::frame`
  can't see it (*Out*).
- **The renderer's `buf.glyph_style(x, y)`** for each glyph drawn
  (`crates/app/src/render.rs`, about line 288) looks the cell up in the
  styles map: a lookup among the few styled cells, no allocation. It
  stays as it is (*Out*).

**Widened by the retro of PRs #489–#680 (2026-11-28)**, each hot spot
checked against `main` at `b5f697ce`:

- **The sprite grid skin's ground** (`crates/ui/src/grid/sprite/ground.rs`),
  every frame:
  - `paint_corners` (its loop at about line 150 visits every corner
    point of the view) calls `parts` for each picture, and `parts`
    (about line 190) pushes into a new `Vec` the pixels of each tile the
    picture covers: one allocation per corner point that is drawn, per
    corner layer. **Confirmed.** The retro's "about 1,900 a frame" is
    for a 40 × 22 view with two corner layers: (41 × 23) × 2 corner
    points.
  - `paint_tints` calls `tints` (about line 306) for each tile; its `Vec`
    allocates only for a tile that flashes or is in a range. **Confirmed,
    narrower than the retro said:** a plain tile allocates nothing.
  - `paint_props` (about line 229) collects the map's props into a `Vec`
    and sorts it every frame; `parts` then allocates for each prop.
    **Confirmed.** The retro's "a `BTreeSet` per prop" (`&BTreeSet::new()`,
    about line 240) **is wrong**: an empty `BTreeSet` allocates nothing.
  - **Found while checking:** `paint` builds `Shown::of(scene)`
    (`crates/ui/src/grid/corners.rs`, one `Vec` of the view's terrains)
    and `scene.tints()` (`crates/ui/src/grid/scene.rs`, about line 464:
    one `Vec` a tile, and one more for each tile in a range) every frame.
  Nothing measures it: this ticket's test drives Hello, Grid, whose
  stage is glyphs.
- **The menus:** `Ctx::label` and `label_styled` collect a `Vec` per
  call (`crates/ui/src/ctx.rs`, about lines 650 and 722), for a label
  with arguments; already in *Scope* below, from 3219.
- **#605's slow motion** (`Game::paced`, `crates/ui/src/game.rs`, about
  line 788): every frame of `Pace::Run`, debug tools off too, it takes
  `slow_events` (empty, so with no capacity) and extends it with the
  frame's events: one new `Vec` for each frame that has an event, and the
  old capacity dropped. **Confirmed.** A frame with no event allocates
  nothing, so a test of a steady frame with no input never sees it.
- **The log sink** (`crates/app/src/log_sink.rs`, `Sink::log`, about
  lines 180–202, and `LogFile::write`, about lines 460–466): each record
  makes the message's `String` (`record.args().to_string()`), the line
  (`format_line`), the crash note's line (`format!`) and the line with
  its end (`format!` in `write`), and writes it with one unbuffered
  `write_all` on the calling thread, under the file's `Mutex`. The
  retro's "two `format!`s" is four allocations. Shipped builds keep
  only warnings and errors (`kept_in_this_build`), so a quiet frame
  costs nothing; a frame that warns every frame costs four allocations
  and a system call each time.
- **Data text still parses on every fill:** `Lang::data_form_in`
  (`crates/assets/src/lang/forms.rs`, about line 119, from #499, ticket
  2266) hands out the form learned at load for a data text (a tip, an
  item's name), but nothing in the engine calls it: `Ctx::fill_text`
  (`ctx.rs`, about line 638) takes the text and calls `Form::of`, which
  parses a message every call, and so do the free `text::fill`,
  `fill_values` and `fill_styled` (`crates/ui/src/text.rs`). The retro
  said 3219 had it; 3219 is done (#485) and doesn't. The game wants
  this: game#1299
  (`github.com/ibasho-corp/visions-of-shuyi/blob/main/tickets/open/1299-the-games-text-fills-read-the-forms-its-languages-learned.md`)
  fills its tips through its own `tips::fill_text` and asks for an
  engine fill that reads the learned forms. It is not a blocker.

**Widened by the retro of PRs #720–#830 (2026-12-04)**, checked against
`main` at `0839c3e5`:

- **`Sprite::on_screen`** (`crates/ui/src/frame/slice.rs`, about line
  358) returns a new `Vec<Sprite>` on every call: one `vec!` for a sprite
  without a band, and one `Vec` it fills for a part of a half-step
  nine-slice (about line 415). The backends that draw a frame call it
  for each sprite with a band, every frame: `shuyi-app`'s renderer
  (`crates/app/src/render.rs`, about line 405) and the one-bit painter
  the Playdate draws through (`crates/ui/src/frame/onebit.rs`, about line
  1007). So each banded part of a framed panel allocates once a frame.
  The reference raster (`crates/ui/src/frame/raster.rs`, about line 311)
  calls it for every sprite, but it draws tests' and the render card's
  pictures, not a game's frames. **Confirmed.** No test counts it:
  `frame_alloc.rs` counts `Game::frame`, which builds the buffer and
  draws nothing.

Parked 3020 sets a budget of zero allocations in a steady frame on the
GBA and the DS, measured by `shuyi bench`, and says that each frame
which allocates gets a ticket of its own. This ticket is the first such,
on the desktop, and its test is how the count is kept from rising
before 3020 exists.

**Either order with 4118:** if 4118 is done, `shuyi-ui` already dev-depends on `shuyi-alloc-count`; if not, add it here and 4118 reuses it.

**Either order with 4119:** if 4119 is done, run the `frame_alloc` test also with `IdleMotion::On`; if not, 4119 adds that case.

## Nick input

None.

## Scope

**In:**
- **A test,** `examples/hello-grid/tests/frame_alloc.rs`, its own test
  binary with one `#[test]` (the counter is the whole process's, as
  `mix_alloc.rs` says), skipped in a release build as `mix_alloc.rs` is.
  It drives `shuyi_ui::Game<Hello>` directly with `Game::frame`, not the
  Harness: the Harness's `note_frame` builds a list of the screens'
  names every frame, which would count. With key caps on, it measures
  the title (its menu and its hints) and the stage (the map, its labels
  and its help bar), each 60 frames to warm up and then 120 frames
  counted, each frame read from `shuyi_alloc_count::global::reading()`
  before and after `Game::frame`. It asserts:
  - the most allocations in one counted frame of each screen equal the
    count pinned for it, a `const` in the test: lowering a pin is how a
    later fix records itself, and the test fails when the count drops,
    so the fix must lower it. Each pin has a comment saying which
    ticket set it last;
  - with caps on, a stage frame allocates no more than with caps off:
    a cap costs no allocation;
  - live bytes after the 120 counted frames equal those before them:
    a steady frame keeps nothing.
- **Key caps in Hello, Grid, off by default:** a field
  `pub key_caps: Option<KeyCapStyle>` on `Hello`, `None` from
  `Hello::load`, and `GameData::key_caps` returning it. The game looks as
  it does today, and no snapshot changes. The test sets it on the
  context's game before it builds the `Game`, and sets the frame's widths
  from Hello, Grid's font atlas as the platform does
  (`Game::set_widths(CellWidths::of(font))`, as `use_look_widths` in
  `crates/platform/src/app.rs` does), so the caps are placed by the
  font's ink.
- **The styles store without a scan and without allocating a frame:**
  replace `GlyphBuffer`'s private
  `styles: BTreeMap<usize, GlyphStyle>` with a list sorted by cell index
  that keeps its capacity (`Vec<(usize, GlyphStyle)>`). `clear_styles`
  finds each row's span with `partition_point` and removes it with
  `drain`; `fill_rect` over the whole buffer calls `clear`, which keeps
  the capacity. `glyph_style` is a binary search, and `set_glyph_style`
  an insert at its place (caps print left to right, so it is usually at
  the end). If the implementer keeps the `BTreeMap` instead, then
  `clear_styles` removes only the keys of `range(first..=last)` for each
  row and skips a row with none, and the test's pin shows the nodes it
  still allocates each frame. The field is private: no API change.
- **Caps that allocate nothing:**
  - `print_cap` and `print_arrows` print their spaces without a
    `String`: a private `print_blank(cx, y, cells, paint)` that runs
    `print_from`'s per-cell work for `' '` `cells` times, or `print_from`
    over a slice of a `const` string of spaces, taken in chunks.
  - `add_cap_box` adds its rectangles without a `Vec`: each one handed
    to `add_overlay` as it is made.
  - `print_cap` prints a one-letter name's capital without a `String`:
    `KeyCaps::shown` stays public and as it is. A private sibling returns
    the capital as a `char`, and the cap encodes it into a `[u8; 4]`
    (`char::encode_utf8`) for `print_from`, `text_width` and `layout`.
- **The text fill's lists and joins, which 3219 (done in #485) left:**
  - **No list per label:** `Ctx::label` and `Ctx::label_styled`
    (`crates/ui/src/ctx.rs`) collect a `Vec` of values on every call.
    They hand their values to the fill through a lookup over the
    label's own list instead (the crate-private `text::fill_form` and
    `text::value_of`, `crates/ui/src/text.rs`, about lines 207–221, which
    3219 left; it called them `fill_styled_by`). A `Label::Key`'s
    `[(String, Arg)]` gives that lookup as `&Args` does.
  - **A plain fill writes a `String`:** `fill`, `fill_values`,
    `Ctx::text_with`, `text_with_keys`, `fill_text` and `label` build a
    whole `StyledText` and then join it with `.plain()`
    (`text.rs`, `fill`). Instead they write into the `String` they
    return, through a private sink that a `StyledText` also takes.

  Public signatures don't change, and every text fills byte for byte as
  before: 3219's equivalence tests in `crates/ui/src/text/plain_tests.rs`
  still pass. The select's comparison and an argument written once are
  2268's (done: its walk borrows its values). The counts are pinned on
  top of 3219, of 2266 (done: no frame parses a text) and of 2268.
  - **Data text by key, parsed at load only:** a new
    `Ctx::data_text_with(&self, key: impl FnOnce() -> String, english:
    &str, args: &Args<'_>) -> String` (grep `tickets/open`: no ticket
    plans one) fills a data text through
    `Lang::data_form_in(self.effective_lang(), key, english)` and Ctx's
    private `fill_styled`, as `fill_text` fills, but with the form the
    load learned. `fill_text`'s doc says it parses its text each call
    and points at `data_text_with` for data text; the free `text::fill`,
    `fill_values` and `fill_styled` say the same of themselves. A new
    public method, additive: no break.
- **After 2268 (done):** pin the counts the test measures, which take
  2268's borrowed walk.
- **The sprite skin's ground allocates nothing a steady frame**
  (`crates/ui/src/grid/sprite/ground.rs`):
  - `parts` hands each part to a closure instead of a `Vec`, and says
    whether the picture is whole first (a pass that only checks, then
    one that draws): `paint_corners` and `paint_props` draw through it;
  - `tints` writes into a list the `Ground` keeps (or yields its tints
    through a closure), so a tile that flashes or is in a range
    allocates nothing either;
  - `paint_props` walks the props in drawing order without a `Vec` and
    a sort: row by row from the top, then across, by a `BTreeMap` range
    per row or a kept order the skin rebuilds only when
    `scene.look.props` changes;
  - `Shown::of` and `MapScene::tints` keep their lists in the skin
    between frames (a `RefCell` or a `&mut` state the skin holds),
    refilled in place. If one can't without a change to a public
    signature, leave it and name it in the completion notes.
  Every sprite-skin snapshot and test passes unchanged: the same
  sprites, clips and overlays in the same order.
- **A test of the sprite skin's steady frame:**
  `crates/ui/tests/sprite_alloc.rs`, its own test binary with one
  `#[test]`, shaped as `frame_alloc.rs` (warm up 60 frames, count 120,
  skipped in a release build). It paints the toy's map under the sprite
  skin (`shuyi_ui::toy::grid::sprite`) with its corner layer (the
  shore, `toy/grid.rs`, about line 191) and with props: the test gives
  the toy's look a prop picture (`Look::props`) and the map two props
  (`MapLook::props`), one of them at the view's edge so its picture is
  cut. It pins the most allocations in one counted frame, and that live
  bytes after equal those before. `shuyi-ui`'s `[dev-dependencies]` gain
  `shuyi-alloc-count` with `global`, as `shuyi-sound`'s have.
- **Slow motion that keeps its list:** `Game::paced` fills
  `slow_events` and hands back a slice of it, keeping its capacity
  frame to frame (clear it after the update, never `mem::take` it). The
  stage's count in `frame_alloc.rs` is taken over frames that each have
  one input event (a pointer move, through `FrameInput`), as well as
  over frames with none, so a list made per event is counted.
- **A banded sprite drawn without a list** (from the retro of
  2026-12-04): a new public `Sprite::each_on_screen(&self, scale: u32,
  mut f: impl FnMut(Sprite))` hands each screen part to `f` as
  `on_screen` lists them, in the same order, and allocates nothing
  (`slice.rs`'s `fill` writes into a closure instead of a `Vec`).
  `on_screen` stays public and as it is, built on it. `shuyi-app`'s
  renderer (`render.rs`, about line 405) and the one-bit painter
  (`onebit.rs`, about line 1007) draw through `each_on_screen`. The
  reference raster may too. Additive: no break (grep `tickets/open`:
  no ticket plans the name).
- **Either order with 3292:** 3292 makes `GlyphBuffer::place` append
  without walking when an item ranks no lower than its layer's last.
  The debug view's gizmos rank above every keyed item
  (`GlyphBuffer::sort` gives a gizmo `None`), so a keyed `Over` item
  placed after them still walks every gizmo (found by the retro of
  2026-12-04). If 3292 is done and that walk is still there, start it
  at the first gizmo, with a test counting the items compared (at most
  one per placement for 1,000 keyed `Over` items after 100 gizmos) and
  the order unchanged; if 3292 is done and the walk is gone, nothing to
  do. If 3292 isn't done, nothing to do here (3292 covers it).
- **The log sink: no allocation a record, one write a frame:** the sink
  keeps one line buffer under its `Mutex`, cleared and written into
  with `write!` for each record (the message, the line and its end),
  and the crash note takes its line from that buffer (its own
  `String`, since `note_log` keeps it: the one allocation left, named
  in the doc). The file writes through a `BufWriter`, flushed at the
  end of each frame (the backend's `after_frame`), at once for an
  error line, before a crash report is written, and on exit. A test in
  `crates/app/tests/log_sink.rs` counts the allocations of 100 warnings
  logged in one frame (`shuyi-app` already has `shuyi-alloc-count`) and
  checks the file holds them after the frame's flush.
- **The game:** pinned at engine `230080db`; `gh search code --repo
  ibasho-corp/visions-of-shuyi 'data_form_in'` finds only its pin ledger
  and game#1299, which can then fill its tips by key through
  `data_text_with` where it has a `Ctx`. It needs nothing else.

No public API changes but `Ctx::data_text_with` and
`Sprite::each_on_screen` (added), and nothing a
game sees changes: every frame draws the same cells, styles and items
as before, so no `Breaking:` line. `Behaviour:` line: shuyi-app: the
log file is written once a frame (an error at once), so a native crash
loses at most its last frame's warnings and lower. The game's next pin
move needs nothing for it.

**Out (do not do):**
- `Message::parse` on each fill of a message: 2266 (done) took it out
  of the frame. A select's comparison and an argument's copy: 2268
  (done) took them out. This ticket pins the count either way.
- Rebuilding `Ctx::key_caps()` and `Game::frame_widths` only when what
  they read changes: they allocate nothing, and a cache would have to
  follow the palette's reloads, the theme, the language and the screen.
- The Windows window lookup in `shuyi-app` (`miniquad_window`, called
  through `window_size()`): the backend's, Windows only, and out of
  this test's reach. Since 3222 it lists the thread's windows only
  until it finds miniquad's, and keeps it.
- The renderer's lookup of each glyph's style in `shuyi-app`: a binary
  search over the few styled cells, no allocation.
- `shuyi bench`'s `allocs_per_frame` and the budgets of the GBA and the
  DS (parked 3020).
- Getting to zero allocations a frame. The pin is what the frame
  allocates once the hot spots above are fixed; what remains is named
  in the completion notes, each with its source, for later tickets.
- Raising a pin to pass the test (`AGENTS.md` rule 6). A change that
  needs more allocations a frame says why in its PR and in the pin's
  comment.
- A public fill from a `Form` for code with no `Ctx` (game#1299's other
  half): the game asks Nick before that is filed.
- The free `text::fill*` functions reading learned forms: they take a
  text, not a key, so they parse; their docs say so.
- A log thread: the buffer and a flush a frame are enough for a warning
  every frame.
- The native crash report's log lines: 3337 reads the faulted run's
  file as written, and a fault loses at most what the last frame
  buffered below an error.
- `GlyphBuffer::place`'s walk past the other layer's items: 3292.
- The parked 2360 (a tile-layer painter culled to the camera) rewrites
  the ground's painting; if it is unparked first, this ticket's pins are
  taken on its painter.

**Estimated size:** about 2,450 lines (code 900, tests 1,350, docs 200):
the frame test, styles store and caps (about 900), the sprite skin and
its test and slow motion (about 650), `each_on_screen` (about 150), the
text fills and data text by key (about 450), the log sink (about 300).

**Split:** past 1,000 lines, split off (1) the text fills (the labels'
lookup, the plain fill's sink and `data_text_with`, with `parses.rs`'s
tip) and (2) the log sink into a new ticket each, and keep the frame
test, the styles store, the caps, the sprite skin, slow motion and
`each_on_screen` here.

## Implementation steps

1. Add `key_caps: Option<KeyCapStyle>` to `Hello`
   (`examples/hello-grid/src/lib.rs`), `None` from `Hello::load`,
   `load_on` and `load_from`,
   and `fn key_caps(&self) -> Option<KeyCapStyle> { self.key_caps }` in
   its `GameData` impl.
2. Write `examples/hello-grid/tests/frame_alloc.rs` from
   `crates/sound/tests/mix_alloc.rs`'s shape: a `counts()` helper, the
   `cfg_attr(not(debug_assertions), ignore = …)`, one test. Build the
   title with `hello_grid::game(ctx)` and the stage as `Start`'s
   `harness_of` does (`StageScreen::new(&mut ctx).briefed()` in
   `Game::new`), each from `hello_grid::ctx(seed)` with
   `ctx.game.key_caps = Some(KeyCapStyle::new())`, and once more with
   caps off for the stage. Set the widths from `ctx.game.font`. Warm up,
   count, and print the counts measured (`eprintln!`) before asserting,
   so a run shows the numbers. Run it before any fix and write the
   counts down for the PR.
3. Replace the styles store and `clear_styles` (*Scope*). Keep
   `glyph_style`, `set_glyph_style` and `glyph_styles` as they are seen
   from outside, `glyph_styles` row by row as today.
4. Make `print_cap`, `print_arrows` and `add_cap_box` allocate nothing
   (*Scope*).
5. Move `Ctx::label`, `label_styled` and the plain fills onto the
   label's lookup and a private sink (*Scope*). 3219's equivalence tests
   must still pass. Add `Ctx::data_text_with`, its docs, and a line of
   `crates/ui/tests/it/parses.rs`'s `Texts` screen that fills a tip, a
   plural data text, by key through it. The toy's language has no data
   text today: the test gives its `Lang` one (a tip with a plural), built
   as `crates/assets/src/lang/forms/tests.rs`'s `lang()` builds one for
   `a_data_text_has_its_form_along_the_chain`. Then
   `no_frame_of_the_toys_screens_parses_a_text` covers it (and fails
   with `fill_text` in its place, checked once by hand).
6. Write `crates/ui/tests/sprite_alloc.rs` and run it before any fix;
   write the counts down. Then make the ground allocate nothing
   (*Scope*), and keep `crates/ui/src/grid/sprite/tests.rs` passing
   unchanged.
7. `Game::paced` keeps `slow_events`; `frame_alloc.rs` counts frames
   with one event too.
8. `Sprite::each_on_screen`, and the renderer and the one-bit painter
   drawing through it. In `sprite_alloc.rs`, a second count: a buffer
   holding a half-step nine-slice panel (built as
   `crates/ui/src/frame/onebit/speed_tests.rs`, about line 1399, builds
   one) drawn 120 times through `onebit::render` after 60 to warm up,
   pinned like the others. Its banded parts allocate nothing.
9. The log sink's buffer and flush; its allocation test.
10. Run the tests and pin the counts they measure.
11. List in the completion notes what still allocates in a steady frame
   and where (read with a breakpoint or a backtrace in the counter, or
   by bisecting the drawing), and the counts before and after.

## Acceptance criteria

- [ ] `examples/hello-grid/tests/frame_alloc.rs` runs in `cargo test -p
      hello-grid` in a debug build, its own test binary with one test,
      and fails when a change adds an allocation to a steady frame of
      the title or the stage (checked once by hand with a `Vec::new`
      pushed in `Game::redraw`, then removed).
- [ ] With caps on, a counted stage frame allocates no more than one with
      caps off.
- [ ] Live bytes after the 120 counted frames equal those before them,
      for each screen.
- [ ] `clear_styles` no longer visits styled cells outside the rect it
      clears (by the code: a range or a binary search, no `retain` over
      the whole store).
- [ ] `print_cap`, `print_arrows`, `add_cap_box` and the one-letter
      capital make no `String` or `Vec`.
- [ ] `Ctx::label` and `label_styled` build no `Vec`, and a plain fill
      builds no `StyledText` to join. Checked by the code, and by 3219's
      equivalence tests still passing.
- [ ] `parses.rs` fills a tip through `Ctx::data_text_with` and counts no
      parse; with `fill_text` in its place it counts one (checked once).
- [ ] `crates/ui/tests/sprite_alloc.rs` pins the toy's sprite map's
      steady frame with its corner layer and two props, and fails when a
      `Vec` is pushed in `paint_corners` (checked once, then removed).
- [ ] A stage frame with one input event allocates no more than one with
      none.
- [ ] `sprite_alloc.rs` pins the one-bit painter's frame of a half-step
      nine-slice panel, and fails when `onebit.rs` draws through
      `on_screen` again (checked once, then put back).
- [ ] `each_on_screen` gives the same parts in the same order as
      `on_screen` for every case of `crates/ui/src/frame/slice/tests.rs`.
- [ ] 100 warnings in one frame make no allocation but the crash notes'
      lines, and the log file holds them after the frame's flush; an
      error line is in the file before the frame ends.
- [ ] Every existing frame, cap and snapshot test passes unchanged.
- [ ] Hello, Grid looks as before: no snapshot of it changes.
- [ ] The PR states each screen's count per frame before and after the
      fixes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534); `shuyi-screen`'s text section names `Ctx::data_text_with` for a tip.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `examples/hello-grid/tests/frame_alloc.rs`,
  `crates/ui/tests/sprite_alloc.rs` and the log sink's count in
  `crates/app/tests/log_sink.rs`, as in *Scope*; the tip in
  `crates/ui/tests/it/parses.rs`.
- Unit: `Ctx::data_text_with` fills as `fill_text` does on the same text
  (plural, select on `device`, a key), in the source language and in a
  pack's; `paced` under `Run`, `Skip` and a resume keeps the events'
  order as before.
- Property: in `glyph_buffer.rs`'s proptest module, a random sequence of
  prints (plain and styled, narrow and wide, with caps on), `fill_rect`s,
  `set_glyph_style`s and `blit`s over a buffer leaves `glyph_styles()`
  equal to a model that keeps a `BTreeMap` and clears a rect with the
  old full-scan `retain`.
- Unit: `each_on_screen` against `on_screen` (same parts, same order),
  for a sprite without a band and for each part of a half-step
  nine-slice, stretched and tiled.
- Unit: a cap with a one-letter name, with `capitals` on and off, and
  the arrows' picture print the same cells, styles and items as before
  (the existing `caps_tests.rs` cases pass unchanged; add a one-letter
  case with `capitals` off if none exists).

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

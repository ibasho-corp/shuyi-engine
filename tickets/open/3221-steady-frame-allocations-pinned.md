---
id: "3221"
title: "A steady frame allocates no more than its tests pin: Hello, Grid with key caps, the toy's sprite map with corners and props, the text fills and the log sink"
type: infra
milestone: After MVP
model: opus-5.6 / gpt-6.2-sol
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
  line 1094) returns at once while no cell is styled, and otherwise runs
  `BTreeMap::retain` over the whole map once for each row of the rect.
  `print_from` calls it once for each character it prints (line 1751),
  and `fill_rect` (line 1787) and `blit` (line 1919) once each. Once a
  key cap is on the buffer, every character printed after it visits every
  styled cell: a frame costs characters × styled cells (150 styled cells
  and 1,000 later characters are 150,000 visits). No allocation, but
  time. **Confirmed**, again on 2026-12-22.
- **The styles map itself** (`Styles(Option<Box<StyleMap>>)` since 4119,
  boxed to keep the buffer small) allocates each frame once it is big.
  Each frame starts with `fill_rect` over the whole buffer
  (`Game::redraw`), which empties the map. An emptied `BTreeMap` keeps
  its last leaf, room for 11 cells, and frees its other nodes, so the
  caps drawn after it allocate those again. The doc comment of `Styles`
  says a frame drawn again sets its styles without allocating: true up to
  11 styled cells only. **Found while checking.**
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

**Widened by the audit of 2026-12-22**, by reading the code; every count
here is read, none measured:

- **Each key's name in a hint** (`GameData::key_text_styled`'s default,
  `crates/ui/src/ctx.rs:201`) builds the whole styled cursor name
  (`cursor_keys_styled`) and joins it with `.plain()`, only to see whether
  the key's name was the cursor's. With the cursor on letters that is
  about 18 allocations thrown away for each placeholder: 4 lists cloned by
  `Keymap::primary` (`chords_for` clones the action's list, `keymap.rs:267`
  and 348), 4 chord names, 7 spans, the span list and the join. With the
  arrow keys it is about 7. `{Cursor}` builds the name twice.
- **Every label looks up three words for keys**
  (`keys.not_mapped`, `keys.arrows`, `keys.chord_join`): `text_with`,
  `text_styled` and `fill_text` call `help_keys()` before they look at the
  text, a text with no key in it too. Time, no allocation.
- **The glyph skin's ranges.** `GlyphStyle::draw_tiles_shown`
  (`crates/ui/src/grid/glyph/style.rs:205`) builds the same
  `MapScene::tints` each frame as the sprite skin. `Tints` is a
  `Vec<Vec<RangeName>>`: one list for the view and one for each tile in a
  range, so 101 for a range of 100 tiles. `GlyphSkin` is `Copy` and built
  in `const` items, so it can't keep a list between frames.
- **`RangeShow::overlays`** (`crates/ui/src/grid/ranges.rs:240`) returns a
  new `Vec` for each tile it is asked about, in both skins. It allocates
  only for a look with an outline or a relief. `RangeShow::TINT`, which
  Hello, Grid uses, pushes nothing.
- **Music.** The platform calls `Game::set_music_playing`
  (`crates/ui/src/game.rs:490`) every frame, and while music sounds it
  makes a new `MusicClock` with `cue.to_owned()`: one `String` a frame.
  A test that only calls `Game::frame` never sees it.
- **Text runs.** `fill_rect` over the whole buffer sets `self.runs =
  None`, which frees the box and its list, under a comment that says "the
  lists keep their room". That is true of `items` and false of `runs`.

Parked 3020 sets a budget of zero allocations in a steady frame on the
GBA and the DS, measured by `shuyi bench`, and says that each frame
which allocates gets a ticket of its own. This ticket is the first such,
on the desktop, and its test is how the count is kept from rising
before 3020 exists.

**From 4118 (done):** `shuyi-ui` already dev-depends on `shuyi-alloc-count` (with `global`), and `crates/ui/tests/fill.rs` is a test program of its own on the counter: a whole-buffer clear and a fill over 1,000 sprites allocate nothing once warm.

**From 4119 (done):** run the frame test also with `IdleMotion::On`: `GlyphBuffer::clone_from` now keeps the debug frame's copy of the screens' drawing in its own memory, and `crates/ui/tests/stack_frame_alloc.rs` pins that for the toy's lobby.

**From 3929 (done):** a test never reads the whole process's counts:
`crates/xtask/src/heap_counts.rs` fails any test file that names
`global::reading`. `global::thread_reading` counts the calling thread's
calls only, so an allocation test no longer needs a test program of its
own, and a new one is one more link of the crate for nothing.

Line numbers above the audit's part are of the day each was written: find
the code by its name.

Amended 2026-12-22 (audit): the work is in four parts, of which A is this
ticket's and B, C and D are split off first; the tests count their own
thread in `tests/it/`; key names, range tints, music and text runs are
counted too; parts B and C also drop work done twice, a test's copy of the
old fill, and a gap in `parses.rs`.

## Nick input

None.

## Scope

Four parts, each able to land alone. **Part A is this ticket.** B, C and D
become tickets of their own before any code (*Split*, below).

**In, part A: the frame test, the styles store, the caps, slow motion,
music and text runs.**
- **A test,** `examples/hello-grid/tests/it/frame_alloc.rs`, a module of
  Hello, Grid's `it` test program, skipped in a release build as
  `crates/sound/tests/mix_alloc.rs` is.
  It drives `shuyi_ui::Game<Hello>` directly with `Game::frame`, not the
  Harness: the Harness's `note_frame` builds a list of the screens'
  names every frame, which would count. With key caps on, it measures
  the title (its menu and its hints) and the stage (the map, its labels
  and its help bar, idle and with a piece picked up, so a range is open),
  each 60 frames to warm up and then 120 frames counted, each frame's
  calls taken with `shuyi_alloc_count::global::thread_reading()` before
  and after `Game::frame`. It asserts:
  - the most allocations in one counted frame of each screen equal the
    count pinned for it, a `const` in the test: lowering a pin is how a
    later fix records itself, and the test fails when the count drops,
    so the fix must lower it. Each pin has a comment saying which
    ticket set it last;
  - with caps on, a stage frame allocates no more than with caps off:
    a cap costs no allocation;
  - live bytes after the 120 counted frames equal those before them:
    a steady frame keeps nothing. They are read from `global::rows()`
    under a tag of the test's own (`tags::tag`, `tags::enter`), as
    `mix_alloc.rs` reads its peak. (Allocations equal to frees is no
    substitute: a grown list counts as an allocation and no free.)
- **The ui's allocation tests in one module,**
  `crates/ui/tests/it/alloc.rs`: `tests/fill.rs` and
  `tests/stack_frame_alloc.rs` move there with one `allocs()` helper in
  place of two, and the comment in `crates/ui/Cargo.toml` follows. That
  is two test programs fewer to link. The command in the doc of `fill.rs`'
  `timing` becomes `--test it`, and what names the old path follows:
  `cut_tests/timing_tests.rs:12`, and the open tickets a grep finds.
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
  replace the `BTreeMap` in the private `StyleMap` with a list sorted by
  cell index that keeps its capacity (`Vec<(usize, GlyphStyle)>`). It
  stays behind the one box of `Styles`, whose size 4119 chose, and
  `StyleMap::clone_from` refills the list in its own capacity, so
  `stack_frame_alloc.rs`' check still passes. The doc comments of
  `Styles` and `StyleMap` say what is then true. `clear_styles`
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
- **Slow motion that keeps its list:** `Game::paced` fills
  `slow_events` and hands back a slice of it, keeping its capacity
  frame to frame (clear it after the update, never `mem::take` it). The
  stage's count in `frame_alloc.rs` is taken over frames that each have
  one input event (a pointer move, through `FrameInput`), as well as
  over frames with none, so a list made per event is counted.
- **Music that keeps its cue:** `Game::set_music_playing` updates
  `ctx.music_clock` in place when the cue is the one it holds, keeping its
  `String`. `MusicClock::from_elapsed` stays as it is; the two share a
  private function for the position and the length. A case in `alloc.rs`
  calls it with the toy's `theme` before each frame, as the platform does.
- **Text runs that keep their list:** a whole `fill_rect` clears `Runs`
  and keeps its box, and an empty one equals `None` (an equality by
  content, as `Styles` has), so two frames with no runs are still equal.
  `clone_tests.rs:126`, which asks for `None`, asks for no runs instead.
  Each run's own text is still one `String` a frame: the pin says so. A
  case in `alloc.rs` draws one run a frame.

**In, part C: the text fills and the key names.**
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
  before: 3219's plain-against-message and form-against-text tests in
  `crates/ui/src/text/plain_tests.rs` still pass. The select's comparison and an argument written once are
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
- **The copy of the fill from before 2268 goes, after the plain fill is
  rewritten.** `filled_before` (`crates/ui/src/text/plain_tests.rs`, about
  lines 235-282) calls the same `message.walk`, `split_tokens`, `value_of`
  and `StyledText` pushes as the code under test, so it is no independent
  oracle. It is the only check with argument-filling code of its own, so it
  stays until the plain fill's new sink passes against it. Then delete it
  with `Coins` and its two users: the corpus test
  `every_text_of_the_toy_and_hello_grid_fills_with_lent_values_as_it_did_with_copies`
  and the proptest `a_text_fills_with_lent_values_as_it_did_with_copies`
  (about lines 284-347). In the same PR add one table to
  `crates/ui/src/text/styled_tests.rs` with the expected text written by
  hand: a game's own `ToArg` value, `u128::MAX`, a `String` of two words
  (plain as a value, joined with a no-break space as a key), a `char`, a
  numeric `device` choosing a select's branch `7`, and an unknown name
  written back. `crates/assets/src/message/lent_tests.rs` already covers
  the lending itself. 3219's plain-against-message tests and the
  form-against-text tests stay: they are the safety net. About 95 test
  lines fewer, net (estimated), and one 256-case proptest and one corpus
  sweep fewer a run.
- **A key's name costs no throwaway strings:** a private
  `is_cursor_name(keys, &text)` in `crates/ui/src/input/help_keys.rs`
  compares the cursor's name with `text` piece by piece, and
  `GameData::key_text_styled` builds the styled cursor only on a match.
  `Keymap::primary` and `primary_button` read the first entry without
  cloning the list; without that the comparison still allocates four
  lists. A game whose `key_text` gives the cursor's name for a word of its
  own gets what it gets today. On a controller `cursor_buttons_name` still
  builds its lists: left as it is, and named in the notes.
- **The words for keys are looked up when a key is named:** `Ctx::text_with`,
  `text_styled` and `fill_text` (`crates/ui/src/ctx.rs`, about lines 1090,
  1139 and 1099) pass `self.help_keys()` eagerly, and it looks up three
  texts (about lines 1300-1307) for every label. That is 5 searches where 2
  are used in the source language, and 14 where 5 are used with a pack
  (counted from the code). The callers that pass the active keys build their
  `HelpKeys` inside `fill_styled`'s lookup, lazily and once per fill (a
  `core::cell::OnceCell` in the private `fill_styled`), never once per
  placeholder: a help line naming four keys would then do 12 lookups. A text
  with no key in it asks the language for one text. `text_with_keys` and
  `text_styled_with_keys` keep their signatures.
  The two key bullets save about 36 heap calls a help line with the arrows
  and about 80 with WASD (counted by reading), 1 to 3 % of Hello, Grid's
  frame and under 0.1 % of the desktop's 20 M instruction budget
  (estimated): take a bench number before and after.
- **After 2268 (done):** pin the counts the test measures, which take
  2268's borrowed walk. Pin a help line with the cursor on letters and
  one with it on the arrows.

**In, part B: the grid skins and banded sprites.**
- **`Tints` in two flat lists,** the start of each tile's ranges and the
  names, filled by counting and then placing: two allocations a frame in
  either skin however many tiles are in a range. Its fields are private
  and `at` still returns `&[RangeName]`, so nothing breaks. A tile a layer
  lists twice is in it twice, as today. `tints_at` reads `self.ranges`
  directly, and still answers nothing for a tile the scene lacks.
- **A range's lines without a list a tile:** `RangeShow` gains a
  crate-private `each_overlay(.., f: impl FnMut(Overlay))` which both
  skins draw through; the public `overlays` collects from it.
- **The sprite skin's ground allocates nothing else a steady frame**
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
  - what stays is pinned: the two lists of `Tints` and the one of
    `Shown::of`.
  Every sprite-skin snapshot and test passes unchanged: the same
  sprites, clips and overlays in the same order.
- **Work the ground does twice** (read from the code on 2026-12-22, not
  measured; part B rewrites the same functions):
  - `Ground::paint_tints` (`grid/sprite/ground.rs`, about lines 312-328)
    calls `show.strength` and `self.own(dx, dy)` for every tile before it
    knows whether anything tints it. With no range and no flash,
    `paint_tinted` draws nothing and `RangeShow::overlays` returns an empty
    list, so `continue` when `self.tints.at(dx, dy)` and `tile.flashes` are
    both empty: 880 `own` calls in place of 1,760 on a 40 x 22 view.
  - The terrain's colour that `tints` looks up for every tile, even with no
    flash: 4636 does it.
  - `Shown::of` (`grid/corners.rs`, about lines 46-60) evaluates `raw` for
    each place twice: fill the list first, and work out the bounds only if
    an entry is `None` (1,008 reads in place of 2,016 on the same view).
  - `TileMotion::picture` (`grid/motion.rs`, about lines 152-171) sums a
    `ByTile` clip's `cycle_ms` in `offset` and again in `frame_at`: keep
    each clip's cycle from `insert`. Keep the position hash, which the test
    constant `BY_TILE_AT_0` pins.
  - The glyph skin's two palette lookups by name for each tile
    (`draw_terrain`): 4636 does it, since a game measured them at 16% of
    its one-bit idle map.
  - **Either order with 4636:** if 4636 is done, take the counts here with
    its table in place; if not, nothing to do (4636 changes those two
    lookups).
  - **Either order with 4639:** if 4639 is done, a tile with nothing to
    tint may still have a picture its `paint_ground` put there, which stays
    as painted; if not, keep the ground's pictures and their tint two
    steps, which 4639 puts its own between.
  State counts, never a factor for the whole frame: Hello, Grid's heaviest
  frame is 394,501 instructions of a 20,000,000 budget
  (`docs/targets/desktop.md`, about line 309).
- **A test of the sprite skin's steady frame** in
  `crates/ui/tests/it/alloc.rs`, shaped as `frame_alloc.rs` (warm up 60
  frames, count 120, skipped in a release build). It paints the toy's map
  under the sprite skin (`shuyi_ui::toy::grid::sprite`) with its corner
  layer (the shore, `toy/grid.rs`) and with props: the test gives
  the toy's look a prop picture (`Look::props`) and the map two props
  (`MapLook::props`), one of them at the view's edge so its picture is
  cut. It pins the most allocations in one counted frame, once with no
  range and once with an outlined range open, and that live bytes after
  equal those before.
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
- **From 3292 (done):** `GlyphBuffer::place` puts an item that ranks no
  lower than every keyed item of its layer without walking, and a keyed
  `Over` item placed after the debug view's gizmos goes before the first
  gizmo without comparing any (`sort::Tails`; the test
  `keyed_items_after_the_gizmos_compare_with_none_of_them` counts it for
  1,000 items after 100 gizmos). Nothing to do here for the walk.

**In, part D: the log sink.**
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

**For the game, every part:**
- Pinned at engine `230080db`; `gh search code --repo
  ibasho-corp/visions-of-shuyi 'data_form_in'` finds only its pin ledger
  and game#1299, which can then fill its tips by key through
  `data_text_with` where it has a `Ctx`. It needs nothing else.

No public API changes but `Ctx::data_text_with` and
`Sprite::each_on_screen` (added), and nothing a
game sees changes: every frame draws the same cells, styles and items
as before, so no `Breaking:` line. Part D has a `Behaviour:` line:
shuyi-app: the log file is written once a frame (an error at once), so a native crash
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
- `GlyphBuffer::place`'s walk past the other layer's items: done by 3292.
- The parked 2360 (a tile-layer painter culled to the camera) rewrites
  the ground's painting; if it is unparked first, this ticket's pins are
  taken on its painter.

**Estimated size:** about 2,750 lines (code 1,050, tests 1,450, docs 250):
part A about 1,000, part B (the grid skins and `each_on_screen`) about
850, part C (the text fills, data text by key, key names) about 600,
part D (the log sink) about 300.

**Split:** past 1,000 lines, split off part B, part C and part D into a
new ticket each. The total is far past that, so do it first: file the
three (`write-ticket`), move their bullets, steps and boxes there, and
work part A here under a title that names only it. Each of the three is
in either order with this one: whichever lands later lowers the pins it
moves, and says so in the pin's comment.

## Implementation steps

0. Split off parts B, C and D (*Split*). Steps 5, 6, 8 and 9 go with
   them: C has 5, B has 6 and 8, D has 9.
1. Add `key_caps: Option<KeyCapStyle>` to `Hello`
   (`examples/hello-grid/src/lib.rs`), `None` from `Hello::load`,
   `load_on` and `load_from`,
   and `fn key_caps(&self) -> Option<KeyCapStyle> { self.key_caps }` in
   its `GameData` impl.
2. Write `examples/hello-grid/tests/it/frame_alloc.rs` from
   `crates/sound/tests/mix_alloc.rs`'s shape: a `calls()` helper, the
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
5. (Part C.) Make a key's name and its words cost nothing they don't show
   (*Scope*), then move `Ctx::label`, `label_styled` and the plain fills
   onto the label's lookup and a private sink. 3219's equivalence tests
   must still pass. Add `Ctx::data_text_with`, its docs, and a line of
   `crates/ui/tests/it/parses.rs`'s `Texts` screen that fills a tip, a
   plural data text, by key through it. The toy's language has no data
   text today: the test gives its `Lang` one (a tip with a plural), built
   as `crates/assets/src/lang/forms/tests.rs`'s `lang()` builds one for
   `a_data_text_has_its_form_along_the_chain`. Then
   `no_frame_of_the_toys_screens_parses_a_text` covers it (and fails
   with `fill_text` in its place, checked once by hand).
   Fix the second half of that test while there. It says it plays 'a talk'
   but never opens one: its keys `f Down Down d Down f d d Down Down f f f f
   d` (about line 64) leave the lobby's focus on 3, Quit
   (`crates/ui/tests/it/screens.rs`, about lines 48-53, pins that `f` there
   quits), and only `parse_count` is asserted, which a script that shows
   nothing also passes. Split the script and assert `h.screens()` at each
   stop: `f` gives `[lobby, options]`, `Down Down d` `[lobby]`, `Down f`
   `[lobby, key_bindings]`, `d Down f` `[lobby, talk]`. Then wait until the
   text is shown, read on to the scene's end, and assert
   `!h.quit_requested()`. Hello, Grid's twin
   (`examples/hello-grid/tests/it/parses.rs`) asserts its screens already.
   About 12 lines.
6. (Part B.) Write the sprite skin's count in `alloc.rs` and run it
   before any fix; write the counts down. Then `Tints`, `each_overlay` and
   the ground (*Scope*). `crates/ui/src/grid/sprite/tests.rs` and the
   tests of `tints` and `tints_at` in `grid/scene.rs` pass unchanged.
   Then the work done twice (*Scope*).
7. `Game::paced` keeps `slow_events`, and `frame_alloc.rs` counts frames
   with one event too. Then the music clock and the text runs, with their
   cases in `crates/ui/tests/it/alloc.rs`, where `fill.rs` and
   `stack_frame_alloc.rs` move.
8. (Part B.) `Sprite::each_on_screen`, and the renderer and the one-bit
   painter drawing through it. In `alloc.rs`, another count: a buffer
   holding a half-step nine-slice panel (built as
   `crates/ui/src/frame/onebit/speed_tests.rs`, about line 1399, builds
   one) drawn 120 times through `onebit::render` after 60 to warm up,
   pinned like the others. Its banded parts allocate nothing.
9. (Part D.) The log sink's buffer and flush; its allocation test.
10. Run the tests and pin the counts they measure.
11. List in the completion notes what still allocates in a steady frame
   and where (read with a breakpoint or a backtrace in the counter, or
   by bisecting the drawing), and the counts before and after.

## Acceptance criteria

Part A:

- [ ] `examples/hello-grid/tests/it/frame_alloc.rs` runs in `cargo test
      -p hello-grid` in a debug build, counts only its own thread's calls
      (`no_test_counts_every_threads_calls` in `xtask` passes), and fails
      when a change adds an allocation to a steady frame of the title or
      the stage (checked once by hand with a box made in `Game::redraw`,
      then removed).
- [ ] `shuyi-ui` has one integration test program, `it`.
- [ ] A steady frame with music playing allocates no more than one
      without, and a frame with one text run makes no new box or list for
      its runs.
- [ ] With caps on, a counted stage frame allocates no more than one with
      caps off.
- [ ] Live bytes after the 120 counted frames equal those before them,
      for each screen.
- [ ] `clear_styles` no longer visits styled cells outside the rect it
      clears (by the code: a range or a binary search, no `retain` over
      the whole store).
- [ ] `print_cap`, `print_arrows`, `add_cap_box` and the one-letter
      capital make no `String` or `Vec`.
- [ ] A stage frame with one input event allocates no more than one with
      none.

Part C:

- [ ] A help line's key names build no cursor name they don't show, with
      the cursor on letters and on the arrows (pinned), and a label with
      no key in it looks up no word for keys.
- [ ] A counting test beside `crates/ui/tests/it/parses.rs`: a plain label
  looks up no key word, and a text with four key placeholders looks up at
  most three.
- [ ] `rg -n 'fn filled_before' crates/ui/src` finds nothing, and the table
  in `styled_tests.rs` has a row for each value in *Scope*.
- [ ] `no_frame_of_the_toys_screens_parses_a_text` asserts the screens at
  each stop and opens a talk; it fails with a `Message::parse` put in the
  Talk's drawing (checked once, then removed).
- [ ] `Ctx::label` and `label_styled` build no `Vec`, and a plain fill
      builds no `StyledText` to join. Checked by the code, and by 3219's
      plain-against-message and form-against-text tests still passing.
- [ ] `parses.rs` fills a tip through `Ctx::data_text_with` and counts no
      parse; with `fill_text` in its place it counts one (checked once).

Part B:

- [ ] `crates/ui/tests/it/alloc.rs` pins the toy's sprite map's
      steady frame with its corner layer and two props, and fails when a
      `Vec` is pushed in `paint_corners` (checked once, then removed).
- [ ] A frame with an outlined range open allocates the same for a range
      of 10 tiles as for one of 100, in both skins.
- [ ] `alloc.rs` pins the one-bit painter's frame of a half-step
      nine-slice panel, and fails when `onebit.rs` draws through
      `on_screen` again (checked once, then put back).
- [ ] A property over `any_scene`: the tiles `paint_tints` skips draw exactly
  what the unskipped path draws, and every sprite and glyph skin snapshot is
  unchanged.
- [ ] `each_on_screen` gives the same parts in the same order as
      `on_screen` for every case of `crates/ui/src/frame/slice/tests.rs`.

Part D:

- [ ] 100 warnings in one frame make no allocation but the crash notes'
      lines, and the log file holds them after the frame's flush; an
      error line is in the file before the frame ends.

Every part:

- [ ] Every existing frame, cap and snapshot test passes unchanged.
- [ ] Hello, Grid looks as before: no snapshot of it changes.
- [ ] The PR states each screen's count per frame before and after the
      fixes.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534); `shuyi-screen`'s text section names `Ctx::data_text_with` for a tip.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Integration: `examples/hello-grid/tests/it/frame_alloc.rs`,
  `crates/ui/tests/it/alloc.rs` and the log sink's count in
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

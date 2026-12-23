---
id: "4622"
title: "Where the frame, a map's tiles and a game's storage are is said by one public type each: `console::Layout`, `glyph::Layout` and `storage::platform` go"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
touches: ["tools/exhaustive.ron", "tools/constructors.ron"]
---

# 4622 — One public type for a place, not two

## Context

Found by the audit of 2026-12-22. Three public answers in `shuyi-ui` and
`shuyi-app` are kept twice. In each, the newer one does the work and the
older one is turned into it or out of it. After 0.1.0 each removal breaks
games that were published against it, so they are cheapest now. All three
are in one PR, so a game follows one pin move.

1. **The frame in the window.** `shuyi_ui::frame::console::Layout`
   (`crates/ui/src/frame/console.rs:59`) is `Placement` from before
   [ADR-0140](../../docs/adr/0140-a-frame-fills-the-window-drawn-sharp-at-a-fraction.md),
   its whole pixels kept as `f32`. `layout()` (line 121) calls
   `place(ScaleMode::Integer, …)` and casts the result to floats.
   `Layout::frame_px` (75) casts it back to call `Placement::frame_px`,
   and only this file's tests call it: the pointer maps through
   `placement(..).frame_px` (`crates/app/src/pointer.rs:167`). Its one
   caller outside tests is `capture::window_layout`
   (`crates/app/src/capture.rs:376`), which repeats the rounding of
   `render::physical` (`crates/app/src/render.rs:751`). The renderer
   (`render.rs:267`, `:278`) and the render card
   (`crates/app/examples/render_card.rs:163`) build a `Layout` by hand
   out of a `Placement`.
2. **A map's tiles in the glyph skin.** `shuyi_ui::grid::glyph::Layout`
   (`crates/ui/src/grid/glyph.rs:185`) holds an origin, a corner and a
   count of tiles, in cells. `Grid` holds the same in pixels, and
   `Layout::grid()` converts. `tile_to_cell(tile, &layout)` (228) and
   `cell_of(&grid, tile)` (238) give one answer, and a test asserts that
   they agree (344). The doc of `tile_to_cell` says it is the only place
   the two-cells rule lives, but `GlyphStyle::draw_tiles_shown` works the
   cell out by itself (`glyph/style.rs:213`). The free `view_tiles` (179)
   and `draw_tiles` (263), and `GlyphSkin::draw_cursor` (162), are
   `GlyphStyle::PLAIN`'s methods again. A search of the repository finds
   no user of any of these outside `shuyi-ui`: examples, templates and
   tutorials call `cell_of` and the skin's `view_tiles`.
3. **A game's storage.** `shuyi_app::storage::platform(name)` and
   `place(name)` (`crates/app/src/storage/mod.rs:168`, `:209`) repeat
   `StorageAt::open` and `StorageAt::place`, always in the
   `DesktopFolder::Data` folder. A game that keeps its saves in My Games
   and called `platform` would write where it never reads. Nothing calls
   `platform`, only its own test calls `place`, and only `platform` calls
   `FileStorage::new` (`storage/native.rs:57`).

Two of these were kept on purpose, so this ticket changes those choices:
ADR-0140 decision 1 ("`layout` and `Layout` keep their signatures and
values") and
[ADR-0109](../../docs/adr/0109-a-desktop-keeps-its-storage-in-the-folder-the-game-names-my-games-on-windows-the-old-folder-moved-there-once.md)'s
Consequences (`platform` and `place` keep meaning the `Data` folder). Both
kept them only so that no caller broke.

**The game.** 3310's notes (2026-11-11) say it calls neither
`storage::platform` nor `storage::place`. 2389's migration block shows the
shape `style.draw_tiles(&looks, &COLORS, &mut buf, &scene, &layout)`, so it
may use item 2. Both are old: search the game first (step 1).

**Either order with 2740:** if 2740 is done, `glyph::Layout` also carries
the hex rows: put them in the `Grid` that `GlyphStyle::grid` gives. If not,
nothing to do (2740 then writes them there alone).

## Nick input

None.

## Scope

**In:**
- **Item 1.** Remove `Layout`, `layout`, `Layout::frame_px` and `whole_px`
  from `console.rs`. `render.rs` keeps a private `Fit { scale: u32, x:
  f32, y: f32 }` for `shaken`, `draw_frame` and `draw_backdrop`, since a
  shake moves it off whole pixels. `capture::window_layout` becomes
  `window_placement(&GlyphBuffer) -> Placement`: `render::placement` in
  `ScaleMode::Integer`. `capture::read_window` takes a `Placement` and
  reads its `w × h` at its `(x, y)`; its `width` and `height` arguments
  go, as every caller passes those sizes.
- **Item 2.** `GlyphStyle::layout` becomes `GlyphStyle::grid(&self, scene,
  area) -> Grid`. `draw_tiles`, `draw_tiles_shown`,
  `GlyphStyle::draw_cursor` and `cursor::draw_cursor` take `&Grid`. One
  function, which `cell_of` calls too, turns a tile's place into its left
  cell. Remove `glyph::Layout`, `tile_to_cell`, the free `view_tiles` and
  `draw_tiles`, and `GlyphSkin::draw_cursor`. `SpriteSkin` without terrain
  tiles calls `GlyphStyle::PLAIN`'s methods. `GlyphStyle::draw_tiles` stays.
- **Item 3.** Remove `storage::platform`, `storage::place` and
  `FileStorage::new`. `FileStorage` and `WebStorage` become `pub(crate)`:
  no crate outside could make the first any more, and `StorageAt` is the
  one way in. The note on the in-memory fallback moves to
  `StorageAt::open`. `desktop_dir`, `log_dir`, `data_dir`, `web_prefix`
  and `smoke_check` stay public.
- The entries of the removed types in `tools/exhaustive.ron` (lines 201,
  273, 336) and `tools/constructors.ron` (line 51).
- An amendment of ADR-0140 decision 1, of ADR-0109's Consequences, and of
  the words that name the removed functions in ADR-0052 (line 70) and
  ADR-0079 (line 78).

**Out (do not do):**
- `keymap::Layout`, `text::TextLayout` and the other types called `Layout`.
- A public way to open a game's storage from a tool: nobody asks for one.
- Any change to what is drawn or where a save goes.

## Implementation steps

1. Search the game for `console::layout`, `console::Layout`,
   `glyph::Layout`, `tile_to_cell`, `glyph::draw_tiles`,
   `glyph::view_tiles`, `.layout(&scene`, `window_layout`, `read_window`,
   `storage::platform`, `storage::place`, `FileStorage` and `WebStorage`
   (`gh search code --repo ibasho-corp/visions-of-shuyi '<name>'`). Write
   what each finds, and the game's pin, in the notes.
2. Item 3, the smallest. Point the test of `place` (`mod.rs:292`) at
   `StorageAt`, and drop the doc links to `platform` and `place` on
   `StorageAt` (lines 90 and 133), or rustdoc fails.
3. Item 1. **Move** these tests of `console.rs` to
   `crates/ui/src/frame/console/place/tests.rs`, on `Placement`, since
   that file tests `frame_px` only for a fraction: every window pixel of a
   console pixel at scales 1 to 4, the letterbox and a place that is no
   number, and the property `frame_px_inverts_the_placement`. Move the
   cases of `physical` with a side that isn't finite to `render.rs`. Drop
   only the tests whose windows `place/tests.rs` has already.
4. Item 2. Rewrite the tests of `tile_to_cell` and of `Layout` on `Grid`:
   they check behaviour that stays (a tile outside, a view left of the
   console, `i32::MIN`, no more tiles than fit, the side cells).
5. The two `tools/` files, the four ADRs, and a search of `docs/`,
   `skills/`, `site/content/` and `tickets/open/` for each removed name.
6. The `Breaking:` lines, each with a `migration` block.

## Acceptance criteria

- [ ] `rg "console::(layout|Layout)|glyph::Layout|tile_to_cell|storage::(platform|place)\b"`
      over `crates`, `examples`, `templates`, `site`, `skills` and `tools`
      finds nothing.
- [ ] Every grid, sprite-skin, toy and example snapshot is unchanged.
- [ ] The render card's three pictures (`card`, `card-half`,
      `card-fraction`) still match the raster in CI.
- [ ] A whole-scale `Placement` gives back the console pixel of every
      window pixel it covers at scales 1 to 4, and `None` in the letterbox.
- [ ] `cell_of` gives the cells that `tile_to_cell`'s test listed, and it
      and `draw_tiles_shown` get a tile's cell from one function.
- [ ] The notes have a `Breaking:` line and a `migration` block for
      `shuyi-ui`'s two layouts and for `shuyi-app`'s capture and storage
      functions, and say what the searches of the game found.
- [ ] ADR-0140 and ADR-0109 say what changed and why.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: the moved `frame_px` tests; the cell and tile tests on `Grid`; the
  storage place on a desktop and on the web.
- Property: `frame_px` inverts a whole-scale placement.
- Snapshot / integration: the existing grid snapshots and the render card.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

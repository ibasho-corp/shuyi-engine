---
id: "3073"
title: "frame-png and bench on a one-bit target draw sprites from the target's one-bit pictures, not grey rectangles"
type: feature
milestone: "Engine: Playdate"
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: ["3007"]
nick_input: none
completed:
---

# 3073 — frame-png and bench on a one-bit target draw its one-bit pictures

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

[ADR-0008](../../docs/adr/0008-export-targets-profiles-as-data-platform-backends-controls-that-fit-one-bit-and-budgets.md)
§4. `cargo shuyi frame-png --target playdate` paints a frame as a
one-bit screen shows it (`GameTools::frame_one_bit`, ticket 3006). Its
sprites are grey rectangles: Hello, Grid's `one_bit_picture`
(`examples/hello-grid/src/tools.rs`) hands `to_one_bit` no pictures
(`&()`), and its doc says the pictures "aren't made one-bit yet".

**From 3007 (done):** they are. A one-bit target's bake makes every
picture a one-bit picture file (`Bake::under_as("", OneBitFile)`), from
the target's layer (`Bundle::for_target`) or dithered by its `onebit`
settings (`shuyi_assets::bitmap::dither`). `impl Images for Bundle`
(`shuyi_ui::frame::onebit`) draws the one-bit file at each image's
path, so a bundle of a one-bit pack feeds `to_one_bit` as it is. A
frame-png of a stage in tiles still shows grey rectangles, so an artist
can't see the sprites as the device will.

**The bench has the same fault.** `one_bit_conversion` (same file) is the
present hook `session_on` installs on a one-bit target, so `bench` counts
what the Playdate's backend does to each frame. It hands `to_one_bit` the
same `&()`. On the device the look has the game's pictures
(`Hello::look`'s `OneBitLook::new`). So the `idle-map-tiles` scenario on
`playdate` measures filling grey rectangles, not drawing one-bit sprites.
`tests/it/onebit.rs` already shows that the two frames differ.

Amended 2026-12-22 (audit): the bench's conversion draws the real pictures
too, not only frame-png's.

## Nick input

None.

## Scope

**In:**
- Hello, Grid's `frame_one_bit` paints its sprites from the one-bit
  pictures its Playdate bake makes: the bundle of a pack baked with
  `GameTools::bake(Some(target))` (in memory, as `check --baked` bakes),
  or each picture of `hello_grid::bundle(Some(target))` made one-bit
  with the standard formats (`Formats::load::<OneBitPicture>`, which
  dithers a PNG and reads a one-bit file as it is) into an `Images` of
  the example's own. Pick the smaller; say which in the PR.
- **One helper makes the pictures**, `one_bit_pictures(target)` in
  `examples/hello-grid/src/tools.rs`, and both `one_bit_picture` and
  `one_bit_conversion` pass them to `to_one_bit`. The conversion keeps
  them for the program's life, as it keeps its font, so no frame decodes
  or dithers.
- **Either order with 3394:** if 3394 is done, give the same one-bit
  pictures to the bench's hook (the `OneBitLook` that `session_on` in
  `examples/hello-grid/src/tools.rs` hands to
  `shuyi_platform::headless::one_bit_hook`), so the bench draws sprites and
  not grey rectangles; if not, give them to `one_bit_conversion` in the
  same file, as above, and 3394 keeps them.
- **The bench's numbers.** The pictures are made in `session_on`, before
  the first measured frame, so no frame counts the dither. They stay in
  the heap, so the heap's peak may rise. The completion notes give
  `idle-map-tiles` on `playdate` before and after, instructions and heap
  (CI's `bench` measures them). A budget that moves says why, and the
  table in `docs/targets/playdate.md` is updated if one of its two rows
  changes (today `dialogue` is the heaviest frame, `idle-map-tiles` the
  heap's peak).
- The docs of `one_bit_picture` and `one_bit_conversion` say what they
  draw. **From 2843
  (done):** the README has no *Targets* paragraph any more.
- A snapshot of the stage in tiles on the Playdate
  (`frame-png --target playdate --stage --tiles`), beside the title's.
- **Either order with 3220:** if 3220 is done, the pictures made one-bit
  go in a `shuyi_ui::frame::onebit::OneBitPictures` in place of an
  `Images` of the example's own; if not, nothing to do (3220 replaces
  an `Images` of the example's own with `OneBitPictures`).

**Out (do not do):**
- a change to `GameTools::frame_one_bit`'s signature, or to the
  contract (it needs none);
- the template's game: it has no sprites;
- dithering at run time on a device (3007's rule: pictures are made
  one-bit at bake time).

## Implementation steps

1. In `examples/hello-grid/src/tools.rs`, write `one_bit_pictures`, and
   pass its pictures to `to_one_bit` in `one_bit_picture` and
   `one_bit_conversion`.
2. Add the stage snapshot and the conversion's test to
   `tests/it/onebit.rs`.
3. Update the doc comments, and the bench's numbers from CI.

## Acceptance criteria

- [ ] `frame-png --target playdate --stage --tiles` shows the tileset
      drawn in `files@playdate/`, not grey rectangles (the snapshot).
- [ ] The title's snapshot is unchanged.
- [ ] The frame the bench's conversion makes of the stage in tiles on
      `playdate` equals frame-png's, and differs from one drawn with `&()`
      (test).
- [ ] The completion notes give `idle-map-tiles` on `playdate` before and
      after.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] All gates in the `run-gates` skill pass.

## Tests required

- Snapshot: the stage in tiles on the Playdate.
- Integration: the conversion's frame against frame-png's and the grey
  one. The hook drops its frame today (`black_box`), so split what it
  converts with into a function the test can call.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, follow-up tickets created, notes for Nick.)*

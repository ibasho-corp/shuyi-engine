---
id: "4714"
title: "A golden picture is compared by its pixels, and a failure says how many moved, where, and shows them"
type: infra
milestone: After MVP
tier: 2
model: sonnet-5.6 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 4714 — A golden picture is compared by its pixels, and a failure says how many moved, where, and shows them

## Context

Eighteen tests hold a picture with `insta::assert_binary_snapshot!`: nine in
`crates/cli` (`frame_png/tests.rs` 2, `tests/it/toy.rs` 6,
`tests/it/draw_order.rs` 1), four in Hello, Grid, two each in Snake and
Trails, one in `crates/ui` (`game/onebit_flash_tests.rs`). Two things are
wrong with that:

- **A failure says only that the file differs.** An agent opens the old and
  the new picture and compares them by eye, with no word on how many pixels
  moved or where.
- **It compares the file's bytes** (insta 1.49, `src/snapshot.rs:852`), and
  those come from `encode_png` at `Compression::High`
  (`crates/cli/src/codec.rs:15`). `png` 0.18.1 says that a level's meaning may
  change in a compatible release. So an update of `png` or `flate2` could
  fail all 18 with no pixel changed, and whoever accepts them can't tell.
  `Cargo.lock` pins both and no such update is on record: this is a hole read
  in the code, not one that was hit.

The engine compares pictures by pixel in three other places:
`frame_png::kept::check_shot` for a game's shots ("decoded pixels, never
bytes"), `assert_matches_reference` in `frame_png/tests.rs:491`, whose body is
written again in `corners/tests.rs:323`, and `shuyi_ui::frame::raster::compare`
for a window's picture, which counts the pixels, gives the first and paints a
diff. None of them does all of it.

## Nick input

None.

## Scope

**In:**
- `shuyi_cli::frame_png::kept::check_picture(path: &Path, image: &Image) ->
  Result<(), String>`, additive: reads the kept PNG, decodes it and compares
  size and all four channels.
  - The same picture is `Ok`, however the file is compressed.
  - A difference is an error of a few lines: the file, the count of pixels
    that differ, the first one, the box they lie in (x, y, width, height), the
    two pictures it wrote beside the file, and the command that accepts it.
    It writes `<name>.new.png` (`.gitignore` has it) and `<name>.diff.png`
    (add it), the kept picture darkened with each moved pixel marked, as
    `raster::compare` paints one.
  - With `SHUYI_BLESS=1` it writes the file instead, as `shuyi-cli`'s other
    kept files are.
  - Two sizes that differ, and a file that is missing, are errors that say so.
- The 17 pictures outside `shuyi-ui`, `assert_matches_reference`'s callers and
  the corners' picture move onto it.
- The picture of `shuyi-ui`, which can't use `shuyi-cli`: its test decodes the
  kept file with the `png` crate it already has and compares the grey pixels,
  naming the first.

**Out (do not do):**
- The files' look: no picture changes in this PR. Each kept `.png` moves with
  `git mv` at most.
- `check_shot`'s and `preview`'s own messages, beyond calling a shared
  difference function where the text stays the same.
- A tolerance: these pictures are painted by our own raster and are exact.
- Text snapshots: they stay insta's.
- `decode_png`'s handling of grey files (2565), and a faster level for
  pictures nobody keeps (4017).
- Telling a game's author to test pictures: the `shuyi-test` skill says "don't
  read pictures in a test", and that stays.

## Implementation steps

1. `kept.rs`: a private `Difference { count, first, area }` from two images of
   one size, over all four channels. `first_difference` becomes its `first`.
   Give the diff picture its colour from `raster`'s `MISSING_COLOR`, or make
   it with `raster::compare` when only colours differ. Don't write a third
   full comparison.
2. `check_picture` with its tests.
3. Move `shuyi-cli`'s nine, then `assert_matches_reference`'s and the
   corners'. The kept files go to `<crate>/tests/pictures/<name>.png` or stay
   where they are, one rule for all. Each `.snap` file beside a moved picture
   goes, with the module docs that say `cargo insta review`.
4. The examples' eight, through their `BasicTools::picture`, which gives the
   `Image`: the encode in each test's `png` helper goes.
5. The one in `shuyi-ui`.
6. `run-gates`' `reference/snapshots.md`: how a picture fails and is accepted.
   Then `scripts/sync-agent-skills.ps1`. Check that `xtask`'s `pr-size` still
   counts the moved files as it did.

## Acceptance criteria

- [ ] A kept picture written again at `Compression::Fast` still passes (a
      test).
- [ ] One changed pixel fails, and the error has the count 1, its x and y, a
      1 × 1 box and the paths of the two pictures it wrote; two pixels far
      apart give the box round both (tests in a scratch folder). A change in
      alpha alone fails too.
- [ ] `rg 'assert_binary_snapshot!' crates examples` finds nothing.
- [ ] Guard: a test, or a `disallowed-macros` line in `clippy.toml` naming
      `check_picture`, fails a new `assert_binary_snapshot!`.
- [ ] Every kept picture decodes to the same pixels as on the base (a
      one-time comparison, its command in the notes).
- [ ] The notes have the lines removed and added.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Unit: `check_picture` on equal, recompressed, one pixel, two pixels, alpha
  only, another size, a missing file, and with the bless variable (through a
  parameter, not by setting the environment in a test).
- The 18 pictures.

## Completion notes

*(Filled in by the session that completes the ticket: what was done,
deviations, notes for Nick, and always a `Follow-ups:` line naming the
tickets it leaves or saying `Follow-ups: none`.)*

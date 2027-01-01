---
id: "3394"
title: "shuyi bench on the Playdate counts the draw the device does: only what changed, and nothing on a still frame"
type: bug
milestone: "Engine: Playdate"
tier: 2
model: opus-5.6 / gpt-6.2-sol
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
---

# 3394 — shuyi bench on the Playdate counts the draw the device does

> **After 0.2.0 and 0.3.0** (Nick, 2026-12-30, `docs/decisions.md`, D-2026-12-30.4): the Playdate ships later than the releases lined up so far. No game asks for this ticket; if one does, the request is questioned first (D-2026-12-30.5).

## Context

`shuyi bench` gates each frame's instructions against the Playdate's
2,000,000 (`docs/targets/playdate.md:278`, provisional). It plays the game
headless with a present hook that stands for the device's work
([ADR-0081](../../docs/adr/0081-the-bench-callgrind-dumps-at-each-frames-end-a-profile-of-its-own-and-scenarios-as-test-inputs.md)
§3). Hello, Grid's hook says it does "What the Playdate's backend does to
each frame" (`examples/hello-grid/src/tools.rs:182-200`). It doesn't:

| | The bench's hook | The device (`crates/playdate/src/display.rs:248-304`) |
| --- | --- | --- |
| A frame like the last | drawn whole | nothing is drawn |
| A changed frame | `to_one_bit`: the whole 400 × 240 screen | `render_changed`: the changed 8 × 16 tiles |
| Memory | a new 12,480-byte frame each time | one frame, kept |
| After the draw | nothing | the buffer kept (`clone_from`), the rows compared and the changed ones copied |
| Sprites | grey rectangles (`&()`) | the pack's one-bit pictures |

The toy's hook (`crates/cli/src/toy.rs:366-376`) keeps one frame but also
draws it whole with `onebit::render`.

What follows from it:

- A slower `render_changed`, row compare or row copy can't fail the gate:
  the bench never runs them.
- The published heaviest frame, 907,519 instructions (`dialogue`, frame
  71, CI on 2026-11-05), is not the device's work. It may be too high or
  too low: a small change costs the device less, and `render_changed`
  runs the draw once a region.
- 3011 sets `frame_instructions` from the device's milliseconds divided by
  these counts: a ratio of two different jobs.

The gate reads each scenario's heaviest frame, so still frames never set
it; they do set the mean that 3319 will compare with `main`.

This was a decision, not a slip: ADR-0081 §3 says the hook runs
`to_one_bit` "as `frame_one_bit` paints", and `docs/contract.md:2564` and
`GameTools::session_on`'s doc (`crates/cli/src/game.rs:606-614`) tell each
game to write the same hook. So this ticket changes the decision too.

Found by the audit of 2026-12-22, by reading. No earlier ticket fixed it.

## Nick input

None.

## Scope

**In:**
- **One type for the draw a one-bit screen does**, in
  `shuyi_ui::frame::onebit` (no SDK, no `std`): `OneBitScreen`, private
  fields, `#[non_exhaustive]` not needed (ADR-0039 kind 8, built by its
  functions). It holds the frame drawn and the buffer it was drawn from:
  - `draw(&mut self, buffer, font, images, shades) -> bool`: nothing and
    `false` when `buffer` equals the last one; else `render_changed` (or
    `render` the first time), the buffer kept with `clone_from`, `true`;
  - `draw_marked(.., mark)`: the whole draw with its phases, for the run
    report;
  - `forget(&mut self)`: text was drawn over it, so the next draw is whole;
  - `copy_to(&self, screen: &mut Frame) -> RowMask`: the rows that differ,
    copied, and which they are.
- **The device draws through it:** `Screen` in
  `crates/playdate/src/display.rs` keeps its text, bar, `stale` and
  measuring, and loses `drawn`, `shown` and the body of `copy`.
- **One hook, in `shuyi_platform::headless`:** `one_bit_hook(look:
  OneBitLook<'static>) -> PresentHook`, which draws each `Show::Game`
  through a `OneBitScreen` and copies it to a second frame that stands for
  the SDK's. Hello, Grid's `one_bit_conversion` and the toy's hook use it
  (the toy runs its bench fixture first, as today).
- **The docs that prescribe the old hook:** an ADR (the `write-adr` skill)
  that changes ADR-0081 §3; `docs/contract.md`'s `session_on` row;
  `GameTools::session_on`'s and `Harness::set_present_hook`'s docs; the
  `shuyi-perf` skill's bench section if its sentence no longer holds.
- **The numbers, once:** `docs/targets/playdate.md`'s *Hello, Grid's
  numbers* from this PR's `bench` job, with the old and the new count of
  each of the eight scenarios in the completion notes.

**Out (do not do):**
- Changing a budget: 3011 calibrates it on a device.
- Making the draw faster (4187 does the regions).
- `to_one_bit` itself: `frame-png` and the snapshots keep it.
- The comparison with `main` (3319). If it gates by the time this lands,
  the PR's body says why the counts moved, in the form it asks for.

**Either order with 3073:** if 3073 is done, hand the hook the one-bit
pictures it made for `frame-png`; if not, hand it no pictures, as today,
and 3073 gives them to the hook.

**Either order with 3353:** if 3353 is done, `BasicTools::session_on` uses
`one_bit_hook` in place of its own; if not, nothing to do (3353 uses it).

**Either order with 4187:** if 4187 is done, the new numbers include its
gain and the PR says so; if not, nothing to do (4187 states its own).

**Estimated size:** about 500 lines (code 200, tests 180, docs and the ADR
120).

## Implementation steps

1. Write `OneBitScreen` beside `render_changed`, from `Screen::game`,
   `Screen::draw` and `Screen::copy`, with its tests.
2. Move `Screen` onto it. With `stale` set and an equal buffer nothing is
   drawn, and the rows are still compared and copied, as today.
3. `one_bit_hook` in `crates/platform/src/headless.rs`. Hello, Grid already
   leaks its atlas and bits for the program's life; leak the map the same
   way, so the look is `'static`.
4. Move the two hooks onto it.
5. The ADR and the docs.
6. Read the eight counts from the PR's `bench` artifact and update the
   page.

## Acceptance criteria

- [ ] `crates/playdate`'s display and driver tests pass unchanged, among
      them `a_frame_like_the_last_doesnt_touch_the_frame_buffer` and
      `only_changed_rows_are_marked_and_copied`.
- [ ] The toy is played with a present hook that draws and copies through
      a `OneBitScreen`, as `one_bit_hook` does: after each frame, the
      copied frame equals `to_one_bit` of that frame's buffer.
- [ ] An equal buffer makes `draw` answer `false` and touch no byte.
- [ ] No present hook calls `to_one_bit` or `onebit::render` (a search of
      `crates` and `examples`), and the device and the bench share
      `OneBitScreen`: the `Guard:` line names the type and the hook's test.
- [ ] `docs/targets/playdate.md` has the new numbers and their date, and
      the notes list the old ones beside them.
- [ ] The heaviest `playdate` frame is under the budget. If it is over,
      the notes say so and a ticket is written; the hook is not changed
      back and the budget is not raised here.
- [ ] A `Behaviour:` line: `shuyi bench` on a one-bit target counts another
      job, so a game that adopts the hook sees its counts move once.
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally; the device build is checked by CI's `no-std` job.

## Tests required

- Unit: `OneBitScreen`: the first draw, an equal buffer, a changed one,
  `forget`, `copy_to`'s rows.
- Property: over a list of edited buffers, `OneBitScreen`'s frame equals
  `render` of the last one (reuse `speed_tests.rs`' `Edit`).
- Integration: the toy played with the hook above and compared; the toy's
  and Hello, Grid's `session_on` sessions step with `one_bit_hook` set.

## Completion notes

*(Filled in by the session that completes the ticket.)*

---
id: "4119"
title: "A debug or bench frame stops deep-cloning the whole frame: GlyphBuffer::clone_from reuses memory"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: done
blocked_by: []
nick_input: none
completed: 2026-12-19
---

# 4119 — A debug or bench frame stops deep-cloning the whole frame: GlyphBuffer::clone_from reuses memory

## Context

From Nick's sweep of Lauren Tan's four delusional prompts (100x faster).

- `crates/ui/src/game.rs:1148`: `self.stack_frame =
  self.keeps_stack_frame().then(|| self.buffer.clone())`, a deep clone of
  the whole frame (cells, items, hits, styles, runs) on each redraw.
- `keeps_stack_frame` (`game.rs:1204-1212`) is true when
  `ctx.debug_tools` and `IdleMotion::On`. `DEBUG_TOOLS` is
  `cfg!(any(debug_assertions, feature = "debug-tools"))`
  (`crates/ui/src/lib.rs:131`), and `crates/cli/src/bench.rs:28-31` says
  the `shuyi-bench` profile keeps debug assertions. So every debug frame
  pays it, and every bench frame whose session runs with idle motion on
  (the platform's `app.rs` sets it for Hello, Grid's debug build; whether
  the bench's session does is not confirmed).
- `crates/playdate/src/display.rs:280` calls `shown.clone_from(buffer)`,
  which is the derived `clone_from`: a full clone too.

The finder measured the copy at 186-207 us of a 736 us debug frame.

**Either order with 3345:** if 3345 is done, its frame copy (it assumes
a memory-reusing `clone_from`, its line 147) switches to this one with no
call-site change; if not, 3345 uses this `clone_from`.

**Either order with 3221:** if 3221 is done, run its `frame_alloc` test
also with `IdleMotion::On`; if not, 3221 adds that case.

## Nick input

None.

## Scope

**In:**
- A hand-written `impl Clone for GlyphBuffer` whose `clone_from` copies
  cells with `copy_from_slice` when sizes match and `clear` + `extend`
  for items, hits, styles and runs, keeping capacity.
- `PaintedTable::clone_from` keeps the pictures both tables name, in their memory.
- `Game::redraw` keeps `stack_frame` across frames and fills it with
  `clone_from`.
- The Playdate display gains it with no call-site change.

**Out (do not do):**
- Not recording the stack frame at all (a different design; this keeps
  the debug tool's behaviour).
- Shrinking `Item`: 4122.

## Implementation steps

1. `crates/ui/src/frame/glyph_buffer.rs`: replace `#[derive(Clone)]` with
   an `impl Clone` whose `clone` is today's and whose `clone_from` reuses
   memory (sizes differ: fall back to `*self = source.clone()`).
2. The painted-picture table: `clone_from` keeps each entry both tables
   name and copies the picture into its memory (settled by agent: a
   revision is no proof of equal pixels, see the deviation).
3. `game.rs:1148`: when `keeps_stack_frame()`, `match &mut
   self.stack_frame { Some(f) => f.clone_from(&self.buffer), None =>
   self.stack_frame = Some(self.buffer.clone()) }`; else `None`.

## Acceptance criteria

- [x] **Guard:** an alloc-count test: a steady `Game::frame` with
      `debug_tools` and `IdleMotion::On` allocates exactly what it does
      with idle motion off, after a warm-up frame.
- [x] A property test: for random buffers `a` and `b`,
      `a.clone_from(&b)` gives `a == b.clone()`, and when sizes match,
      the cells' pointer is unchanged.
- [x] An unchanged painted picture's pixel pointer is kept across
      `clone_from`.
- [x] The per-frame copy time before and after, in the measured debug
      scene, is in the completion notes (a timed test loop, median of
      100).
- [x] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [x] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [x] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [x] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `clone_from` equals `clone`, with fixed cases for a size
  change and an empty source.
- Alloc-count: the steady debug frame.

## Completion notes

- `GlyphBuffer`, its `Hits`, `Styles` and `StyleMap`, `TextRun`, `Runs`,
  `Painted` and `PaintedTable` have a hand-written `Clone` whose `clone`
  is the derived one's and whose `clone_from` copies into the memory the
  copy has: cells with `copy_from_slice` when the counts match (a size
  change falls back to a fresh box), every `Vec` with `Vec::clone_from`
  (its capacity kept), a run's text and a picture's pixels, palette and
  mask in their own memory, the boxed style map copied only when it
  differs (a `BTreeMap` can't keep its nodes while it changes). A derived
  `Clone` never forwards `clone_from`, so each wrapper needed its own.
- `Game::redraw` keeps `stack_frame` from frame to frame and fills it
  with `clone_from`; the Playdate display's `shown.clone_from(buffer)`
  gains it with no change.
- `show_frame_of` (`glyph_buffer/veil.rs`) now writes
  `self.clone_from(other)` for `*self = other.clone()`: clippy's
  `assigning_clones` asks for it once the type has its own `clone_from`.
  Same result.
- **Copy time** (a timed test loop, median of 100, Nick's machine, debug
  build as the finder's scene). The finder's scene isn't named in the
  ticket, so two: the toy's lobby with debug tools and idle motion on
  (40 × 20 cells, no items): `clone` 0.4 µs, `clone_from` 0.2 µs; a
  100 × 40 frame with 3,000 items and 3,000 hits (the size of the
  finder's 186–207 µs): `clone` 195.5 µs, `clone_from` 30.5 µs. Release:
  168.8 µs against 10.9 µs.
- **Guard:** `crates/ui/tests/stack_frame_alloc.rs` counts this thread's
  allocations over 30 steady frames of the toy's lobby, debug tools on,
  idle motion on against off, and requires them equal. With the old
  `*frame = self.buffer.clone()` it fails: 390 against 330.
- **Deviation (technical, settled by agent):** the ticket's step 2 kept a
  painted picture whose revision equals the source's without copying.
  A revision isn't unique: a picture taken out of the table and put in
  again starts its revisions over, so two different pictures can share
  one. `Painted::clone_from` copies the bytes always, into its own memory
  (so the pixel pointer is still kept);
  `a_picture_put_in_again_at_the_same_revision_is_still_copied` pins the
  case.
- Added `shuyi-alloc-count` (`global`) as a dev-dependency of
  `shuyi-ui`, as `shuyi-assets` has it.
- Not from this ticket: `cargo clippy -p shuyi-playdate` on the host
  warns that its `shuyi-alloc-count` dependency is unused (its
  `Cargo.toml`, untouched here). No ticket: a host-build warning only,
  the device build uses it.

No break: `Clone` stays implemented on every type, only its
`clone_from` changes.

Behaviour: shuyi-ui: `GlyphBuffer::clone_from`, `Painted::clone_from`, `PaintedTable::clone_from` and `TextRun::clone_from` keep the copy's memory instead of replacing it; the result is equal to a `clone`.

Book: none, no public item, schema or chapter changes: a trait method's speed.

Skills: none, no schema, template, format or problem code changes.

Guides: none, no new direction, module or move.

Game: nothing to adopt, the game calls `clone`/`clone_from` as before and gets the saving at its next pin.

Coordinated: 4121 (both write `glyph_buffer/runs.rs`; 4119 owns the `TextRun`/`Runs` `Clone` impls and lands first, 4121 adds any new field to both their methods)
Coordinated: 4118 (both write `glyph_buffer.rs` and `crates/ui/Cargo.toml`; 4119 lands first, 4118 adds no `GlyphBuffer` field and names its `tests/fill.rs` in the same dev-dependency's comment)
Coordinated: 4120 (both write `glyph_buffer.rs` and `Game::redraw`; 4119 lands first, 4120 adds its fields to `GlyphBuffer`'s `Clone` impl and places `seal()` around the stack-frame copy)
Coordinated: 4128 (both write `glyph_buffer/runs.rs`; 4119 lands first, 4128 adds no field to `TextRun` or `Runs`)

Follow-ups: none

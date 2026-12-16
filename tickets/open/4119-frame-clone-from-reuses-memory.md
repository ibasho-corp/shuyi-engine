---
id: "4119"
title: "A debug or bench frame stops deep-cloning the whole frame: GlyphBuffer::clone_from reuses memory"
type: feature
milestone: After MVP
tier: 2
model: sonnet-5.5 / gpt-6.1-terra
effort: medium
status: todo
blocked_by: []
nick_input: none
completed:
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
- `PaintedTable::clone_from` keeps pictures whose revision matches.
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
2. The painted-picture table: `clone_from` keeps an entry whose revision
   equals the source's.
3. `game.rs:1148`: when `keeps_stack_frame()`, `match &mut
   self.stack_frame { Some(f) => f.clone_from(&self.buffer), None =>
   self.stack_frame = Some(self.buffer.clone()) }`; else `None`.

## Acceptance criteria

- [ ] **Guard:** an alloc-count test: a steady `Game::frame` with
      `debug_tools` and `IdleMotion::On` allocates exactly what it does
      with idle motion off, after a warm-up frame.
- [ ] A property test: for random buffers `a` and `b`,
      `a.clone_from(&b)` gives `a == b.clone()`, and when sizes match,
      the cells' pointer is unchanged.
- [ ] An unchanged painted picture's pixel pointer is kept across
      `clone_from`.
- [ ] The per-frame copy time before and after, in the measured debug
      scene, is in the completion notes (a timed test loop, median of
      100).
- [ ] The book's chapter is updated (2802), or the completion notes have a `Book:` line saying why not.
- [ ] The skill pack (`skills/`) is updated for a changed schema, template, format or problem code, or the completion notes have a `Skills:` line saying why not (`cargo xtask docs-rules`, 3534).
- [ ] Guides in `docs/guides/` updated, if this adds a direction, a module or a move (ADR-0009 §5).
- [ ] `gates --fast` and the touched crates' clippy and tests pass locally.

## Tests required

- Property: `clone_from` equals `clone`, with fixed cases for a size
  change and an empty source.
- Alloc-count: the steady debug frame.

## Completion notes

*(Filled in by the session that completes the ticket.)*
